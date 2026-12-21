// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/liftoff-compiler.cc, src/wasm/baseline/liftoff-compiler.h

use std::marker::PhantomData;
use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, SMI_SHIFT_SIZE, SMI_TAG, SMI_TAG_SIZE, is64};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::iterator;
use crate::lib::algorithm::{all_of, any_of, min};
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, begin, end, eq_wrap_iter};
use crate::lib::list::{list, ne};
use crate::lib::memory::{
    UniquePtrNoValidationTagLiftoffCompiler, allocator, default_delete, make_unique, make_unique_with_args_6,
    unique_ptr,
};
use crate::lib::optional::{OptionalTraceFunctionExit, optional_2, optional_3};
use crate::lib::ostream::{ostream, print_str, shl, shl_2};
use crate::lib::span::span;
use crate::lib::utility::{make_pair, pair, swap_mut};
use crate::lib::variant::VariantRegister;
use crate::lib::vector::vector;
use crate::src::base::bounds::is_in_bounds_usize;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_3, fatal, unimplemented, unreachable};
use crate::src::base::macros::bit_cast;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of, unique_copy_of_u32};
use crate::src::base::vector::{Vector, array_vector, vector_of_zone_vector};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::assembler::{AssemblerBase, AssemblerBuffer, new_assembler_buffer};
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::interface_descriptors::StaticCallInterfaceDescriptor;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::safepoint_table::{SafepointTableBuilder, SafepointTableBuilderSafepoint};
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, FunctionSig, Signature};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::{RecordingMode, SourcePositionTableBuilder};
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{
    NO_REG, RETURN_REGISTER0, RETURN_REGISTER1, ROOT_REGISTER, Register, WASM_IMPLICIT_ARG_REGISTER, XMM0, XMMRegister,
};
use crate::src::common::globals::{
    CallJumpMode, INT32_SIZE, INT64_SIZE, MAX_INT, MAX_UINT32, NO_SOURCE_POSITION, SIMD128_SIZE, SYSTEM_POINTER_SIZE,
    StubCallMode, TAGGED_SIZE, WEAK_HEAP_OBJECT_MASK,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::backend::simd_shuffle::SimdShuffle;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage, get_i32_wasm_call_descriptor};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::wasm_compiler_definitions::{NullCheckStrategy, WasmCallKind, get_wasm_call_descriptor};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::macros::is_aligned_usize_i32;
use crate::src::copies::lib::algorithm::transform_value_kind;
use crate::src::copies::lib::memory::make_unique_debug_side_table_builder;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::frame_constants::WasmFrameConstants;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::x64::frame_constants_x64::WasmLiftoffFrameConstants;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::gen_::intl_wasm::interface_descriptors::{
    WasmGrowableStackGuardDescriptor, WasmMemoryGrowDescriptor, WasmStackGuardDescriptor, WasmTraceExitDescriptor,
    WasmTraceGlobalDescriptor, WasmTraceMemoryDescriptor,
};
use crate::src::heap::heap::Heap;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase, TaggedArrayBaseProtectedFixedArray, TrustedFixedArray, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedUInt32Array, PrimitiveArrayBase};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::WASM_INTERNAL_FUNCTION_TRUSTED_POINTER_TAG;
use crate::src::strings::unicode::{UnicodeConfig, Utf8Variant};
use crate::src::trap_handler::trap_handler::{TrappingInstructionData, is_trap_handler_enabled};
use crate::src::utils::ostreams::{StdoutStream, print_collection, print_liftoff_var_state};
use crate::src::utils::utils::printf;
use crate::src::wasm::wasm_engine;
use crate::src::wasm::baseline::liftoff_assembler::{
    CacheState, FreezeCacheState, IgnoreLocals, JumpDirection, LiftoffAssembler, LiftoffAssemblerEndianness,
    SaveAndUnfreezeCacheState, SmiCheckMode, SpillLocation, flip, negate,
};
use crate::src::wasm::baseline::liftoff_bailout_reasons::LiftoffBailoutReason;
use crate::src::wasm::baseline::liftoff_register::{
    GP_CACHE_REG_LIST, LiftoffRegList, LiftoffRegister, NEED_I64_REG_PAIR, RegClass, get_cache_reg_list,
    needs_gp_reg_pair, reg_class_for,
};
use crate::src::wasm::baseline::liftoff_varstate::{LiftoffVarState, LiftoffVarStateLocation};
use crate::src::wasm::basic_block_calculator::BasicBlockCalculator;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::decoder::{Decoder, DecoderNoName, NoValidationTag};
use crate::src::wasm::function_body_decoder::{FunctionBody, LoadTransformationKind};
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, BranchTableImmediate, BranchTableIterator, CallFunctionImmediate, CallIndirectImmediate,
    CatchCase, ContIndexImmediate, ControlBase, ControlKind, DecodingMode, FieldImmediate, GlobalIndexImmediate,
    HandlerCase, IndexImmediate, MemoryAccessImmediate, MemoryCopyImmediate, MemoryIndexImmediate, MemoryInitImmediate,
    MemoryOrderImmediate, Reachability, Simd128Immediate, SimdLaneImmediate, StringConstImmediate,
    StructIndexImmediate, TableCopyImmediate, TableIndexImmediate, TableInitImmediate, TagIndexImmediate,
    ValueBaseNoValidationTag, WasmDecoder, WasmFullDecoderLiftoffCompiler,
};
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, Exactness, HeapType, LoadType, LoadTypeValue, ModuleTypeIndex, Nullability, StoreType,
    StoreTypeValue, TypeIndex, ValueKind, ValueType, WASM_ANY_REF, WASM_EXN_REF, WASM_EXTERN_REF, WASM_FUNC_REF,
    WASM_STRING_REF, generic_kind, is_reference, name, unpacked, value_kind_size, value_kind_size_log2,
};
use crate::src::wasm::wasm_code_coverage::{WasmCoverageInstrumentation, WasmFunctionCoverageData};
use crate::src::wasm::wasm_code_manager::{WasmCode, WasmCodeManager};
use crate::src::wasm::wasm_constants::{
    CATCH_ALL, CATCH_ALL_REF, CATCH_REF, MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK, MINIMUM_SUPERTYPE_ARRAY_SIZE,
    WASM_PAGE_SIZE_LOG2,
};
use crate::src::wasm::wasm_debug::{DebugSideTable, DebugSideTableEntry, EntryStorage, EntryValue};
use crate::src::wasm::wasm_deopt_data::LiftoffFrameDescriptionForDeopt;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeature, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::{MAX_MEMORY64_SIZE, V8_MAX_WASM_FUNCTION_SIZE, V8_MAX_WASM_TABLE_SIZE};
use crate::src::wasm::wasm_module::{
    BoundsCheckStrategy, FunctionTypeFeedback, ModuleWireBytes, TypeDefinition, WasmGlobal, WasmMemory, WasmModule,
    WasmTag, declared_function_index, get_subtyping_depth,
};
use crate::src::wasm::wasm_objects::{
    FeedbackConstants, WasmArray, WasmCustomMap, WasmDispatchTable, WasmDispatchTableForImports, WasmExceptionPackage,
    WasmFuncRef, WasmInternalFunction, WasmStruct, WasmTableObject, WasmTagObject, WasmTrustedInstanceData,
    WasmTypeInfo,
};
use crate::src::wasm::wasm_opcodes::{
    EXPR_ANY_CONVERT_EXTERN, EXPR_ARRAY_ATOMIC_ADD, EXPR_ARRAY_ATOMIC_AND, EXPR_ARRAY_ATOMIC_EXCHANGE,
    EXPR_ARRAY_ATOMIC_OR, EXPR_ARRAY_ATOMIC_SUB, EXPR_ARRAY_ATOMIC_XOR, EXPR_ARRAY_COPY, EXPR_ARRAY_FILL,
    EXPR_ARRAY_INIT_DATA, EXPR_ARRAY_INIT_ELEM, EXPR_ARRAY_NEW, EXPR_ARRAY_NEW_DATA, EXPR_ARRAY_NEW_DEFAULT,
    EXPR_ARRAY_NEW_ELEM, EXPR_ARRAY_NEW_FIXED, EXPR_ATOMIC_NOTIFY, EXPR_BR_IF, EXPR_BR_ON_CAST, EXPR_BR_ON_CAST_FAIL,
    EXPR_BR_ON_NON_NULL, EXPR_BR_ON_NULL, EXPR_BR_TABLE, EXPR_CALL_FUNCTION, EXPR_CALL_INDIRECT, EXPR_CALL_REF,
    EXPR_CATCH, EXPR_CATCH_ALL, EXPR_DATA_DROP, EXPR_ELEM_DROP, EXPR_EXTERN_CONVERT_ANY, EXPR_F16X8_ABS,
    EXPR_F16X8_ADD, EXPR_F16X8_CEIL, EXPR_F16X8_DEMOTE_F32X4_ZERO, EXPR_F16X8_DEMOTE_F64X2_ZERO, EXPR_F16X8_DIV,
    EXPR_F16X8_EQ, EXPR_F16X8_EXTRACT_LANE, EXPR_F16X8_FLOOR, EXPR_F16X8_GE, EXPR_F16X8_GT, EXPR_F16X8_LE,
    EXPR_F16X8_LT, EXPR_F16X8_MAX, EXPR_F16X8_MIN, EXPR_F16X8_MUL, EXPR_F16X8_NE, EXPR_F16X8_NEAREST_INT,
    EXPR_F16X8_NEG, EXPR_F16X8_PMAX, EXPR_F16X8_PMIN, EXPR_F16X8_QFMA, EXPR_F16X8_QFMS, EXPR_F16X8_REPLACE_LANE,
    EXPR_F16X8_SPLAT, EXPR_F16X8_SQRT, EXPR_F16X8_SUB, EXPR_F16X8_S_CONVERT_I16X8, EXPR_F16X8_TRUNC,
    EXPR_F16X8_U_CONVERT_I16X8, EXPR_F32X4_ABS, EXPR_F32X4_ADD, EXPR_F32X4_CEIL, EXPR_F32X4_DEMOTE_F64X2_ZERO,
    EXPR_F32X4_DIV, EXPR_F32X4_EQ, EXPR_F32X4_EXTRACT_LANE, EXPR_F32X4_FLOOR, EXPR_F32X4_GE, EXPR_F32X4_GT,
    EXPR_F32X4_LE, EXPR_F32X4_LT, EXPR_F32X4_MAX, EXPR_F32X4_MIN, EXPR_F32X4_MUL, EXPR_F32X4_NE,
    EXPR_F32X4_NEAREST_INT, EXPR_F32X4_NEG, EXPR_F32X4_PMAX, EXPR_F32X4_PMIN, EXPR_F32X4_PROMOTE_LOW_F16X8,
    EXPR_F32X4_QFMA, EXPR_F32X4_QFMS, EXPR_F32X4_RELAXED_MAX, EXPR_F32X4_RELAXED_MIN, EXPR_F32X4_REPLACE_LANE,
    EXPR_F32X4_SPLAT, EXPR_F32X4_SQRT, EXPR_F32X4_SUB, EXPR_F32X4_S_CONVERT_I32X4, EXPR_F32X4_TRUNC,
    EXPR_F32X4_U_CONVERT_I32X4, EXPR_F32_ABS, EXPR_F32_ADD, EXPR_F32_CEIL, EXPR_F32_CONVERT_F64, EXPR_F32_COPY_SIGN,
    EXPR_F32_DIV, EXPR_F32_EQ, EXPR_F32_FLOOR, EXPR_F32_GE, EXPR_F32_GT, EXPR_F32_LE, EXPR_F32_LT, EXPR_F32_MAX,
    EXPR_F32_MIN, EXPR_F32_MUL, EXPR_F32_NE, EXPR_F32_NEAREST_INT, EXPR_F32_NEG, EXPR_F32_REINTERPRET_I32,
    EXPR_F32_SQRT, EXPR_F32_SUB, EXPR_F32_S_CONVERT_I32, EXPR_F32_S_CONVERT_I64, EXPR_F32_TRUNC,
    EXPR_F32_U_CONVERT_I32, EXPR_F32_U_CONVERT_I64, EXPR_F64X2_ABS, EXPR_F64X2_ADD, EXPR_F64X2_CEIL,
    EXPR_F64X2_CONVERT_LOW_I32X4_S, EXPR_F64X2_CONVERT_LOW_I32X4_U, EXPR_F64X2_DIV, EXPR_F64X2_EQ,
    EXPR_F64X2_EXTRACT_LANE, EXPR_F64X2_FLOOR, EXPR_F64X2_GE, EXPR_F64X2_GT, EXPR_F64X2_LE, EXPR_F64X2_LT,
    EXPR_F64X2_MAX, EXPR_F64X2_MIN, EXPR_F64X2_MUL, EXPR_F64X2_NE, EXPR_F64X2_NEAREST_INT, EXPR_F64X2_NEG,
    EXPR_F64X2_PMAX, EXPR_F64X2_PMIN, EXPR_F64X2_PROMOTE_LOW_F32X4, EXPR_F64X2_QFMA, EXPR_F64X2_QFMS,
    EXPR_F64X2_RELAXED_MAX, EXPR_F64X2_RELAXED_MIN, EXPR_F64X2_REPLACE_LANE, EXPR_F64X2_SPLAT, EXPR_F64X2_SQRT,
    EXPR_F64X2_SUB, EXPR_F64X2_TRUNC, EXPR_F64_ABS, EXPR_F64_ADD, EXPR_F64_CEIL, EXPR_F64_CONVERT_F32,
    EXPR_F64_COPY_SIGN, EXPR_F64_DIV, EXPR_F64_EQ, EXPR_F64_FLOOR, EXPR_F64_GE, EXPR_F64_GT, EXPR_F64_LE, EXPR_F64_LT,
    EXPR_F64_MAX, EXPR_F64_MIN, EXPR_F64_MUL, EXPR_F64_NE, EXPR_F64_NEAREST_INT, EXPR_F64_NEG,
    EXPR_F64_REINTERPRET_I64, EXPR_F64_SQRT, EXPR_F64_SUB, EXPR_F64_S_CONVERT_I32, EXPR_F64_S_CONVERT_I64,
    EXPR_F64_TRUNC, EXPR_F64_U_CONVERT_I32, EXPR_F64_U_CONVERT_I64, EXPR_GLOBAL_GET, EXPR_I16X8_ABS, EXPR_I16X8_ADD,
    EXPR_I16X8_ADD_SAT_S, EXPR_I16X8_ADD_SAT_U, EXPR_I16X8_ALL_TRUE, EXPR_I16X8_BIT_MASK, EXPR_I16X8_DOT_I8X16_I7X16_S,
    EXPR_I16X8_EQ, EXPR_I16X8_EXTRACT_LANE_S, EXPR_I16X8_EXTRACT_LANE_U, EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S,
    EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U, EXPR_I16X8_EXT_MUL_HIGH_I8X16_S, EXPR_I16X8_EXT_MUL_HIGH_I8X16_U,
    EXPR_I16X8_EXT_MUL_LOW_I8X16_S, EXPR_I16X8_EXT_MUL_LOW_I8X16_U, EXPR_I16X8_GE_S, EXPR_I16X8_GE_U, EXPR_I16X8_GT_S,
    EXPR_I16X8_GT_U, EXPR_I16X8_LE_S, EXPR_I16X8_LE_U, EXPR_I16X8_LT_S, EXPR_I16X8_LT_U, EXPR_I16X8_MAX_S,
    EXPR_I16X8_MAX_U, EXPR_I16X8_MIN_S, EXPR_I16X8_MIN_U, EXPR_I16X8_MUL, EXPR_I16X8_NE, EXPR_I16X8_NEG,
    EXPR_I16X8_Q15_MUL_R_SAT_S, EXPR_I16X8_RELAXED_LANE_SELECT, EXPR_I16X8_RELAXED_Q15_MUL_RS, EXPR_I16X8_REPLACE_LANE,
    EXPR_I16X8_ROUNDING_AVERAGE_U, EXPR_I16X8_SHL, EXPR_I16X8_SHR_S, EXPR_I16X8_SHR_U, EXPR_I16X8_SPLAT,
    EXPR_I16X8_SUB, EXPR_I16X8_SUB_SAT_S, EXPR_I16X8_SUB_SAT_U, EXPR_I16X8_S_CONVERT_F16X8, EXPR_I16X8_S_CONVERT_I32X4,
    EXPR_I16X8_S_CONVERT_I8X16_HIGH, EXPR_I16X8_S_CONVERT_I8X16_LOW, EXPR_I16X8_U_CONVERT_F16X8,
    EXPR_I16X8_U_CONVERT_I32X4, EXPR_I16X8_U_CONVERT_I8X16_HIGH, EXPR_I16X8_U_CONVERT_I8X16_LOW, EXPR_I32X4_ABS,
    EXPR_I32X4_ADD, EXPR_I32X4_ALL_TRUE, EXPR_I32X4_BIT_MASK, EXPR_I32X4_DOT_I16X8_S, EXPR_I32X4_DOT_I8X16_I7X16_ADD_S,
    EXPR_I32X4_EQ, EXPR_I32X4_EXTRACT_LANE, EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S, EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U,
    EXPR_I32X4_EXT_MUL_HIGH_I16X8_S, EXPR_I32X4_EXT_MUL_HIGH_I16X8_U, EXPR_I32X4_EXT_MUL_LOW_I16X8_S,
    EXPR_I32X4_EXT_MUL_LOW_I16X8_U, EXPR_I32X4_GE_S, EXPR_I32X4_GE_U, EXPR_I32X4_GT_S, EXPR_I32X4_GT_U,
    EXPR_I32X4_LE_S, EXPR_I32X4_LE_U, EXPR_I32X4_LT_S, EXPR_I32X4_LT_U, EXPR_I32X4_MAX_S, EXPR_I32X4_MAX_U,
    EXPR_I32X4_MIN_S, EXPR_I32X4_MIN_U, EXPR_I32X4_MUL, EXPR_I32X4_NE, EXPR_I32X4_NEG, EXPR_I32X4_RELAXED_LANE_SELECT,
    EXPR_I32X4_RELAXED_TRUNC_F32X4_S, EXPR_I32X4_RELAXED_TRUNC_F32X4_U, EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO,
    EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO, EXPR_I32X4_REPLACE_LANE, EXPR_I32X4_SHL, EXPR_I32X4_SHR_S, EXPR_I32X4_SHR_U,
    EXPR_I32X4_SPLAT, EXPR_I32X4_SUB, EXPR_I32X4_S_CONVERT_F32X4, EXPR_I32X4_S_CONVERT_I16X8_HIGH,
    EXPR_I32X4_S_CONVERT_I16X8_LOW, EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO, EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO,
    EXPR_I32X4_U_CONVERT_F32X4, EXPR_I32X4_U_CONVERT_I16X8_HIGH, EXPR_I32X4_U_CONVERT_I16X8_LOW, EXPR_I32_ADD,
    EXPR_I32_AND, EXPR_I32_ATOMIC_ADD, EXPR_I32_ATOMIC_ADD16_U, EXPR_I32_ATOMIC_ADD8_U, EXPR_I32_ATOMIC_AND,
    EXPR_I32_ATOMIC_AND16_U, EXPR_I32_ATOMIC_AND8_U, EXPR_I32_ATOMIC_COMPARE_EXCHANGE,
    EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U, EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U, EXPR_I32_ATOMIC_EXCHANGE,
    EXPR_I32_ATOMIC_EXCHANGE16_U, EXPR_I32_ATOMIC_EXCHANGE8_U, EXPR_I32_ATOMIC_LOAD, EXPR_I32_ATOMIC_LOAD16_U,
    EXPR_I32_ATOMIC_LOAD8_U, EXPR_I32_ATOMIC_OR, EXPR_I32_ATOMIC_OR16_U, EXPR_I32_ATOMIC_OR8_U, EXPR_I32_ATOMIC_STORE,
    EXPR_I32_ATOMIC_STORE16_U, EXPR_I32_ATOMIC_STORE8_U, EXPR_I32_ATOMIC_SUB, EXPR_I32_ATOMIC_SUB16_U,
    EXPR_I32_ATOMIC_SUB8_U, EXPR_I32_ATOMIC_WAIT, EXPR_I32_ATOMIC_XOR, EXPR_I32_ATOMIC_XOR16_U, EXPR_I32_ATOMIC_XOR8_U,
    EXPR_I32_CLZ, EXPR_I32_CONST, EXPR_I32_CONVERT_I64, EXPR_I32_CTZ, EXPR_I32_DIV_S, EXPR_I32_DIV_U, EXPR_I32_EQ,
    EXPR_I32_EQZ, EXPR_I32_GE_S, EXPR_I32_GE_U, EXPR_I32_GT_S, EXPR_I32_GT_U, EXPR_I32_IOR, EXPR_I32_LE_S,
    EXPR_I32_LE_U, EXPR_I32_LT_S, EXPR_I32_LT_U, EXPR_I32_MUL, EXPR_I32_NE, EXPR_I32_POPCNT, EXPR_I32_REINTERPRET_F32,
    EXPR_I32_REM_S, EXPR_I32_REM_U, EXPR_I32_ROL, EXPR_I32_ROR, EXPR_I32_SHL, EXPR_I32_SHR_S, EXPR_I32_SHR_U,
    EXPR_I32_SUB, EXPR_I32_S_CONVERT_F32, EXPR_I32_S_CONVERT_F64, EXPR_I32_S_CONVERT_SAT_F32,
    EXPR_I32_S_CONVERT_SAT_F64, EXPR_I32_S_EXTEND_I16, EXPR_I32_S_EXTEND_I8, EXPR_I32_U_CONVERT_F32,
    EXPR_I32_U_CONVERT_F64, EXPR_I32_U_CONVERT_SAT_F32, EXPR_I32_U_CONVERT_SAT_F64, EXPR_I32_XOR, EXPR_I64X2_ABS,
    EXPR_I64X2_ADD, EXPR_I64X2_ALL_TRUE, EXPR_I64X2_BIT_MASK, EXPR_I64X2_EQ, EXPR_I64X2_EXTRACT_LANE,
    EXPR_I64X2_EXT_MUL_HIGH_I32X4_S, EXPR_I64X2_EXT_MUL_HIGH_I32X4_U, EXPR_I64X2_EXT_MUL_LOW_I32X4_S,
    EXPR_I64X2_EXT_MUL_LOW_I32X4_U, EXPR_I64X2_GE_S, EXPR_I64X2_GT_S, EXPR_I64X2_LE_S, EXPR_I64X2_LT_S, EXPR_I64X2_MUL,
    EXPR_I64X2_NE, EXPR_I64X2_NEG, EXPR_I64X2_RELAXED_LANE_SELECT, EXPR_I64X2_REPLACE_LANE, EXPR_I64X2_SHL,
    EXPR_I64X2_SHR_S, EXPR_I64X2_SHR_U, EXPR_I64X2_SPLAT, EXPR_I64X2_SUB, EXPR_I64X2_S_CONVERT_I32X4_HIGH,
    EXPR_I64X2_S_CONVERT_I32X4_LOW, EXPR_I64X2_U_CONVERT_I32X4_HIGH, EXPR_I64X2_U_CONVERT_I32X4_LOW, EXPR_I64_ADD,
    EXPR_I64_ADD128, EXPR_I64_AND, EXPR_I64_ATOMIC_ADD, EXPR_I64_ATOMIC_ADD16_U, EXPR_I64_ATOMIC_ADD32_U,
    EXPR_I64_ATOMIC_ADD8_U, EXPR_I64_ATOMIC_AND, EXPR_I64_ATOMIC_AND16_U, EXPR_I64_ATOMIC_AND32_U,
    EXPR_I64_ATOMIC_AND8_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE, EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U,
    EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U, EXPR_I64_ATOMIC_EXCHANGE,
    EXPR_I64_ATOMIC_EXCHANGE16_U, EXPR_I64_ATOMIC_EXCHANGE32_U, EXPR_I64_ATOMIC_EXCHANGE8_U, EXPR_I64_ATOMIC_LOAD,
    EXPR_I64_ATOMIC_LOAD16_U, EXPR_I64_ATOMIC_LOAD32_U, EXPR_I64_ATOMIC_LOAD8_U, EXPR_I64_ATOMIC_OR,
    EXPR_I64_ATOMIC_OR16_U, EXPR_I64_ATOMIC_OR32_U, EXPR_I64_ATOMIC_OR8_U, EXPR_I64_ATOMIC_STORE,
    EXPR_I64_ATOMIC_STORE16_U, EXPR_I64_ATOMIC_STORE32_U, EXPR_I64_ATOMIC_STORE8_U, EXPR_I64_ATOMIC_SUB,
    EXPR_I64_ATOMIC_SUB16_U, EXPR_I64_ATOMIC_SUB32_U, EXPR_I64_ATOMIC_SUB8_U, EXPR_I64_ATOMIC_WAIT,
    EXPR_I64_ATOMIC_XOR, EXPR_I64_ATOMIC_XOR16_U, EXPR_I64_ATOMIC_XOR32_U, EXPR_I64_ATOMIC_XOR8_U, EXPR_I64_CLZ,
    EXPR_I64_CTZ, EXPR_I64_DIV_S, EXPR_I64_DIV_U, EXPR_I64_EQ, EXPR_I64_EQZ, EXPR_I64_GE_S, EXPR_I64_GE_U,
    EXPR_I64_GT_S, EXPR_I64_GT_U, EXPR_I64_IOR, EXPR_I64_LE_S, EXPR_I64_LE_U, EXPR_I64_LT_S, EXPR_I64_LT_U,
    EXPR_I64_MUL, EXPR_I64_MUL_WIDE_S, EXPR_I64_MUL_WIDE_U, EXPR_I64_NE, EXPR_I64_POPCNT, EXPR_I64_REINTERPRET_F64,
    EXPR_I64_REM_S, EXPR_I64_REM_U, EXPR_I64_ROL, EXPR_I64_ROR, EXPR_I64_SHL, EXPR_I64_SHR_S, EXPR_I64_SHR_U,
    EXPR_I64_SUB, EXPR_I64_SUB128, EXPR_I64_S_CONVERT_F32, EXPR_I64_S_CONVERT_F64, EXPR_I64_S_CONVERT_I32,
    EXPR_I64_S_CONVERT_SAT_F32, EXPR_I64_S_CONVERT_SAT_F64, EXPR_I64_S_EXTEND_I16, EXPR_I64_S_EXTEND_I32,
    EXPR_I64_S_EXTEND_I8, EXPR_I64_U_CONVERT_F32, EXPR_I64_U_CONVERT_F64, EXPR_I64_U_CONVERT_I32,
    EXPR_I64_U_CONVERT_SAT_F32, EXPR_I64_U_CONVERT_SAT_F64, EXPR_I64_XOR, EXPR_I8X16_ABS, EXPR_I8X16_ADD,
    EXPR_I8X16_ADD_SAT_S, EXPR_I8X16_ADD_SAT_U, EXPR_I8X16_ALL_TRUE, EXPR_I8X16_BIT_MASK, EXPR_I8X16_EQ,
    EXPR_I8X16_EXTRACT_LANE_S, EXPR_I8X16_EXTRACT_LANE_U, EXPR_I8X16_GE_S, EXPR_I8X16_GE_U, EXPR_I8X16_GT_S,
    EXPR_I8X16_GT_U, EXPR_I8X16_LE_S, EXPR_I8X16_LE_U, EXPR_I8X16_LT_S, EXPR_I8X16_LT_U, EXPR_I8X16_MAX_S,
    EXPR_I8X16_MAX_U, EXPR_I8X16_MIN_S, EXPR_I8X16_MIN_U, EXPR_I8X16_NE, EXPR_I8X16_NEG, EXPR_I8X16_POPCNT,
    EXPR_I8X16_RELAXED_LANE_SELECT, EXPR_I8X16_RELAXED_SWIZZLE, EXPR_I8X16_REPLACE_LANE, EXPR_I8X16_ROUNDING_AVERAGE_U,
    EXPR_I8X16_SHL, EXPR_I8X16_SHR_S, EXPR_I8X16_SHR_U, EXPR_I8X16_SPLAT, EXPR_I8X16_SUB, EXPR_I8X16_SUB_SAT_S,
    EXPR_I8X16_SUB_SAT_U, EXPR_I8X16_SWIZZLE, EXPR_I8X16_S_CONVERT_I16X8, EXPR_I8X16_U_CONVERT_I16X8, EXPR_IF,
    EXPR_LOOP, EXPR_MEMORY_COPY, EXPR_MEMORY_FILL, EXPR_MEMORY_GROW, EXPR_MEMORY_INIT, EXPR_REF_AS_NON_NULL,
    EXPR_REF_CAST, EXPR_REF_CAST_NOP, EXPR_REF_CAST_NULL, EXPR_REF_EQ, EXPR_REF_IS_NULL, EXPR_REF_TEST,
    EXPR_REF_TEST_NULL, EXPR_RETHROW, EXPR_RETURN_CALL_INDIRECT, EXPR_RETURN_CALL_REF, EXPR_S128_AND,
    EXPR_S128_AND_NOT, EXPR_S128_NOT, EXPR_S128_OR, EXPR_S128_SELECT, EXPR_S128_XOR, EXPR_STRING_CONCAT,
    EXPR_STRING_CONST, EXPR_STRING_ENCODE_LOSSY_UTF8_ARRAY, EXPR_STRING_ENCODE_UTF8_ARRAY,
    EXPR_STRING_ENCODE_WTF16_ARRAY, EXPR_STRING_ENCODE_WTF8_ARRAY, EXPR_STRING_NEW_LOSSY_UTF8,
    EXPR_STRING_NEW_LOSSY_UTF8_ARRAY, EXPR_STRING_NEW_UTF8, EXPR_STRING_NEW_UTF8_ARRAY, EXPR_STRING_NEW_UTF8_ARRAY_TRY,
    EXPR_STRING_NEW_UTF8_TRY, EXPR_STRING_NEW_WTF16, EXPR_STRING_NEW_WTF16_ARRAY, EXPR_STRING_NEW_WTF8,
    EXPR_STRING_NEW_WTF8_ARRAY, EXPR_STRING_VIEW_ITER_SLICE, EXPR_STRING_VIEW_WTF16_SLICE, EXPR_STRING_VIEW_WTF8_SLICE,
    EXPR_STRUCT_ATOMIC_ADD, EXPR_STRUCT_ATOMIC_AND, EXPR_STRUCT_ATOMIC_EXCHANGE, EXPR_STRUCT_ATOMIC_OR,
    EXPR_STRUCT_ATOMIC_SUB, EXPR_STRUCT_ATOMIC_XOR, EXPR_STRUCT_NEW, EXPR_STRUCT_NEW_DEFAULT,
    EXPR_STRUCT_NEW_DEFAULT_DESC, EXPR_TABLE_COPY, EXPR_TABLE_FILL, EXPR_TABLE_INIT, EXPR_THROW, EXPR_THROW_REF,
    EXPR_TRY, EXPR_UNREACHABLE, EXPR_V128_ANY_TRUE, GC_PREFIX, TrapReason, WasmOpcode, WasmOpcodes,
};
use crate::src::wasm::wasm_subtyping::{equivalent_types, is_subtype_of_value_type};
use crate::src::wasm::wasm_tier::{ExecutionTier, ForDebugging};
use crate::src::wasm::wasm_tracing::{GlobalTracingInfo, MemoryTracingInfo};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{IntVector, ZoneMapLess, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Further information about a location for a deopt: A call_ref can either be
/// just an inline call (that didn't cause a deopt) with a deopt happening within
/// the inlinee or it could be the deopt point itself. This changes whether the
/// relevant stackstate is the one before the call or after the call.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LocationKindForDeopt {
    None,
    /// The location is the point of an eager deopt.
    EagerDeopt,
    /// The loation is an inlined call, not a deopt.
    InlinedCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffOptions {
    /// func_index is non-optional. Make it const with no default value to force
    /// assigning a value to this field on aggregate initialization.
    pub func_index: i32,
    pub for_debugging: ForDebugging,
    pub counter_updates: Ptr<DelayedCounterUpdates>,
    pub detected_features: Ptr<WasmDetectedFeatures>,
    pub breakpoints: Vector<i32>,
    pub dead_breakpoints: Vector<i32>,
    pub debug_sidetable: Ptr<unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>,
    pub max_steps: Ptr<i32>,
    pub deopt_info_bytecode_offset: u32,
    pub deopt_location_kind: LocationKindForDeopt,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct assert_field_size<const EXPECTED_SIZE: i32> {
    pub _empty: u8,
}

impl assert_field_size<1> {
    pub const SIZE: i32 = 1;
}

impl assert_field_size<8> {
    pub const SIZE: i32 = 8;
}

/// Returns the complexity cost of an opcode for fuzzer step tracking.
/// These weights are chosen to reflect the backend complexity (TurboFan/
/// Turboshaft graph size and edge density) and runtime cost.
/// By charging more for complex opcodes, we prevent fuzzer-generated modules
/// from exceeding backend limits (like register allocation timeouts).
#[inline]
pub unsafe fn get_opcode_cost(opcode: WasmOpcode) -> i32 {
    match opcode {
        // Opcodes that trigger memory growth and external memory reallocation.
        // Memory allocation, zeroing, and external memory GC accounting have high
        // overhead, so we charge a higher static cost to prevent GC thrashing in
        // loops.
        EXPR_MEMORY_GROW => 10000,
        // Opcodes that trigger runtime calls and process bulk data.
        // These can have execution times significantly higher than a single
        // instruction and often involve complex backend lowering.
        EXPR_MEMORY_COPY
        | EXPR_MEMORY_FILL
        | EXPR_MEMORY_INIT
        | EXPR_DATA_DROP
        | EXPR_TABLE_COPY
        | EXPR_TABLE_FILL
        | EXPR_TABLE_INIT
        | EXPR_ELEM_DROP
        | EXPR_ARRAY_COPY
        | EXPR_ARRAY_FILL
        | EXPR_ARRAY_INIT_DATA
        | EXPR_ARRAY_INIT_ELEM
        | EXPR_STRING_NEW_WTF8_ARRAY
        | EXPR_STRING_NEW_WTF16_ARRAY
        | EXPR_STRING_NEW_UTF8_ARRAY
        | EXPR_STRING_NEW_LOSSY_UTF8_ARRAY
        | EXPR_STRING_NEW_UTF8_ARRAY_TRY
        | EXPR_STRING_ENCODE_WTF8_ARRAY
        | EXPR_STRING_ENCODE_WTF16_ARRAY
        | EXPR_STRING_ENCODE_UTF8_ARRAY
        | EXPR_STRING_ENCODE_LOSSY_UTF8_ARRAY
        | EXPR_I32_ATOMIC_WAIT
        | EXPR_I64_ATOMIC_WAIT
        | EXPR_STRING_CONST
        | EXPR_STRING_CONCAT
        | EXPR_STRING_VIEW_WTF8_SLICE
        | EXPR_STRING_VIEW_WTF16_SLICE
        | EXPR_STRING_VIEW_ITER_SLICE
        | EXPR_THROW
        | EXPR_RETHROW
        | EXPR_THROW_REF => 1000,
        // Opcodes that perform heap allocations or introduce high edge density in
        // the backend. These significantly increase register allocator pressure and
        // graph complexity.
        EXPR_STRUCT_NEW
        | EXPR_STRUCT_NEW_DEFAULT
        | EXPR_STRUCT_NEW_DEFAULT_DESC
        | EXPR_ARRAY_NEW
        | EXPR_ARRAY_NEW_DEFAULT
        | EXPR_ARRAY_NEW_FIXED
        | EXPR_ARRAY_NEW_DATA
        | EXPR_ARRAY_NEW_ELEM
        | EXPR_STRING_NEW_WTF8
        | EXPR_STRING_NEW_WTF16
        | EXPR_STRING_NEW_UTF8
        | EXPR_STRING_NEW_LOSSY_UTF8
        | EXPR_STRING_NEW_UTF8_TRY
        | EXPR_CALL_INDIRECT
        | EXPR_CALL_REF
        | EXPR_RETURN_CALL_INDIRECT
        | EXPR_RETURN_CALL_REF
        | EXPR_BR_TABLE
        | EXPR_TRY
        | EXPR_CATCH
        | EXPR_CATCH_ALL => 20,
        // Opcodes that introduce simple control flow branches or type checks.
        // Each of these typically results in at least one additional block in
        // TurboFan/Turboshaft.
        EXPR_IF
        | EXPR_LOOP
        | EXPR_BR_IF
        | EXPR_BR_ON_NULL
        | EXPR_BR_ON_NON_NULL
        | EXPR_BR_ON_CAST
        | EXPR_BR_ON_CAST_FAIL
        | EXPR_REF_TEST
        | EXPR_REF_TEST_NULL
        | EXPR_REF_CAST
        | EXPR_REF_CAST_NULL
        | EXPR_REF_CAST_NOP
        | EXPR_ANY_CONVERT_EXTERN
        | EXPR_EXTERN_CONVERT_ANY => 5,
        // Baseline for simple instructions that typically map to a small number of
        // machine instructions within a single block.
        _ => 1,
    }
}

pub const INT_PTR_KIND: ValueKind = LiftoffAssembler::INT_PTR_KIND;

pub const SMI_KIND: ValueKind = LiftoffAssembler::SMI_KIND;

/// On all other platforms, just store the Label directly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MovableLabel {
    pub label: Label,
}

impl MovableLabel {
    #[inline]
    pub unsafe fn new(p1: Ptr<Zone>) -> Self { Self { label: Label::new() } }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<Label> { self.label.p() }
}

rt::forward!(MovableLabel as NewWithZone<Ptr<Zone>, false, (), (), (), false>: new(p1: Ptr<Zone>) -> Self = Self::new);

pub unsafe fn get_lowered_call_descriptor(zone: Ptr<Zone>, call_desc: Ptr<CallDescriptor>) -> Ptr<CallDescriptor> {
    if SYSTEM_POINTER_SIZE == 4 { get_i32_wasm_call_descriptor(zone, call_desc) } else { call_desc }
}

#[inline]
pub unsafe fn get_compare_condition(opcode: WasmOpcode) -> Condition {
    match opcode {
        EXPR_I32_EQ => Condition::EQUAL,
        EXPR_I32_NE => Condition::NOT_EQUAL,
        EXPR_I32_LT_S => Condition::LESS_THAN,
        EXPR_I32_LT_U => Condition::UNSIGNED_LESS_THAN,
        EXPR_I32_GT_S => Condition::GREATER_THAN,
        EXPR_I32_GT_U => Condition::UNSIGNED_GREATER_THAN,
        EXPR_I32_LE_S => Condition::LESS_THAN_EQUAL,
        EXPR_I32_LE_U => Condition::UNSIGNED_LESS_THAN_EQUAL,
        EXPR_I32_GE_S => Condition::GREATER_THAN_EQUAL,
        EXPR_I32_GE_U => Condition::UNSIGNED_GREATER_THAN_EQUAL,
        _ => unreachable!(),
    }
}

/// Builds a {DebugSideTable}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSideTableBuilder {
    pub num_locals: i32,
    /// Keep a snapshot of the stack of the last entry, to generate a delta to the
    /// next entry.
    pub last_values: vector<EntryValue, allocator<EntryValue>>,
    pub entries: vector<DebugSideTableBuilderEntryBuilder, allocator<DebugSideTableBuilderEntryBuilder>>,
    /// Keep OOL code entries separate so we can do proper delta-encoding (more
    /// entries might be added between the existing {entries} and the
    /// {ool_entries}). Store the entries in a list so the pointer is not
    /// invalidated by adding more entries.
    pub last_ool_values: vector<EntryValue, allocator<EntryValue>>,
    pub ool_entries: list<DebugSideTableBuilderEntryBuilder, allocator<DebugSideTableBuilderEntryBuilder>>,
}

impl DebugSideTableBuilder {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().num_locals = -1;
        self.m().last_values = vector::<EntryValue, allocator<EntryValue>>::new();
        self.m().entries =
            vector::<DebugSideTableBuilderEntryBuilder, allocator<DebugSideTableBuilderEntryBuilder>>::new();
        self.m().last_ool_values = vector::<EntryValue, allocator<EntryValue>>::new();
        self.ool_entries.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.ool_entries.destroy::<()>();
        self.last_ool_values.destroy();
        self.entries.destroy_2();
        self.last_values.destroy();
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AssumeSpilling {
    /// All register values will be spilled before the pc covered by the debug
    /// side table entry. Register slots will be marked as stack slots in the
    /// generated debug side table entry.
    AssumeSpilling,
    /// Register slots will be written out as they are.
    AllowRegisters,
    /// Register slots cannot appear since we already spilled.
    DidSpill,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSideTableBuilderEntryBuilder {
    pub pc_offset: i32,
    pub stack_height: i32,
    pub changed_values: vector<EntryValue, allocator<EntryValue>>,
}

impl DebugSideTableBuilderEntryBuilder {
    #[inline]
    pub unsafe fn new(
        pc_offset: i32,
        stack_height: i32,
        changed_values: Ptr<vector<EntryValue, allocator<EntryValue>>>,
    ) -> Self {
        Self { pc_offset, stack_height, changed_values: vector::new_move(changed_values) }
    }

    #[inline]
    pub unsafe fn to_table_entry(&self, ret: Ptr<DebugSideTableEntry>) {
        *ret.m() = {
            DebugSideTableEntry::with_stack_height(
                self.pc_offset,
                self.stack_height,
                Ptr::to(&mut rt::scoped(vector::new_move(self.changed_values.p())).0),
            )
        };
    }

    #[inline]
    pub unsafe fn minimize_based_on_previous_stack(&self, last_values: Ptr<vector<EntryValue, allocator<EntryValue>>>) {
        let dst = self.changed_values.begin_mut();
        let end = self.changed_values.end_mut();
        let src = dst;
        while !eq_wrap_iter(src, end) {
            'next: {
                if src.index < last_values.size() as i32 && (*src.deref()).eq(last_values.index(src.index as usize)) {
                    break 'next;
                }
                if !eq_wrap_iter(dst, src) {
                    *dst.deref().m() = *src.deref();
                }
                dst.inc();
            }
            src.inc();
        }
        self.changed_values.erase_wrap_iter(__wrap_iter::from_ptr(dst), __wrap_iter::from_ptr(end));
    }

    #[inline]
    pub unsafe fn set_pc_offset(&self, new_pc_offset: i32) { self.m().pc_offset = new_pc_offset; }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            pc_offset: other.pc_offset,
            stack_height: other.stack_height,
            changed_values: vector::new_move(other.changed_values.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.changed_values.destroy(); }
}

impl DebugSideTableBuilder {
    /// Adds a new entry in regular code.
    #[inline]
    pub unsafe fn new_entry(&self, mut pc_offset: i32, values: Vector<EntryValue>) {
        rt::temp!(t, vector<EntryValue, allocator<EntryValue>>);
        self.entries.emplace_back_ref::<i32, vector<EntryValue, allocator<EntryValue>>, i32, i32>(
            pc_offset.p(),
            Ptr::to(&mut (values.size() as i32)),
            {
                Self::get_changed_stack_values(t.p(), self.last_values.p(), values);
                t.live()
            },
        );
    }

    /// Adds a new entry for OOL code, and returns a pointer to a builder for
    /// modifying that entry.
    #[inline]
    pub unsafe fn new_ool_entry(&self, values: Vector<EntryValue>) -> Ptr<DebugSideTableBuilderEntryBuilder> {
        let no_pc_offset_yet: i32 = -1;
        {
            rt::temp!(t, vector<EntryValue, allocator<EntryValue>>);
            self.ool_entries.emplace_back_2::<_, vector<EntryValue, allocator<EntryValue>>, _, vector<EntryValue, allocator<EntryValue>>, i32>(no_pc_offset_yet.p(), Ptr::to(&mut (values.size() as i32)), {
                Self::get_changed_stack_values(t.p(), self.last_ool_values.p(), values);
                t.live()
            });
        }
        self.ool_entries.back_mut()
    }

    #[inline]
    pub unsafe fn set_num_locals(&self, num_locals: i32) {
        rt::dcheck!(-1 == self.num_locals);
        rt::dcheck!(0 <= num_locals);
        self.m().num_locals = num_locals;
    }

    #[inline]
    pub unsafe fn generate_debug_side_table(&self) -> unique_ptr<DebugSideTable, default_delete<DebugSideTable>> {
        rt::dcheck!(0 <= self.num_locals);
        // Connect {entries} and {ool_entries} by removing redundant stack
        // information from the first {ool_entries} entry (based on
        // {last_values}).
        if !self.entries.empty() && !self.ool_entries.empty() {
            self.ool_entries.front_mut().minimize_based_on_previous_stack(self.last_values.p());
        }
        rt::scoped!(vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>, entries = vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::new());
        entries.reserve_2(self.entries.size().wrapping_add(self.ool_entries.size()));
        for entry in rt::each(self.entries.begin_mut().__i, self.entries.end_mut().__i) {
            rt::object!(DebugSideTableEntry, t = entry.to_table_entry());
            entries.push_back_move_2(t);
        }
        let begin = self.ool_entries.begin_mut();
        let end = self.ool_entries.end_mut();
        while ne(begin, end) {
            {
                let entry = begin.deref();
                rt::object!(DebugSideTableEntry, t = entry.to_table_entry());
                entries.push_back_move_2(t);
            }
            begin.inc();
        }
        // DCHECK(std::is_sorted(entries.begin(), entries.end(), [](Entry& a, Entry& b) { return a.pc_offset() <
        //     b.pc_offset(); }));
        make_unique_with_args_6(self.num_locals, entries.p())
    }

    #[inline]
    pub unsafe fn get_changed_stack_values(
        ret: Ptr<vector<EntryValue, allocator<EntryValue>>>,
        last_values: Ptr<vector<EntryValue, allocator<EntryValue>>>,
        values: Vector<EntryValue>,
    ) {
        *ret.m() = vector::new();
        let _changed_values = rt::guard(ret);
        let old_stack_size = last_values.size() as i32;
        last_values.resize(values.size());
        let mut index: i32 = 0;
        for value in rt::each(values.begin(), values.end()) {
            if index >= old_stack_size || !(*last_values.index_mut(index as usize)).eq(value) {
                ret.push_back_copy_3(value);
                *last_values.index_mut(index as usize).m() = *value;
            }
            index = index.wrapping_add(1);
        }
        core::mem::forget(_changed_values);
    }
}

impl rt::Destroy for DebugSideTableBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugSideTableBuilder) { DebugSideTableBuilder::destroy(&*this) }
}

rt::forward!(DebugSideTableBuilderEntryBuilder as NewWithZone<Ptr<DebugSideTableBuilderEntryBuilder>, false, (), (), (), false>: new(other: Ptr<DebugSideTableBuilderEntryBuilder>) -> Self = Self::new_move);

pub unsafe fn check_bailout_allowed(reason: LiftoffBailoutReason, detail: Ptr<i8>, env: Ptr<CompilationEnv>) {
    // Decode errors are ok.
    if matches!(reason, LiftoffBailoutReason::DecodeError) {
        return;
    }
    // --liftoff-only ensures that tests actually exercise the Liftoff path
    // without bailing out. We also fail for missing CPU support, to avoid
    // running any TurboFan code under --liftoff-only.
    if V8_FLAGS.liftoff_only.to_value() {
        fatal!(c"--liftoff-only: treating bailout as fatal error. Cause: %s".p(), detail);
    }
    // Missing CPU features are generally OK, except with --liftoff-only.
    if matches!(reason, LiftoffBailoutReason::MissingCPUFeature) {
        return;
    }
    // If --enable-testing-opcode-in-wasm is set, we are expected to bailout with
    // "testing opcode".
    if FlagValues::ENABLE_TESTING_OPCODE_IN_WASM.to_value() && strcmp(detail.raw(), c"testing opcode".as_ptr()) == 0 {
        return;
    }
    let experimental_features =
        WasmEnabledFeatures { base: EnumSet::<WasmEnabledFeature, i32> { bits: 127, _of: PhantomData } };
    // Bailout is allowed if any experimental feature is enabled.
    if env.enabled_features.contains_any(experimental_features.base) {
        return;
    }
    // Otherwise, bailout is not allowed.
    fatal!(c"Liftoff bailout should not happen. Cause: %s\n".p(), detail)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TempRegisterScope {
    pub free_temps: LiftoffRegList,
}

impl TempRegisterScope {
    #[inline]
    pub unsafe fn new() -> Self { Self { free_temps: LiftoffRegList::new() } }

    #[inline]
    pub unsafe fn acquire(&self, rc: RegClass) -> LiftoffRegister {
        let candidates = self.free_temps.bitand(get_cache_reg_list(rc));
        rt::dcheck!(!candidates.is_empty());
        self.free_temps.clear(candidates.get_first_reg_set())
    }

    #[inline]
    pub unsafe fn return_(&self, temp: LiftoffRegister) {
        rt::dcheck!(!self.free_temps.has(temp));
        self.free_temps.set_liftoff_register(temp);
    }

    #[inline]
    pub unsafe fn return_register(&self, temp: Ptr<Register>) {
        self.return_(LiftoffRegister::new(*temp));
        *temp.m() = NO_REG;
    }

    #[inline]
    pub unsafe fn add_temp_registers(
        &self,
        count: i32,
        rc: RegClass,
        lasm: Ptr<LiftoffAssembler>,
        pinned: LiftoffRegList,
    ) -> LiftoffRegList {
        let temps = LiftoffRegList::new();
        pinned.bitor_assign(self.free_temps);
        for _ in 0..count {
            temps.set_liftoff_register(lasm.get_unused_register_reg_class(rc, pinned.bitor(temps)));
        }
        self.free_temps.bitor_assign(temps);
        temps
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedTempRegister {
    pub reg: LiftoffRegister,
    pub temp_scope: Ptr<TempRegisterScope>,
}

impl ScopedTempRegister {
    #[inline]
    pub unsafe fn new(temp_scope: Ptr<TempRegisterScope>, rc: RegClass) -> Self {
        Self { reg: temp_scope.acquire(rc), temp_scope }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let this = Self { reg: other.reg, temp_scope: other.temp_scope };
        other.m().temp_scope = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.temp_scope.is_null() {
            self.reset();
        }
    }

    #[inline]
    // DCHECK_NOT_NULL(temp_scope);
    pub unsafe fn reg(&self) -> LiftoffRegister { self.reg }

    #[inline]
    pub unsafe fn gp_reg(&self) -> Register { self.reg().gp() }

    #[inline]
    pub unsafe fn reset(&self) {
        rt::dcheck!(!self.temp_scope.is_null());
        self.temp_scope.return_(self.reg);
        self.m().temp_scope = Ptr::null();
    }
}

impl rt::Destroy for ScopedTempRegister {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedTempRegister) { ScopedTempRegister::destroy(&*this) }
}

/// The Custom Descriptors proposal provides a way to configure JS-side
/// prototypes by calling a compile-time import from the start function,
/// passing three large arrays to it.
/// To speed up that operation, we detect this pattern, and avoid materializing
/// the arrays by instead calling a runtime function that reads the respective
/// element/data segments directly. This class provides the pattern-matching
/// logic.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeSetupSequenceDetector {
    pub base: Decoder,
    pub module: Ptr<WasmModule>,
    pub function_index: u32,
    pub global_offset: u32,
    pub final_call_position: u32,
    pub final_call_pc: Ptr<u8>,
    /// Collects certain constants found while detecting the right sequence,
    /// to be emitted into the fast-path code.
    pub recorded_constants: array<u32, 9>,
}

rt::derives!(PrototypeSetupSequenceDetector, base: Decoder);

impl PrototypeSetupSequenceDetector {
    #[inline]
    pub unsafe fn destroy(&self) { Decoder::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, start: Ptr<u8>, end: Ptr<u8>, offset: u32, module: Ptr<WasmModule>) {
        *self.p().cast::<Decoder>().m() = Decoder::with_start(start, end, offset);
        self.m().vptr = Ptr::new(rt::table!(PROTOTYPE_SETUP_SEQUENCE_DETECTOR_VTABLE));
        self.m().module = module;
        self.m().function_index = !0;
        self.m().global_offset = !0;
        self.m().final_call_position = 0;
        self.m().final_call_pc = Ptr::null();
    }

    #[inline]
    pub unsafe fn detect_sequence(&self, cache_state: Ptr<CacheState>) -> bool {
        // Look back: we must just have gotten two i32 constants (probably via
        // i32.const, but as long as they're on the value stack we don't care
        // how they got there).
        rt::dcheck!(2 <= cache_state.stack_height());
        let start1 = cache_state.stack_state.end_mut().offset(-2);
        if !start1.is_const() {
            return false;
        }
        if !matches!(start1.kind(), ValueKind::I32) {
            return false;
        }
        *self.recorded_constants.index_mut(0).m() = start1.i32_const() as u32;
        let length1 = cache_state.stack_state.end_mut().offset(-1);
        if !length1.is_const() {
            return false;
        }
        if !matches!(length1.kind(), ValueKind::I32) {
            return false;
        }
        *self.recorded_constants.index_mut(1).m() = length1.i32_const() as u32;
        // Look ahead to the rest of the sequence.
        //
        // array.new_elem $array-of-externref
        if !self.expect_array_new_segment(
            EXPR_ARRAY_NEW_ELEM,
            Self::ARRAY_OF_EXTERN,
            *self.recorded_constants.index_mut(0),
            *self.recorded_constants.index_mut(1),
            self.recorded_constants.index_mut(2),
        ) {
            return false;
        }
        // i32.const start
        // i32.const end
        if !self.expect_i32_const(self.recorded_constants.index_mut(3)) {
            return false;
        }
        if !self.expect_i32_const(self.recorded_constants.index_mut(4)) {
            return false;
        }
        // array.new_elem $array-of-funcref
        if !self.expect_array_new_segment(
            EXPR_ARRAY_NEW_ELEM,
            Self::ARRAY_OF_FUNC,
            *self.recorded_constants.index_mut(3),
            *self.recorded_constants.index_mut(4),
            self.recorded_constants.index_mut(5),
        ) {
            return false;
        }
        // i32.const start
        // i32.const end
        if !self.expect_i32_const(self.recorded_constants.index_mut(6)) {
            return false;
        }
        if !self.expect_i32_const(self.recorded_constants.index_mut(7)) {
            return false;
        }
        // array.new_data $array-of-i8
        if !self.expect_array_new_segment(
            EXPR_ARRAY_NEW_DATA,
            Self::ARRAY_OF_I8,
            *self.recorded_constants.index_mut(6),
            *self.recorded_constants.index_mut(7),
            self.recorded_constants.index_mut(8),
        ) {
            return false;
        }
        // global.get $constructors
        if !self.expect_global_get_imported_immutable_externref() {
            return false;
        }
        // call $configureAll
        self.m().final_call_position = self.position();
        self.m().final_call_pc = self.pc();
        if !self.expect_call_well_known_import(
            WellKnownImport::ConfigureAllPrototypes,
            TypeCanonicalizer::PREDEFINED_SIG_INDEX_CONFIGURE_ALL,
        ) {
            return false;
        }
        self.ok()
    }

    #[inline]
    pub unsafe fn function_index(&self) -> i32 { self.function_index as i32 }

    #[inline]
    pub unsafe fn global_offset(&self) -> i32 { self.global_offset as i32 }

    #[inline]
    pub unsafe fn final_call_position(&self) -> u32 { self.final_call_position }

    #[inline]
    pub unsafe fn final_call_pc(&self) -> Ptr<u8> { self.final_call_pc }

    #[inline]
    pub unsafe fn recorded_constant(&self, i: i32) -> u32 { *self.recorded_constants.index(i as usize) }
}

pub static NO_TRACE: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::null());

impl PrototypeSetupSequenceDetector {
    pub const ARRAY_OF_EXTERN: CanonicalTypeIndex = TypeCanonicalizer::PREDEFINED_ARRAY_EXTERN_REF_INDEX;

    pub const ARRAY_OF_FUNC: CanonicalTypeIndex = TypeCanonicalizer::PREDEFINED_ARRAY_FUNC_REF_INDEX;

    pub const ARRAY_OF_I8: CanonicalTypeIndex = TypeCanonicalizer::PREDEFINED_ARRAY_I8_INDEX;

    #[inline]
    pub unsafe fn expect_array_new_segment(
        &self,
        opcode: WasmOpcode,
        type_: CanonicalTypeIndex,
        start: u32,
        length: u32,
        recorded_segment_index: Ptr<u32>,
    ) -> bool {
        if self.consume_u8(c"uint8_t".p()) as i32 != GC_PREFIX as i32 {
            return false;
        }
        if self.consume_u8(c"uint8_t".p()) as i32 != (opcode & 0xFF) as i32 {
            return false;
        }
        let actual_type = ModuleTypeIndex { base: TypeIndex { index: self.consume_u32v(*NO_TRACE.p()) } };
        if !self.module.has_array(actual_type) {
            return false;
        }
        if !self.module.canonical_type_id(actual_type).eq(type_) {
            return false;
        }
        let segment_index = self.consume_u32v(*NO_TRACE.p());
        let element_type = self.module.array_type(actual_type).element_type();
        if element_type.is_ref() {
            if segment_index as usize >= self.module.elem_segments.size() {
                return false;
            }
            let segment_length = self.module.elem_segments.index(segment_index as usize).element_count;
            if start > segment_length {
                return false;
            }
            if length > segment_length.wrapping_sub(start) {
                return false;
            }
        } else {
            if segment_index >= self.module.num_declared_data_segments {
                return false;
            }
            // We can't inspect the segment yet, because it comes after the code
            // section and we might be streaming.
        }
        if length > WasmArray::max_length_u32(element_type.value_kind_size() as u32) as u32 {
            return false;
        }
        *recorded_segment_index.m() = segment_index;
        true
    }

    #[inline]
    pub unsafe fn expect_i32_const(&self, record: Ptr<u32>) -> bool {
        if self.consume_u8(c"uint8_t".p()) as i32 != EXPR_I32_CONST as i32 {
            return false;
        }
        *record.m() = self.consume_i32v(*NO_TRACE.p()) as u32; // Constant value.
        true
    }

    #[inline]
    pub unsafe fn expect_global_get_imported_immutable_externref(&self) -> bool {
        if self.consume_u8(c"uint8_t".p()) as i32 != EXPR_GLOBAL_GET as i32 {
            return false;
        }
        let global_index = self.consume_u32v(*NO_TRACE.p());
        if global_index >= self.module.num_imported_globals {
            return false;
        }
        let global = self.module.globals.index(global_index as usize);
        if !WASM_EXTERN_REF.eq(global.type_) {
            return false;
        }
        if global.mutability {
            return false;
        }
        self.m().global_offset = *global.index_in_buffer();
        true
    }

    #[inline]
    pub unsafe fn expect_call_well_known_import(&self, wki: WellKnownImport, sig: CanonicalTypeIndex) -> bool {
        if self.consume_u8(c"uint8_t".p()) as i32 != EXPR_CALL_FUNCTION as i32 {
            return false;
        }
        self.m().function_index = self.consume_u32v(*NO_TRACE.p());
        if self.function_index >= self.module.num_imported_functions {
            return false;
        }
        if !self.module.canonical_sig_id(self.module.functions.index(self.function_index as usize).sig_index).eq(sig) {
            return false;
        }
        // This isn't load bearing (due to code caching, we need to check at
        // runtime), it's just an early bailout to not emit the fast path when
        // the dynamic check can't possibly succeed.
        let current_import_status = self.module.type_feedback.well_known_imports.get(self.function_index as i32);
        if !matches!(current_import_status, WellKnownImport::Uninstantiated) && current_import_status != wki {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeSetupSequenceDetectorVtable {
    pub destroy: unsafe fn(*mut PrototypeSetupSequenceDetector),
    pub delete: unsafe fn(*mut PrototypeSetupSequenceDetector),
    pub on_first_error: unsafe fn(*mut PrototypeSetupSequenceDetector),
}

impl rt::Destroy for PrototypeSetupSequenceDetector {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrototypeSetupSequenceDetector) { PrototypeSetupSequenceDetector::destroy(&*this) }
}

pub static PROTOTYPE_SETUP_SEQUENCE_DETECTOR_VTABLE: rt::Const<(rt::VTable<PrototypeSetupSequenceDetectorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PrototypeSetupSequenceDetectorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_first_error: |p0| unsafe { Ptr::new(p0 as *mut Decoder).on_first_error() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffCompiler {
    pub asm: LiftoffAssembler,
    pub return_label: Label,
    pub return_label_state: CacheState,
    pub falls_through_to_implicit_return: bool,
    /// Used for merging code generation of subsequent operations (via look-ahead).
    /// Set by the first opcode, reset by the second.
    pub outstanding_op: WasmOpcode,
    /// End of a longer optimized sequence identified via lookahead. Is nullptr
    /// when we're not currently in the middle of such a sequence.
    pub prototype_setup_end: Ptr<FastPathEndState>,
    /// {supported_types} is updated in {maybe_bailout_for_unsupported_type}.
    pub supported_types: EnumSet<ValueKind>,
    pub descriptor: Ptr<CallDescriptor>,
    pub env: Ptr<CompilationEnv>,
    pub debug_sidetable_builder: Ptr<DebugSideTableBuilder>,
    pub stack_value_types_for_debugging: UniqueArray<ValueType>,
    pub for_debugging: ForDebugging,
    pub bailout_reason: LiftoffBailoutReason,
    pub func_index: i32,
    /// For both OOL code lists, the OutOfLineCode objects themselves are placed
    /// in the zone directly, to prevent them from moving, so that pointers to
    /// their contained Labels are stable.
    pub out_of_line_code: ZoneVector<Ptr<LiftoffCompilerOutOfLineCode>>,
    pub out_of_line_code_without_safepoints: ZoneVector<Ptr<LiftoffCompilerOutOfLineCode>>,
    pub source_position_table_builder: SourcePositionTableBuilder,
    pub trapping_instructions: ZoneVector<TrappingInstructionData>,
    /// Zone used to store information during compilation. The result will be
    /// stored independently, such that this zone can die together with the
    /// LiftoffCompiler after compilation.
    pub zone: Ptr<Zone>,
    pub safepoint_table_builder: SafepointTableBuilder,
    /// The pc offset of the instructions to reserve the stack frame. Needed to
    /// patch the actually needed stack size in the end.
    pub pc_offset_stack_frame_construction: u32,
    /// For emitting breakpoint, we store a pointer to the position of the next
    /// breakpoint, and a pointer after the list of breakpoints as end marker.
    /// A single breakpoint at offset 0 indicates that we should prepare the
    /// function for stepping by flooding it with breakpoints.
    pub next_breakpoint_ptr: Ptr<i32>,
    pub next_breakpoint_end: Ptr<i32>,
    /// Manages code coverage instrumentation.
    pub coverage_instrumentation: UniquePtrNoValidationTagLiftoffCompiler,
    /// Introduce dead breakpoints to ensure that the calculation of the return
    /// address in OSR is correct when active frames are paused at removed
    /// breakpoints.
    pub next_dead_breakpoint_ptr: Ptr<i32>,
    pub next_dead_breakpoint_end: Ptr<i32>,
    /// Remember whether the did function-entry break checks (for "hook on function
    /// call" and "break on entry" a.k.a. instrumentation breakpoint). This happens
    /// at the first breakable opcode in the function (if compiling for debugging).
    pub did_function_entry_break_checks: bool,
    pub handlers: ZoneVector<LiftoffCompilerHandlerInfo>,
    pub handler_table_offset: i32,
    /// Current number of exception refs on the stack.
    pub num_exceptions: i32,
    /// Updated during compilation on every "call", "call_indirect", and "call_ref"
    /// instruction.
    /// Holds the call target, or for "call_indirect" and "call_ref" the sentinels
    /// {FunctionTypeFeedback::CALL_INDIRECT} / {FunctionTypeFeedback::CALL_REF}.
    /// After compilation, this is transferred into {WasmModule::type_feedback}.
    pub encountered_call_instructions: vector<u32, allocator<u32>>,
    /// Pointer to information passed from the fuzzer. The pointer will be
    /// embedded in generated code, which will update the value at runtime.
    pub max_steps: Ptr<i32>,
    /// Information for deopt'ed code.
    pub deopt_info_bytecode_offset: u32,
    pub deopt_location_kind: LocationKindForDeopt,
    pub frame_description: unique_ptr<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>,
    pub null_check_strategy: NullCheckStrategy,
}

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.frame_description.destroy::<(), (), (), ()>();
        self.encountered_call_instructions.destroy();
        self.coverage_instrumentation.destroy_2();
        self.safepoint_table_builder.destroy();
        self.stack_value_types_for_debugging.destroy();
        self.asm.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElseState {
    pub label: MovableLabel,
    pub state: CacheState,
}

impl ElseState {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().label = MovableLabel::new(zone);
        self.state.construct(zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastPathEndState {
    pub label: MovableLabel,
    pub state: CacheState,
    pub pc: Ptr<u8>,
}

impl FastPathEndState {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().label = MovableLabel::new(zone);
        self.state.construct(zone);
        self.m().pc = Ptr::null();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryInfo {
    pub catch_state: CacheState,
    pub catch_label: Label,
    pub catch_reached: bool,
    pub in_handler: bool,
}

impl TryInfo {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.catch_state.construct(zone);
        self.m().catch_label = Label::new();
        self.m().catch_reached = false;
        self.m().in_handler = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffCompilerControl {
    pub base: ControlBase<ValueBaseNoValidationTag>,
    pub else_state: Ptr<ElseState>,
    pub label_state: CacheState,
    pub label: MovableLabel,
    pub try_info: Ptr<TryInfo>,
    /// Number of exceptions on the stack below this control.
    pub num_exceptions: i32,
}

rt::derives!(LiftoffCompilerControl, base: ControlBase<ValueBaseNoValidationTag>);

impl LiftoffCompilerControl {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<ControlBase<ValueBaseNoValidationTag>>().m() = other.base;
        self.m().else_state = other.else_state;
        self.label_state.construct_move(other.label_state.p());
        self.m().label = other.label;
        self.m().try_info = other.try_info;
        self.m().num_exceptions = other.num_exceptions;
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        args: ControlKind,
        args_2: u32,
        args_3: u32,
        args_4: Ptr<u8>,
        args_5: Reachability,
    ) {
        *self.p().cast::<ControlBase<ValueBaseNoValidationTag>>().m() =
            ControlBase::new(zone, args, args_2, args_3, args_4, args_5);
        self.m().else_state = Ptr::null();
        self.label_state.construct(zone);
        self.m().label = MovableLabel::new(zone);
        self.m().try_info = Ptr::null();
        self.m().num_exceptions = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MostlySmallValueKindSig {
    pub base: Signature<ValueKind>,
    pub inline_storage: [ValueKind; MostlySmallValueKindSig::INLINE_STORAGE],
}

rt::derives!(MostlySmallValueKindSig, base: Signature<ValueKind>);

impl MostlySmallValueKindSig {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, sig: Ptr<FunctionSig>) {
        *self.p().cast::<Signature<ValueKind>>().m() = Signature::new(
            sig.return_count(),
            sig.parameter_count(),
            Self::make_kinds(self.inline_storage.p().cast(), zone, sig),
        );
    }

    pub const INLINE_STORAGE: usize = 8;

    #[inline]
    pub unsafe fn make_kinds(mut storage: Ptr<ValueKind>, zone: Ptr<Zone>, sig: Ptr<FunctionSig>) -> Ptr<ValueKind> {
        let size = sig.parameter_count().wrapping_add(sig.return_count());
        if size > Self::INLINE_STORAGE {
            storage = zone.allocate_array::<ValueKind>(size);
        }
        transform_value_kind(sig.all().begin(), sig.all().end(), storage, |type_: ValueType| type_.kind());
        storage
    }
}

/// For debugging, we need to spill registers before a trap or a stack check to
/// be able to inspect them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpilledRegistersForInspection {
    pub entries: ZoneVector<SpilledRegistersForInspectionEntry>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpilledRegistersForInspectionEntry {
    pub offset: i32,
    pub reg: LiftoffRegister,
    pub kind: ValueKind,
}

impl SpilledRegistersForInspection {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { entries: ZoneVector::new(zone) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineSafepointInfo {
    pub slots: IntVector,
    pub spills: LiftoffRegList,
}

impl OutOfLineSafepointInfo {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { slots: IntVector::new(zone), spills: LiftoffRegList::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffCompilerOutOfLineCode {
    pub label: Label,
    pub continuation: Label,
    pub builtin: Builtin,
    pub position: i32,
    pub regs_to_save: LiftoffRegList,
    pub cached_instance_data: Register,
    pub cached_mem_start: Register,
    pub cached_mem_index: i32,
    pub safepoint_info: Ptr<OutOfLineSafepointInfo>,
    /// These two pointers will only be used for debug code:
    pub spilled_registers: Ptr<SpilledRegistersForInspection>,
    pub debug_sidetable_entry_builder: Ptr<DebugSideTableBuilderEntryBuilder>,
}

impl LiftoffCompilerOutOfLineCode {
    /// Named constructors, adding the allocated object to {list}:
    #[inline]
    pub unsafe fn trap(
        zone: Ptr<Zone>,
        list: Ptr<ZoneVector<Ptr<Self>>>,
        builtin: Builtin,
        pos: i32,
        safepoint_info: Ptr<OutOfLineSafepointInfo>,
        debug_sidetable_entry_builder: Ptr<DebugSideTableBuilderEntryBuilder>,
    ) -> Ptr<Self> {
        rt::dcheck!(0 < pos);
        let ool = zone.make(Self::new());
        ool.m().builtin = builtin;
        ool.m().position = pos;
        ool.m().safepoint_info = safepoint_info;
        ool.m().debug_sidetable_entry_builder = debug_sidetable_entry_builder;
        list.push_back_copy(ool.p());
        ool
    }

    #[inline]
    pub unsafe fn stack_check(
        zone: Ptr<Zone>,
        list: Ptr<ZoneVector<Ptr<Self>>>,
        pos: i32,
        regs_to_save: LiftoffRegList,
        cached_instance_data: Register,
        cached_mem_start: Register,
        cached_mem_index: i32,
        spilled_regs: Ptr<SpilledRegistersForInspection>,
        safepoint_info: Ptr<OutOfLineSafepointInfo>,
        debug_sidetable_entry_builder: Ptr<DebugSideTableBuilderEntryBuilder>,
    ) -> Ptr<Self> {
        let mut stack_guard = builtin::WasmStackGuard;
        if V8_FLAGS.wasm_growable_stacks.to_value() {
            stack_guard = builtin::WasmGrowableStackGuard;
        }
        let ool = zone.make(Self::new());
        ool.m().builtin = stack_guard;
        ool.m().position = pos;
        ool.m().regs_to_save = regs_to_save;
        ool.m().cached_instance_data = cached_instance_data;
        ool.m().cached_mem_start = cached_mem_start;
        ool.m().cached_mem_index = cached_mem_index;
        ool.m().safepoint_info = safepoint_info;
        ool.m().spilled_registers = spilled_regs;
        ool.m().debug_sidetable_entry_builder = debug_sidetable_entry_builder;
        list.push_back_copy(ool.p());
        ool
    }

    #[inline]
    pub unsafe fn tierup_check(
        zone: Ptr<Zone>,
        list: Ptr<ZoneVector<Ptr<Self>>>,
        pos: i32,
        regs_to_save: LiftoffRegList,
        cached_instance_data: Register,
        cached_mem_start: Register,
        cached_mem_index: i32,
        spilled_regs: Ptr<SpilledRegistersForInspection>,
        safepoint_info: Ptr<OutOfLineSafepointInfo>,
        debug_sidetable_entry_builder: Ptr<DebugSideTableBuilderEntryBuilder>,
    ) -> Ptr<Self> {
        let ool = zone.make(Self::new());
        ool.m().builtin = builtin::WasmTriggerTierUp;
        ool.m().position = pos;
        ool.m().regs_to_save = regs_to_save;
        ool.m().cached_instance_data = cached_instance_data;
        ool.m().cached_mem_start = cached_mem_start;
        ool.m().cached_mem_index = cached_mem_index;
        ool.m().safepoint_info = safepoint_info;
        ool.m().spilled_registers = spilled_regs;
        ool.m().debug_sidetable_entry_builder = debug_sidetable_entry_builder;
        list.push_back_copy(ool.p());
        ool
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterProcessor {
    pub compiler: Ptr<LiftoffCompiler>,
    pub num_params: u32,
    pub param_idx: u32,
    pub input_idx: u32,
    pub kind: ValueKind,
    pub needs_gp_pair: bool,
    pub reg_kind: ValueKind,
    pub rc: RegClass,
    pub location: LinkageLocation,
    pub param_regs: LiftoffRegList,
}

impl ParameterProcessor {
    #[inline]
    pub unsafe fn new(compiler: Ptr<LiftoffCompiler>, num_params: u32) -> Self {
        Self {
            compiler,
            num_params,
            param_idx: 0,
            input_idx: Self::FIRST_INPUT_IDX,
            kind: ValueKind::Void,
            needs_gp_pair: false,
            reg_kind: ValueKind::Void,
            rc: RegClass::GpReg,
            location: LinkageLocation::for_any_register(MachineType::None_()),
            param_regs: LiftoffRegList::new(),
        }
    }

    #[inline]
    pub unsafe fn process(&self) {
        // First pass: collect parameter registers.
        while self.next_param() {
            self.maybe_collect_register();
            if self.needs_gp_pair {
                self.next_location();
                self.maybe_collect_register();
            }
        }
        // Second pass: allocate parameters.
        self.m().param_idx = 0;
        self.m().input_idx = Self::FIRST_INPUT_IDX;
        while self.next_param() {
            let mut reg = self.load_to_reg(self.param_regs);
            // The sandbox's function signature checks don't care to distinguish
            // i32 and i64 primitives. That's usually fine, but in a few cases
            // i32 parameters with non-zero upper halves can violate security-
            // relevant invariants, so we explicitly clear them here.
            // 'clear_i32_upper_half' is empty on LoongArch64, MIPS64 and riscv64,
            // because they will explicitly zero-extend their lower halves before
            // using them for memory accesses anyway.
            // In addition, the generic js-to-wasm wrapper does a sign-extension
            // of i32 parameters, so clearing the upper half is required for
            // correctness in this case.

            if matches!(self.kind, ValueKind::I32) && self.location.is_register() {
                self.compiler.asm.clear_i32_upper_half(reg.gp());
            }
            // For sandbox hardening, treat tagged parameters as compressed values
            // and re-apply the pointer compression cage base on function entry.
            if is_reference(self.kind) {
                self.compiler.asm.p().cast::<MacroAssembler>().decompress_tagged_register(reg.gp(), reg.gp());
            }
            if self.needs_gp_pair {
                self.next_location();
                let reg2 = self.load_to_reg(self.param_regs.bitor(LiftoffRegList::with_regs(reg)));
                reg = LiftoffRegister::for_pair(reg.gp(), reg2.gp());
            }
            self.compiler.asm.push_register(self.kind, reg);
        }
    }

    #[inline]
    pub unsafe fn next_param(&self) -> bool {
        if self.param_idx >= self.num_params {
            rt::dcheck!(self.input_idx as usize == self.compiler.descriptor.input_count());
            return false;
        }
        self.m().kind = self.compiler.asm.local_kind({
            let v = self.param_idx;
            self.m().param_idx = v.wrapping_add(1);
            v
        });
        self.m().needs_gp_pair = needs_gp_reg_pair(self.kind);
        self.m().reg_kind = if self.needs_gp_pair { ValueKind::I32 } else { self.kind };
        self.m().rc = reg_class_for(self.reg_kind);
        self.next_location();
        true
    }

    #[inline]
    pub unsafe fn next_location(&self) {
        self.m().location = self.compiler.descriptor.get_input_location({
            let v = self.input_idx;
            self.m().input_idx = v.wrapping_add(1);
            v
        } as usize);
    }

    #[inline]
    // DCHECK(!location.is_any_register());
    pub unsafe fn current_register(&self) -> LiftoffRegister {
        LiftoffRegister::from_external_code(self.rc, self.reg_kind, self.location.as_register())
    }

    #[inline]
    pub unsafe fn maybe_collect_register(&self) {
        if !self.location.is_register() {
            return;
        }
        rt::dcheck!(!self.param_regs.has(self.current_register()));
        self.param_regs.set_liftoff_register(self.current_register());
    }

    #[inline]
    pub unsafe fn load_to_reg(&self, pinned: LiftoffRegList) -> LiftoffRegister {
        if self.location.is_register() {
            let reg = self.current_register();
            rt::dcheck!(self.compiler.asm.cache_state_mut().is_free(reg));
            // Unpin the register, to avoid depending on the set of allocatable
            // registers being larger than the set of parameter registers.
            self.param_regs.clear(reg);
            return reg;
        }
        rt::dcheck!(self.location.is_caller_frame_slot());
        let reg = self.compiler.asm.get_unused_register_reg_class(self.rc, pinned);
        self.compiler.asm.load_caller_frame_slot(
            reg,
            self.location.as_caller_frame_slot().wrapping_neg() as u32,
            self.reg_kind,
        );
        reg
    }

    /// Input 0 is the code target, 1 is the instance data.
    pub const FIRST_INPUT_IDX: u32 = 2;
}

/// Wrap a {LiftoffRegister} with implicit conversions to {Register} and
/// {DoubleRegister}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerRegisterConverter {
    pub reg: LiftoffRegister,
}

impl AssemblerRegisterConverter {
    #[inline]
    pub unsafe fn to_liftoff_register(&self) -> LiftoffRegister { self.reg }

    #[inline]
    pub unsafe fn to_register(&self) -> Register { self.reg.gp() }

    #[inline]
    pub unsafe fn to_xmm_register(&self) -> XMMRegister { self.reg.fp() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmitFnWithFirstArg {
    pub fn_: rt::MemberFn,
    pub first_arg: Condition,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeConversionTrapping {
    CanTrap = 1,
    NoTrap = 0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceFunctionExit {
    pub compiler: Ptr<LiftoffCompiler>,
    pub asm: Ptr<LiftoffAssembler>,
    /// Saving and unfreezing the current cache state to allow spills is safe
    /// because we're about to emit a function exit; callers who will see the
    /// restored cache state will only deal with control flow that didn't exit
    /// from the function.
    pub saved_state: SaveAndUnfreezeCacheState,
}

impl TraceFunctionExit {
    #[inline(never)]
    pub unsafe fn construct(&self, compiler: Ptr<LiftoffCompiler>, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        self.m().compiler = compiler;
        self.m().asm = compiler.asm.p();
        self.saved_state.construct(self.asm.cache_state_mut(), compiler.zone);
        // Before making the runtime call, spill all cache registers.
        self.asm.spill_all_registers();
        // Store the return value if there is exactly one. Multiple return values
        // are not handled yet.
        let num_returns = decoder.sig.return_count();
        // Put the parameter in its place.
        // DCHECK_EQ(0, descriptor.get_stack_parameter_count());
        // DCHECK_EQ(1, descriptor.get_register_parameter_count());
        let param_reg = StaticCallInterfaceDescriptor::<WasmTraceExitDescriptor>::get_register_parameter(0);
        if num_returns == 1 {
            let return_slot = self.asm.cache_state_mut().stack_state.back_mut();
            if return_slot.is_const() {
                self.asm.spill(return_slot);
            }
            rt::dcheck!(return_slot.is_stack());
            self.asm.load_spill_address(param_reg, (*return_slot).offset(), return_slot.kind());
        } else {
            // Make sure to pass a "valid" parameter (Smi::zero()).
            self.compiler.load_smi(LiftoffRegister::new(param_reg), 0);
        }
        self.compiler.source_position_table_builder.add_position(
            self.asm.pc_offset() as usize,
            SourcePosition::new(decoder.position(), SourcePosition::NOT_INLINED),
            false,
            true,
        );
        self.asm.call_builtin(builtin::WasmTraceExit);
        self.compiler.define_safepoint(0);
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.saved_state.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OolTrapLabel {
    pub label: Ptr<Label>,
    pub freeze: FreezeCacheState,
}

impl OolTrapLabel {
    #[inline]
    pub unsafe fn new(assembler: Ptr<LiftoffAssembler>, label: Ptr<Label>) -> Self {
        Self { label, freeze: FreezeCacheState::new(assembler) }
    }

    #[inline]
    pub unsafe fn label(self) -> Ptr<Label> { self.label }

    #[inline]
    pub unsafe fn frozen(&self) -> Ptr<FreezeCacheState> { self.freeze.p() }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ForceCheck {
    DoForceCheck = 1,
    DontForceCheck = 0,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LiftoffCompilerAlignmentCheck {
    CheckAlignment = 1,
    DontCheckAlignment = 0,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NullSucceeds {
    NullSucceeds = 1,
    NullFails = 0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeCheck {
    pub obj_reg: Register,
    pub obj_type: ValueType,
    pub tmp: Register,
    pub no_match: Ptr<Label>,
    pub no_match_trap: Builtin,
    pub trap: optional_3<OolTrapLabel>,
    pub null_succeeds: bool,
}

impl TypeCheck {
    #[inline]
    pub unsafe fn construct(
        &self,
        obj_type: ValueType,
        no_match: Ptr<Label>,
        null_succeeds: bool,
        no_match_trap: Builtin,
    ) {
        self.m().obj_reg = NO_REG;
        self.m().obj_type = obj_type;
        self.m().tmp = NO_REG;
        self.m().no_match = no_match;
        self.m().no_match_trap = no_match_trap;
        self.m().trap = optional_3::<OolTrapLabel>::new();
        self.m().null_succeeds = null_succeeds;
        // Either a non-trapping no_match label needs to be provided or a builtin
        // to trap with in case the type check fails.
        rt::dcheck!(no_match.is_null() != (no_match_trap == builtin::NoBuiltinId));
    }

    /// After {Initialize}.
    #[inline]
    pub unsafe fn null_reg(&self) -> Register { self.tmp }

    /// After {load_instance_type}.
    #[inline]
    pub unsafe fn instance_type(&self) -> Register { self.tmp }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PopOrPeek {
    Pop,
    Peek,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffCompilerHandlerInfo {
    pub handler: MovableLabel,
    pub pc_offset: i32,
}

impl LiftoffCompiler {
    /// Some constants for tier-up checks.
    /// In general we use the number of executed machine code bytes as an estimate
    /// of how much time was spent in this function.
    /// - {TIER_UP_COST_FOR_CHECK} is the cost for checking for the tier-up itself,
    ///   which is added to the PC distance on every tier-up check. This cost is
    ///   for loading the tiering budget, subtracting from one entry in the array,
    ///   and the conditional branch if the value is negative.
    /// - {TIER_UP_COST_FOR_FUNCTION_ENTRY} reflects the cost for calling the frame
    ///   setup stub in the function prologue (the time is spent in another code
    ///   object and hence not reflected in the PC distance).
    pub const TIER_UP_COST_FOR_CHECK: i32 = 20;

    pub const TIER_UP_COST_FOR_FUNCTION_ENTRY: i32 = 40;
}

impl LiftoffCompilerOutOfLineCode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            label: Label::new(),
            continuation: Label::new(),
            builtin: 0,
            position: 0,
            regs_to_save: LiftoffRegList::new(),
            cached_instance_data: NO_REG,
            cached_mem_start: NO_REG,
            cached_mem_index: -1,
            safepoint_info: Ptr::null(),
            spilled_registers: Ptr::null(),
            debug_sidetable_entry_builder: Ptr::null(),
        }
    }
}

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn construct(
        &self,
        call_descriptor: Ptr<CallDescriptor>,
        env: Ptr<CompilationEnv>,
        zone: Ptr<Zone>,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
        debug_sidetable_builder: Ptr<DebugSideTableBuilder>,
        options: Ptr<LiftoffOptions>,
        coverage_data: Ptr<WasmFunctionCoverageData>,
    ) {
        let _buffer = rt::guard(buffer.p());
        self.asm.construct(zone, unique_ptr::new_move(buffer.p()));
        self.m().return_label = Label::new();
        self.return_label_state.construct(zone);
        self.m().falls_through_to_implicit_return = false;
        self.m().outstanding_op = Self::NO_OUTSTANDING_OP;
        self.m().prototype_setup_end = Ptr::null();
        self.m().supported_types = Self::UNCONDITIONALLY_SUPPORTED;
        self.m().descriptor = get_lowered_call_descriptor(zone, call_descriptor);
        self.m().env = env;
        self.m().debug_sidetable_builder = debug_sidetable_builder;
        self.m().stack_value_types_for_debugging = UniqueArray::<ValueType>::new();
        self.m().for_debugging = options.for_debugging;
        self.m().bailout_reason = LiftoffBailoutReason::NoReason;
        self.m().func_index = options.func_index;
        self.m().out_of_line_code = ZoneVector::<Ptr<LiftoffCompilerOutOfLineCode>>::new(zone);
        self.m().out_of_line_code_without_safepoints = ZoneVector::<Ptr<LiftoffCompilerOutOfLineCode>>::new(zone);
        self.source_position_table_builder.construct(zone, RecordingMode::RECORD_SOURCE_POSITIONS);
        self.m().trapping_instructions = ZoneVector::<TrappingInstructionData>::new(zone);
        self.m().zone = zone;
        self.safepoint_table_builder.construct(self.zone);
        self.m().pc_offset_stack_frame_construction = 0;
        self.m().next_breakpoint_ptr = options.breakpoints.begin();
        self.m().next_breakpoint_end = options.breakpoints.end();
        self.m().coverage_instrumentation = UniquePtrNoValidationTagLiftoffCompiler::new();
        self.m().next_dead_breakpoint_ptr = options.dead_breakpoints.begin();
        self.m().next_dead_breakpoint_end = options.dead_breakpoints.end();
        self.m().did_function_entry_break_checks = false;
        self.m().handlers = ZoneVector::<LiftoffCompilerHandlerInfo>::new(zone);
        self.m().handler_table_offset = Assembler::NO_HANDLER_TABLE;
        self.m().num_exceptions = 0;
        self.m().encountered_call_instructions = vector::<u32, allocator<u32>>::new();
        self.m().max_steps = options.max_steps;
        self.m().deopt_info_bytecode_offset = options.deopt_info_bytecode_offset;
        self.m().deopt_location_kind = options.deopt_location_kind;
        self.m().frame_description =
            unique_ptr::<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>::new();
        self.m().null_check_strategy =
            if is_trap_handler_enabled() { NullCheckStrategy::TrapHandler } else { NullCheckStrategy::Explicit };
        // We often see huge numbers of traps per function, so pre-reserve some
        // space in that vector. 128 entries is enough for ~94% of functions on
        // modern modules, as of 2022-06-03.
        self.out_of_line_code_without_safepoints.reserve(128);
        // OOL code *with* safepoints is only used for stack checks (at function
        // entry and in loops) and tierup checks (at function exit).
        self.out_of_line_code.reserve(4);
        // If there are no breakpoints, both pointers should be nullptr.
        rt::dcheck!(
            !(self.next_breakpoint_ptr == self.next_breakpoint_end)
                || (self.next_breakpoint_ptr.is_null() && self.next_breakpoint_end.is_null())
        );
        rt::dcheck!(
            !(self.next_dead_breakpoint_ptr == self.next_dead_breakpoint_end)
                || (self.next_dead_breakpoint_ptr.is_null() && self.next_dead_breakpoint_end.is_null())
        );
        rt::dcheck!(
            !matches!(self.for_debugging, ForDebugging::NotForDebugging) || self.debug_sidetable_builder.is_null()
        );
        if V8_FLAGS.wasm_code_coverage.to_value() {
            rt::dcheck!(!matches!(self.for_debugging, ForDebugging::NotForDebugging));
            self.coverage_instrumentation.assign_move_unique_ptr_move(Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNoValidationTagLiftoffCompiler>(
                    WasmCoverageInstrumentation::<WasmFullDecoderLiftoffCompiler>::new(coverage_data),
                ))
                .0,
            ));
        }
    }

    #[inline]
    pub unsafe fn did_bailout(&self) -> bool { !matches!(self.bailout_reason, LiftoffBailoutReason::NoReason) }

    #[inline]
    pub unsafe fn bailout_reason(&self) -> LiftoffBailoutReason { self.bailout_reason }

    #[inline]
    pub unsafe fn get_code(&self, desc: Ptr<CodeDesc>) {
        self.asm.get_code_with_safepoint_table_builder(
            Ptr::null(),
            desc,
            self.safepoint_table_builder.p().cast(),
            self.handler_table_offset,
        );
    }

    #[inline]
    pub unsafe fn release_buffer(&self) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
        self.asm.release_buffer()
    }

    #[inline]
    pub unsafe fn release_frame_descriptions(
        &self,
    ) -> unique_ptr<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>> {
        unique_ptr::new_move(self.frame_description.p())
    }

    #[inline]
    pub unsafe fn get_source_position_table(&self, ret: Ptr<UniqueArray<u8>>) {
        self.source_position_table_builder.to_source_position_table_vector(ret);
    }

    #[inline]
    pub unsafe fn get_trapping_instructions_data(&self, ret: Ptr<UniqueArray<u8>>) {
        unique_copy_of(ret, Vector::<u8>::cast(vector_of_zone_vector(self.trapping_instructions.p())));
    }

    #[inline]
    pub unsafe fn get_total_frame_slot_count_for_gc(&self) -> u32 {
        self.asm.get_total_frame_slot_count_for_gc() as u32
    }

    #[inline]
    pub unsafe fn ool_spill_count(&self) -> u32 { self.asm.ool_spill_count() as u32 }

    #[inline]
    pub unsafe fn unsupported(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        reason: LiftoffBailoutReason,
        detail: Ptr<i8>,
    ) {
        rt::dcheck!(!matches!(reason, LiftoffBailoutReason::NoReason));
        if self.did_bailout() {
            return;
        }
        self.m().bailout_reason = reason;
        if FlagValues::TRACE_LIFTOFF.to_value() {
            printf(c"[liftoff] unsupported: %s\n".p(), rt::va!(detail));
        }
        Decoder::errorf_u32_with_arg(
            &*decoder,
            Decoder::pc_offset(&*decoder),
            c"unsupported liftoff operation: %s".p(),
            detail,
        );
        check_bailout_allowed(reason, detail, self.env);
    }

    #[inline]
    pub unsafe fn did_assembler_bailout(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) -> bool {
        if Decoder::failed(&*decoder) || !self.asm.did_bailout() {
            return false;
        }
        self.unsupported(decoder, self.asm.bailout_reason(), self.asm.bailout_detail());
        true
    }

    #[inline(always)]
    pub unsafe fn check_supported_type(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        kind: ValueKind,
        context: Ptr<i8>,
    ) -> bool {
        if self.supported_types.contains(kind) {
            return true;
        }
        self.maybe_bailout_for_unsupported_type(decoder, kind, context)
    }

    #[inline(never)]
    pub unsafe fn maybe_bailout_for_unsupported_type(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        kind: ValueKind,
        context: Ptr<i8>,
    ) -> bool {
        // DCHECK(!supported_types.contains(kind));
        // Lazily update {supported_types}; then check again.
        if CpuFeatures::supports_simd128() {
            self.supported_types.add(ValueKind::S128);
        }
        if self.supported_types.contains(kind) {
            return true;
        }
        let mut bailout_reason = LiftoffBailoutReason::NoReason;
        match kind {
            ValueKind::S128 => {
                bailout_reason = LiftoffBailoutReason::Simd;
            }
            _ => {
                unreachable!();
            }
        }
        rt::local!(buffer, array<i8, 128>);
        snprintf(span::from_array_mut(buffer), c"%s %s".p(), rt::va!(name(kind), context));
        self.unsupported(decoder, bailout_reason, buffer.data_mut());
        false
    }

    #[inline]
    pub unsafe fn start_function(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        if FlagValues::TRACE_LIFTOFF.to_value() && !FlagValues::TRACE_WASM_DECODER.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 80>(
                t,
                Ptr::new(rt::literal(
                    b"hint: add --trace-wasm-decoder to also see the wasm instructions being decoded\n\0",
                )),
            );
        }
        let num_locals =
            WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::num_locals(&*decoder) as i32;
        self.asm.set_num_locals(num_locals as u32);
        for i in 0..num_locals {
            let kind =
                WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::local_type(&*decoder, i as u32)
                    .kind();
            self.asm.set_local_kind(i as u32, kind);
        }
    }

    #[inline]
    pub unsafe fn stack_check(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, position: i32) {
        if !V8_FLAGS.wasm_stack_checks.to_value() {
            return;
        }
        let mut regs_to_save = self.asm.cache_state_mut().used_registers;
        // The cached instance data and memory start will be reloaded separately.
        if self.asm.cache_state_mut().cached_instance_data.ne(NO_REG.base) {
            rt::dcheck!(regs_to_save.has_register(self.asm.cache_state_mut().cached_instance_data));
            regs_to_save.clear_register(self.asm.cache_state_mut().cached_instance_data);
        }
        if self.asm.cache_state_mut().cached_mem_start.ne(NO_REG.base) {
            rt::dcheck!(regs_to_save.has_register(self.asm.cache_state_mut().cached_mem_start));
            regs_to_save.clear_register(self.asm.cache_state_mut().cached_mem_start);
        }
        let mut spilled_regs: Ptr<SpilledRegistersForInspection> = Ptr::null();
        let safepoint_info = self.zone.make(OutOfLineSafepointInfo::new(self.zone));
        self.asm.cache_state_mut().get_tagged_slots_for_ool_code(
            safepoint_info.slots.p(),
            safepoint_info.spills.p(),
            if !matches!(self.for_debugging, ForDebugging::NotForDebugging) {
                SpillLocation::StackSlots
            } else {
                SpillLocation::TopOfStack
            },
        );
        if !matches!(self.for_debugging, ForDebugging::NotForDebugging) {
            // When debugging, we do not just push all registers to the stack, but we
            // spill them to their proper stack locations such that we can inspect
            // them.
            regs_to_save = LiftoffRegList::new();
            spilled_regs = self.get_spilled_registers_for_inspection();
        }
        let ool = LiftoffCompilerOutOfLineCode::stack_check(
            self.zone,
            self.out_of_line_code.p(),
            position,
            regs_to_save,
            self.asm.cache_state_mut().cached_instance_data,
            self.asm.cache_state_mut().cached_mem_start,
            self.asm.cache_state_mut().cached_mem_index,
            spilled_regs,
            safepoint_info,
            self.register_ool_debug_side_table_entry(decoder, AssumeSpilling::AssumeSpilling),
        );
        self.asm.stack_check(ool.label.p());
        self.asm.bind(ool.continuation.p());
    }

    #[inline]
    pub unsafe fn tierup_check(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        position: i32,
        mut budget_used: i32,
    ) {
        if !matches!(self.for_debugging, ForDebugging::NotForDebugging) {
            return;
        }
        budget_used = budget_used.wrapping_add(Self::TIER_UP_COST_FOR_CHECK);
        // We never want to blow the entire budget at once.
        let max_budget_use = (V8_FLAGS.wasm_tiering_budget.to_value() / 4).max(1);
        if budget_used > max_budget_use {
            budget_used = max_budget_use;
        }
        // We should always decrement the budget, and we don't expect integer
        // overflows in the budget calculation.
        rt::dcheck!(1 <= budget_used);
        let spilled_regs: Ptr<SpilledRegistersForInspection> = Ptr::null();
        let safepoint_info = self.zone.make(OutOfLineSafepointInfo::new(self.zone));
        self.asm.cache_state_mut().get_tagged_slots_for_ool_code(
            safepoint_info.slots.p(),
            safepoint_info.spills.p(),
            SpillLocation::TopOfStack,
        );
        let regs_to_save = self.asm.cache_state_mut().used_registers;
        // The cached instance data and memory start will be reloaded separately.
        if self.asm.cache_state_mut().cached_instance_data.ne(NO_REG.base) {
            rt::dcheck!(regs_to_save.has_register(self.asm.cache_state_mut().cached_instance_data));
            regs_to_save.clear_register(self.asm.cache_state_mut().cached_instance_data);
        }
        if self.asm.cache_state_mut().cached_mem_start.ne(NO_REG.base) {
            rt::dcheck!(regs_to_save.has_register(self.asm.cache_state_mut().cached_mem_start));
            regs_to_save.clear_register(self.asm.cache_state_mut().cached_mem_start);
        }
        let ool = LiftoffCompilerOutOfLineCode::tierup_check(
            self.zone,
            self.out_of_line_code.p(),
            position,
            regs_to_save,
            self.asm.cache_state_mut().cached_instance_data,
            self.asm.cache_state_mut().cached_mem_start,
            self.asm.cache_state_mut().cached_mem_index,
            spilled_regs,
            safepoint_info,
            self.register_ool_debug_side_table_entry(decoder, AssumeSpilling::AssumeSpilling),
        );
        let tierup_check = FreezeCacheState::new(self.asm.p());
        self.asm.check_tier_up(
            declared_function_index(self.env.module, self.func_index),
            budget_used,
            ool.label.p(),
            tierup_check,
        );
        self.asm.bind(ool.continuation.p());
    }

    #[inline]
    pub unsafe fn spill_locals_initially(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, num_params: u32) -> bool {
        let actual_locals = self.asm.num_locals().wrapping_sub(num_params) as i32;
        rt::dcheck!(0 <= actual_locals);
        let num_cache_registers: i32 = 10;
        // If we have many locals, we put them on the stack initially. This avoids
        // having to spill them on merge points. Use of these initial values should
        // be rare anyway.
        if actual_locals > num_cache_registers / 2 {
            return true;
        }
        // If there are locals which are not i32, i64, f32, or f64, we also spill
        // all locals, because other types cannot be initialized to constants.
        for param_idx in num_params..self.asm.num_locals() {
            let kind = self.asm.local_kind(param_idx);
            if !matches!(kind, ValueKind::I32 | ValueKind::I64 | ValueKind::F32 | ValueKind::F64) {
                return true;
            }
        }
        false
    }

    #[inline(never)]
    pub unsafe fn trace_function_entry(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        self.asm.spill_all_registers();
        self.source_position_table_builder.add_position(
            self.asm.pc_offset() as usize,
            SourcePosition::new(decoder.position(), SourcePosition::NOT_INLINED),
            false,
            true,
        );
        self.asm.call_builtin(builtin::WasmTraceEnter);
        self.define_safepoint(0);
    }

    #[inline]
    pub unsafe fn dynamic_tiering(&self) -> bool {
        V8_FLAGS.wasm_dynamic_tiering.to_value()
            && matches!(self.for_debugging, ForDebugging::NotForDebugging)
            && (V8_FLAGS.wasm_tier_up_filter.to_value() == -1
                || V8_FLAGS.wasm_tier_up_filter.to_value() == self.func_index)
    }

    #[inline]
    pub unsafe fn start_function_body(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        block: Ptr<LiftoffCompilerControl>,
    ) {
        let mut i: u32 = 0;
        while i < self.asm.num_locals() {
            if !self.check_supported_type(decoder, self.asm.local_kind(i), c"param".p()) {
                return;
            }
            i += 1;
        }
        // Parameter 0 is the instance data.
        let num_params = decoder.sig.parameter_count() as u32;
        self.asm.p().cast::<MacroAssembler>().code_entry();
        if V8_FLAGS.wasm_inlining.to_value() {
            let declared_func_index = self.func_index.wrapping_sub(self.env.module.num_imported_functions as i32);
            rt::dcheck!(declared_func_index >= 0);
            self.asm.call_frame_setup_stub(declared_func_index);
        } else {
            self.asm.p().cast::<MacroAssembler>().enter_frame(StackFrame::WASM);
        }
        self.asm.p().cast::<MacroAssemblerBase>().set_has_frame(true);
        self.m().pc_offset_stack_frame_construction = self.asm.prepare_stack_frame() as u32;
        // {prepare_stack_frame} is the first platform-specific assembler method.
        // If this failed, we can bail out immediately, avoiding runtime overhead
        // and potential failures because of other unimplemented methods.
        // A platform implementing {prepare_stack_frame} must ensure that we can
        // finish compilation without errors even if we hit unimplemented
        // LiftoffAssembler methods.
        if self.did_assembler_bailout(decoder) {
            return;
        }
        // Input 0 is the call target, the trusted instance data is at 1.
        // Check that {WASM_IMPLICIT_ARG_REGISTER} matches our call descriptor.
        // DCHECK_EQ(WASM_IMPLICIT_ARG_REGISTER,
        //     Register::from_code(descriptor->get_input_location(kInstanceDataParameterIndex) .as_register()));
        self.asm.cache_state_mut().set_instance_cache_register(WASM_IMPLICIT_ARG_REGISTER);
        if num_params != 0 {
            let processor = ParameterProcessor::new(self.p(), num_params);
            processor.process();
        }
        let params_size = self.asm.top_spill_offset();
        // Initialize locals beyond parameters.
        if num_params < self.asm.num_locals() {}
        if self.spill_locals_initially(decoder, num_params) {
            let mut has_refs = false;
            let mut param_idx = num_params;
            while param_idx < self.asm.num_locals() {
                let kind = self.asm.local_kind(param_idx);
                has_refs |= is_reference(kind);
                self.asm.push_stack(kind);
                param_idx += 1;
            }
            let spill_size = self.asm.top_spill_offset().wrapping_sub(params_size);
            self.asm.fill_stack_slots_with_zero(params_size, spill_size);
            // Initialize all reference type locals with ref.null.
            if has_refs {
                let pinned = LiftoffRegList::new();
                let null_ref_reg = pinned.set(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned).gp());
                let wasm_null_ref_reg =
                    pinned.set(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned).gp());
                self.load_null_value(null_ref_reg, WASM_EXTERN_REF.to_value_type());
                self.load_null_value(wasm_null_ref_reg, WASM_ANY_REF.to_value_type());
                let mut local_index = num_params;
                while local_index < self.asm.num_locals() {
                    let type_ = *decoder.local_types.offset(local_index as isize);
                    if type_.is_ref() {
                        self.asm.spill_i32_liftoff_register(
                            (*self.asm.cache_state_mut().stack_state.index_mut(local_index as usize)).offset(),
                            if type_.use_wasm_null() {
                                LiftoffRegister::new(wasm_null_ref_reg)
                            } else {
                                LiftoffRegister::new(null_ref_reg)
                            },
                            type_.kind(),
                        );
                    }
                    local_index += 1;
                }
            }
        } else {
            let mut param_idx = num_params;
            while param_idx < self.asm.num_locals() {
                let kind = self.asm.local_kind(param_idx);
                // Anything which is not i32, i64, f32, or f64 requires spilling.
                rt::dcheck!(matches!(kind, ValueKind::I32 | ValueKind::I64 | ValueKind::F32 | ValueKind::F64));
                self.asm.push_constant(kind, 0);
                param_idx += 1;
            }
        }
        rt::dcheck!(self.asm.num_locals() == self.asm.cache_state_mut().stack_height());
        if !self.debug_sidetable_builder.is_null() {
            self.debug_sidetable_builder.set_num_locals(self.asm.num_locals() as i32);
        }
        if !matches!(self.for_debugging, ForDebugging::NotForDebugging) {
            self.asm.reset_osr_target();
            if !self.max_steps.is_null() {
                // Generate the single OOL code to jump to if {max_steps} have been
                // executed.
                // DCHECK_EQ(0, out_of_line_code_without_safepoints.size());
                // This trap is never intercepted (e.g. by a debugger), so we do not
                // need safepoint information (which would be difficult to compute if
                // the OOL code is shared).
                LiftoffCompilerOutOfLineCode::trap(
                    self.zone,
                    self.out_of_line_code_without_safepoints.p(),
                    builtin::ThrowWasmTrapUnreachable,
                    decoder.position(),
                    Ptr::null(),
                    Ptr::null(),
                );
                // Subtract 16 steps for the function call itself (including the
                // function prologue), plus 1 for each local (including parameters). Do
                // this only *after* setting up the frame completely, even though we
                // already executed the work then.
                self.check_max_steps(
                    decoder,
                    VariantRegister::from_arg_0::<_, i32>(16u32.wrapping_add(self.asm.num_locals()) as i32),
                    LiftoffRegList::new(),
                );
            }
            // DCHECK(!max_steps);
        }
        // If debug code is enabled, assert that the first parameter is a
        // WasmTrustedInstanceData.
        if FlagValues::DEBUG_CODE.to_value() {
            let pinned = LiftoffRegList::new();
            let scratch =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
            let instance = pinned.set(self.load_instance_into_register(pinned, scratch));
            // Load the map.
            self.asm.p().cast::<MacroAssembler>().load_map(scratch, instance);
            // Load the instance type.
            self.asm.load(
                LiftoffRegister::new(scratch),
                scratch,
                NO_REG,
                offset_of!(Map, instance_type) - HEAP_OBJECT_TAG as usize,
                LoadType::new(LoadTypeValue::I32Load16U),
                Ptr::null(),
                false,
                false,
                false,
            );
            // If not WASM_TRUSTED_INSTANCE_DATA_TYPE -> error.
            let mut ok = Label::new();
            let frozen = FreezeCacheState::new(self.asm.p());
            self.asm.emit_i32_cond_jumpi(
                Condition::EQUAL,
                ok.p(),
                scratch,
                instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32,
                frozen,
            );
            self.asm.bind(ok.p());
        }
        // The function-prologue stack check is associated with position 0, which
        // is never a position of any instruction in the function.
        self.stack_check(decoder, 0);
        if V8_FLAGS.trace_wasm.to_value() {
            self.trace_function_entry(decoder);
        }
        if self.enable_compilation_hints_infrastructure() {
            let _mutex = rt::scoped(MutexGuard::new(decoder.module.compilation_hints_mutex.p()));
            decoder
                .module
                .feedback_slots_to_wire_byte_offsets
                .emplace_move(self.func_index.p(), Ptr::to(&mut rt::scoped(vector::<u32, allocator<u32>>::new()).0));
        }
    }

    #[inline]
    pub unsafe fn generate_out_of_line_code(&self, ool: Ptr<LiftoffCompilerOutOfLineCode>) {
        self.asm.bind(ool.label.p());
        let is_stack_check = ool.builtin == builtin::WasmStackGuard || ool.builtin == builtin::WasmGrowableStackGuard;
        let is_tierup = ool.builtin == builtin::WasmTriggerTierUp;
        if !ool.regs_to_save.is_empty() {
            self.asm.push_registers(ool.regs_to_save);
        }
        if !ool.spilled_registers.is_null() {
            for entry in rt::each(ool.spilled_registers.entries.begin_mut(), ool.spilled_registers.entries.end_mut()) {
                // We should not push and spill the same register.
                rt::dcheck!(!ool.regs_to_save.has(entry.reg));
                self.asm.spill_i32_liftoff_register(entry.offset, entry.reg, entry.kind);
            }
        }
        if ool.builtin == builtin::WasmGrowableStackGuard {
            // DCHECK_EQ(0, descriptor.get_stack_parameter_count());
            // DCHECK_EQ(3, descriptor.get_register_parameter_count());
            let param_reg0 =
                StaticCallInterfaceDescriptor::<WasmGrowableStackGuardDescriptor>::get_register_parameter(0);
            let param_reg1 =
                StaticCallInterfaceDescriptor::<WasmGrowableStackGuardDescriptor>::get_register_parameter(1);
            let param_reg2 =
                StaticCallInterfaceDescriptor::<WasmGrowableStackGuardDescriptor>::get_register_parameter(2);
            self.asm.load_constant(
                LiftoffRegister::new(param_reg0),
                WasmValue::for_uint_ptr(
                    self.descriptor
                        .parameter_slot_count()
                        .wrapping_add(self.descriptor.return_slot_count())
                        .wrapping_mul(SYSTEM_POINTER_SIZE as usize),
                ),
            );
            self.asm.load_constant(LiftoffRegister::new(param_reg1), WasmValue::for_uint_ptr(0));
            self.asm.load_constant(
                LiftoffRegister::new(param_reg2),
                WasmValue::for_uint_ptr(
                    self.descriptor.parameter_slot_count().wrapping_mul(SYSTEM_POINTER_SIZE as usize),
                ),
            );
        } else if ool.builtin == builtin::WasmStackGuard {
            // DCHECK_EQ(0, descriptor.get_stack_parameter_count());
            // DCHECK_EQ(1, descriptor.get_register_parameter_count());
            let param_reg = StaticCallInterfaceDescriptor::<WasmStackGuardDescriptor>::get_register_parameter(0);
            self.asm.load_constant(LiftoffRegister::new(param_reg), WasmValue::for_uint_ptr(0));
        }
        let mut builtin = ool.builtin;
        if !matches!(self.for_debugging, ForDebugging::NotForDebugging) {
            // In debug mode, we handle traps by calling the
            // kWasmTrapHandlerThrowTrap builtin instead of the specific
            // trap-throwing builtin. This allows the debugger to inspect all
            // registers at the trap site.
            let message = Self::get_message_template_for_builtin(builtin);
            if message.to_bool() {
                builtin = builtin::WasmTrapHandlerThrowTrap;
                self.asm.prepare_debug_trap(*message.deref_mut());
            }
        }
        self.source_position_table_builder.add_position(
            self.asm.pc_offset() as usize,
            SourcePosition::new(ool.position, SourcePosition::NOT_INLINED),
            true,
            true,
        );
        self.asm.call_builtin(builtin);
        let pc_offset_after_call = self.asm.pc_offset_for_safepoint();
        rt::object!(
            SafepointTableBuilderSafepoint,
            safepoint = self.safepoint_table_builder.define_safepoint(self.asm.p().cast(), 0)
        );
        if !ool.safepoint_info.is_null() {
            for index in rt::values(ool.safepoint_info.slots.begin_mut(), ool.safepoint_info.slots.end_mut()) {
                safepoint.define_tagged_stack_slot(index);
            }
            // Debug traps use a builtin that saves all registers in a
            // WasmDebugBreakFrame. We must record which of these registers are tagged
            // so that the GC can scan them (similar to
            // `define_safepoint_with_callee_saved_registers` in `emit_breakpoint`, used for
            // the WasmDebugBreak builtin).
            if builtin == builtin::WasmTrapHandlerThrowTrap {
                let range = ool.safepoint_info.spills.get_gp_list();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let reg = begin.deref();
                    safepoint.define_tagged_register(reg.code() as i32);
                    begin.inc();
                }
            }
            let total_frame_size = self.asm.get_total_frame_size();
            // {total_frame_size} is the highest offset from the FP that is used to
            // store a value. The offset of the first spill slot should therefore be
            // {(total_frame_size / SYSTEM_POINTER_SIZE) + 1}. However, spill slots
            // don't start at offset '0' but at offset '-1' (or
            // {-kSystemPointerSize}). Therefore we have to add another '+ 1' to the
            // index of the first spill slot.
            let index = total_frame_size / SYSTEM_POINTER_SIZE + 2;
            self.asm.record_spills_in_safepoint(safepoint, ool.regs_to_save, ool.safepoint_info.spills, index);
        }
        rt::dcheck!(self.debug_sidetable_builder.is_null() == ool.debug_sidetable_entry_builder.is_null());
        if !ool.debug_sidetable_entry_builder.is_null() {
            ool.debug_sidetable_entry_builder.set_pc_offset(pc_offset_after_call);
        }
        rt::dcheck!(ool.continuation.is_bound() == (is_stack_check || is_tierup));
        if is_stack_check {
            self.maybe_osr();
        }
        if !ool.regs_to_save.is_empty() {
            self.asm.pop_registers(ool.regs_to_save);
        }
        if is_stack_check || is_tierup {
            if !ool.spilled_registers.is_null() {
                rt::dcheck!(!matches!(self.for_debugging, ForDebugging::NotForDebugging));
                for entry in
                    rt::each(ool.spilled_registers.entries.begin_mut(), ool.spilled_registers.entries.end_mut())
                {
                    self.asm.fill(entry.reg, entry.offset, entry.kind);
                }
            }
            self.asm.restore_cached_registers(
                ool.cached_instance_data,
                ool.cached_instance_data.ne(NO_REG.base),
                ool.cached_mem_start,
                ool.cached_mem_start.ne(NO_REG.base),
                ool.cached_mem_index,
            );
            self.asm.emit_jump(ool.continuation.p());
        }
    }

    #[inline]
    pub unsafe fn finish_function(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        if self.did_assembler_bailout(decoder) {
            return;
        }
        // DCHECK_EQ(decoder->control_depth(), 0);
        let has_returns = !self.return_label.is_unused();
        if self.falls_through_to_implicit_return && has_returns {
            let num_returns = decoder.sig.return_count() as u32;
            self.asm.merge_stack_with(self.return_label_state.p(), num_returns, JumpDirection::ForwardJump);
        }
        if has_returns {
            self.asm.bind(self.return_label.p());
            self.asm.cache_state_mut().steal(self.return_label_state.p());
        }
        if has_returns || self.falls_through_to_implicit_return {
            self.return_impl(decoder);
        }
        self.asm.align_frame_size();
        for ool in rt::values(self.out_of_line_code.begin_mut(), self.out_of_line_code.end_mut()) {
            // For correctness and security, it's not a big deal if we put an OOL
            // entry into the wrong list, but memory efficiency would suffer.
            rt::dcheck!(!ool.safepoint_info.is_null());
            self.generate_out_of_line_code(ool);
        }
        // Group all OOL blocks without safepoint information at the end, so that
        // their empty safepoint table entries can be deduplicated.
        for ool in rt::values(
            self.out_of_line_code_without_safepoints.begin_mut(),
            self.out_of_line_code_without_safepoints.end_mut(),
        ) {
            // For correctness and security, it's not a big deal if we put an OOL
            // entry into the wrong list, but memory efficiency would suffer.
            rt::dcheck!(ool.safepoint_info.is_null());
            self.generate_out_of_line_code(ool);
        }
        // DCHECK_EQ(frame_size, __ get_total_frame_size());
        self.asm.patch_prepare_stack_frame(
            self.pc_offset_stack_frame_construction as i32,
            self.safepoint_table_builder.p(),
            V8_FLAGS.wasm_inlining.to_value(),
            self.descriptor.parameter_slot_count(),
            self.descriptor.return_slot_count(),
        );
        self.safepoint_table_builder.emit(self.asm.p().cast(), self.asm.get_total_frame_slot_count_for_gc());
        // Emit the handler table.
        if !self.handlers.empty() {
            self.m().handler_table_offset = HandlerTable::emit_return_table_start(self.asm.p().cast());
            for handler in rt::each(self.handlers.begin_mut(), self.handlers.end_mut()) {
                HandlerTable::emit_return_entry(self.asm.p().cast(), handler.pc_offset, handler.handler.get().pos());
            }
        }
        // The previous calls may have also generated a bailout.
        self.did_assembler_bailout(decoder);
        rt::dcheck!(self.num_exceptions == 0);
        rt::dcheck!(self.next_dead_breakpoint_ptr.is_null());
        if V8_FLAGS.wasm_inlining.to_value() && !self.encountered_call_instructions.empty() {
            // Update the call targets stored in the WasmModule.
            let type_feedback = self.env.module.type_feedback.p();
            let _mutex_guard = rt::scoped(MutexGuard::new(type_feedback.mutex.p()));
            let function_feedback = type_feedback.feedback_for_function.index(Ptr::to(&mut (self.func_index as u32)));
            function_feedback.set_liftoff_frame_size(self.asm.get_total_frame_size() as u32);
            let call_targets = function_feedback.call_targets.p();
            if call_targets.empty() {
                rt::object!(UniqueArray<u32>, t = unique_copy_of_u32(self.encountered_call_instructions.p()));
                call_targets.assign(t);
                // DCHECK_EQ(call_targets, base::vector_of(encountered_call_instructions));
            }
        }
        if self.frame_description.to_bool() {
            self.frame_description.m().total_frame_size = self.asm.get_total_frame_size();
        }
    }

    #[inline]
    pub unsafe fn on_first_error(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        if !self.did_bailout() {
            self.m().bailout_reason = LiftoffBailoutReason::DecodeError;
        }
    }

    /// Load the length of a string, which will be used as steps.
    #[inline(always)]
    pub unsafe fn fuzzer_charge_string_length(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        input: LiftoffRegister,
        pinned: LiftoffRegList,
    ) {
        if self.max_steps.is_null() {
            return;
        }
        let length_reg = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        // is_signed
        // trapping
        self.load_object_field(
            decoder,
            length_reg,
            input.gp(),
            NO_REG,
            (offset_of!(String, length) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            ValueKind::I32,
            false,
            false,
            pinned,
        );
        self.fuzzer_charge_steps_liftoff_register(decoder, length_reg, ValueKind::I32, pinned);
    }

    /// Use steps in `steps_reg` with value kind `kind`.
    #[inline(always)]
    pub unsafe fn fuzzer_charge_steps_liftoff_register(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        steps_reg: LiftoffRegister,
        kind: ValueKind,
        pinned: LiftoffRegList,
    ) {
        if self.max_steps.is_null() {
            return;
        }
        pinned.set_liftoff_register(steps_reg);
        let steps_done = VariantRegister::from_arg_1::<_, pair<Register, ValueKind>>(make_pair::<
            Register,
            Ptr<ValueKind>,
            _,
            _,
            Register,
            ValueKind,
        >(steps_reg.gp(), kind));
        self.check_max_steps(decoder, steps_done, pinned);
    }

    /// Load steps from stack position `stack_idx`.
    #[inline(always)]
    pub unsafe fn fuzzer_charge_steps(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        stack_idx: i32,
        pinned: LiftoffRegList,
    ) {
        if self.max_steps.is_null() {
            return;
        }
        let reg = pinned.set_liftoff_register(self.asm.peek_to_register(stack_idx, pinned));
        let kind = self.asm.cache_state_mut().stack_state.end_mut().offset((-1 - stack_idx) as isize).kind();
        self.fuzzer_charge_steps_liftoff_register(decoder, reg, kind, pinned);
    }

    /// This is the bottlenectk that all other functions above call in order to
    /// perform the actual check.
    #[inline(never)]
    pub unsafe fn check_max_steps(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        steps_done: VariantRegister,
        pinned: LiftoffRegList,
    ) {
        rt::dcheck!(!self.max_steps.is_null());
        let ool = *self.out_of_line_code_without_safepoints.front_mut();
        rt::dcheck!(builtin::ThrowWasmTrapUnreachable == ool.builtin);
        self.asm.decrement_max_steps(self.max_steps, steps_done, ool.label.p(), pinned);
    }

    #[inline(never)]
    pub unsafe fn emit_debugging_info(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, opcode: WasmOpcode) {
        rt::dcheck!(!matches!(self.for_debugging, ForDebugging::NotForDebugging));
        // If OSR is triggered during a builtin call, it must be consumed by
        // {maybe_osr} before the next instruction.
        self.asm.assert_osr_empty();
        if V8_FLAGS.wasm_code_coverage.to_value() && opcode != EXPR_LOOP {
            // Coverage instrumention for 'loop' instructions is emitted in Loop().
            self.emit_coverage_instrumentation_if_reachable(decoder, opcode);
        }
        // Snapshot the value types (from the decoder) here, for potentially
        // building a debug side table entry later. Arguments will have been popped
        // from the stack later (when we need them), and Liftoff does not keep
        // precise type information.
        {
            rt::object!(UniqueArray<ValueType>, t = self.get_stack_value_types_for_debugging(decoder));
            self.stack_value_types_for_debugging.assign(t);
        }
        if !self.max_steps.is_null() {
            let full_opcode: WasmOpcode = if WasmOpcodes::is_prefix_opcode(opcode) {
                Decoder::read_prefixed_opcode_no_validation_tag(&*decoder, Decoder::pc(&*decoder)).first
            } else {
                opcode
            };
            self.check_max_steps(
                decoder,
                VariantRegister::from_arg_0::<_, i32>(get_opcode_cost(full_opcode)),
                LiftoffRegList::new(),
            );
        }
        if !WasmOpcodes::is_breakable(opcode) {
            return;
        }
        let mut has_breakpoint = false;
        if !self.next_breakpoint_ptr.is_null() {
            if *self.next_breakpoint_ptr == 0 {
                // A single breakpoint at offset 0 indicates stepping.
                rt::dcheck!(self.next_breakpoint_ptr.add(1) == self.next_breakpoint_end);
                has_breakpoint = true;
            } else {
                while self.next_breakpoint_ptr != self.next_breakpoint_end
                    && *self.next_breakpoint_ptr < decoder.position()
                {
                    // Skip unreachable breakpoints.
                    self.m().next_breakpoint_ptr = self.next_breakpoint_ptr.add(1);
                }
                if self.next_breakpoint_ptr == self.next_breakpoint_end {
                    self.m().next_breakpoint_end = Ptr::null();
                    self.m().next_breakpoint_ptr = Ptr::null();
                } else if *self.next_breakpoint_ptr == decoder.position() {
                    has_breakpoint = true;
                }
            }
        }
        if !self.did_function_entry_break_checks {
            self.m().did_function_entry_break_checks = true;
            let mut do_break = Label::new();
            let mut no_break = Label::new();
            let flag = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::new()).gp();
            // Check the "hook on function call" flag. If set, trigger a break.
            self.asm.load_from_instance(
                flag,
                self.load_instance_into_register(LiftoffRegList::new(), flag),
                WasmTrustedInstanceData::HOOK_ON_FUNCTION_CALL_ADDRESS_OFFSET as i32,
                assert_field_size::<8>::SIZE,
            );
            let frozen = FreezeCacheState::new(self.asm.p());
            self.asm.load(
                LiftoffRegister::new(flag),
                flag,
                NO_REG,
                0,
                LoadType::new(LoadTypeValue::I32Load8U),
                Ptr::null(),
                false,
                false,
                false,
            );
            if has_breakpoint {
                // We will break anyway, but keep the entry check register usage for
                // consistency. No need for conditional jumps.
                self.emit_breakpoint(decoder);
                has_breakpoint = false;
            } else {
                self.asm.emit_cond_jump(Condition::NOT_ZERO_, do_break.p(), ValueKind::I32, flag, NO_REG, frozen);
                // Check if we should stop on "script entry".
                self.asm.load_from_instance(
                    flag,
                    self.load_instance_into_register(LiftoffRegList::new(), flag),
                    WasmTrustedInstanceData::BREAK_ON_ENTRY_OFFSET as i32,
                    assert_field_size::<1>::SIZE,
                );
                self.asm.emit_cond_jump(Condition::ZERO_, no_break.p(), ValueKind::I32, flag, NO_REG, frozen);
                self.asm.bind(do_break.p());
                self.emit_breakpoint(decoder);
                self.asm.bind(no_break.p());
            }
        }
        let mut has_dead_breakpoint = false;
        if !self.next_dead_breakpoint_ptr.is_null() {
            // DCHECK_LE(decoder->position(), *next_dead_breakpoint_ptr);
            if *self.next_dead_breakpoint_ptr == decoder.position() {
                rt::dcheck!(!has_breakpoint);
                has_dead_breakpoint = true;
                self.m().next_dead_breakpoint_ptr = self.next_dead_breakpoint_ptr.add(1);
                if self.next_dead_breakpoint_ptr == self.next_dead_breakpoint_end {
                    self.m().next_dead_breakpoint_end = Ptr::null();
                    self.m().next_dead_breakpoint_ptr = Ptr::null();
                }
            }
        }
        if has_breakpoint {
            self.emit_breakpoint(decoder);
        } else if has_dead_breakpoint {
            // A frame is paused at this position, but the breakpoint was removed.
            // Adding a dead breakpoint here ensures that the source position exists,
            // and that the offset to the return address is the same as in the old
            // code.
            let mut cont = Label::new();
            self.asm.emit_jump(cont.p());
            self.emit_breakpoint(decoder);
            self.asm.bind(cont.p());
        }
    }

    #[inline]
    pub unsafe fn emit_coverage_instrumentation_if_reachable(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        self.coverage_instrumentation.arrow().emit_coverage_instrumentation_if_reachable(
            decoder,
            opcode,
            move |counter_addr: usize| {
                self.asm.emit_inc_i32_at(counter_addr);
            },
        );
    }

    #[inline]
    pub unsafe fn next_instruction(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, opcode: WasmOpcode) {
        self.trace_cache_state(decoder);
        if !self.has_outstanding_op() && decoder.control_at(0).reachable() {
            // Decoder stack and liftoff stack have to be in sync if current code
            // path is reachable.
            // DCHECK_EQ(decoder->stack_size() + __ num_locals() + num_exceptions, __ cache_state()->stack_state.size());
        }
        // Add a single check, so that the fast path can be inlined while
        // {emit_debugging_info} stays outlined.
        if !matches!(self.for_debugging, ForDebugging::NotForDebugging) {
            self.emit_debugging_info(decoder, opcode);
        }
    }

    #[inline]
    pub unsafe fn emit_breakpoint(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        rt::dcheck!(!matches!(self.for_debugging, ForDebugging::NotForDebugging));
        self.source_position_table_builder.add_position(
            self.asm.pc_offset() as usize,
            SourcePosition::new(decoder.position(), SourcePosition::NOT_INLINED),
            true,
            true,
        );
        self.asm.call_builtin(builtin::WasmDebugBreak);
        self.define_safepoint_with_callee_saved_registers(0);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::AllowRegisters);
        self.maybe_osr();
        // Reload cached registers.
        let instance_data = self.asm.cache_state_mut().cached_instance_data;
        let mem_start = self.asm.cache_state_mut().cached_mem_start;
        self.asm.restore_cached_registers(
            instance_data,
            instance_data.ne(NO_REG.base),
            mem_start,
            mem_start.ne(NO_REG.base),
            self.asm.cache_state_mut().cached_mem_index,
        );
    }

    #[inline]
    pub unsafe fn push_control(&self, block: Ptr<LiftoffCompilerControl>) {
        // The Liftoff stack includes implicit exception refs stored for catch
        // blocks, so that they can be rethrown.
        block.m().num_exceptions = self.num_exceptions;
    }

    #[inline]
    pub unsafe fn block(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, block: Ptr<LiftoffCompilerControl>) {
        self.push_control(block);
    }

    #[inline]
    pub unsafe fn loop_(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, loop_: Ptr<LiftoffCompilerControl>) {
        // Before entering a loop, spill all locals to the stack, in order to free
        // the cache registers, and to avoid unnecessarily reloading stack values
        // into registers at branches.
        //
        // Note: We experimented with implementing better strategies here, involving
        // pre-analysis of the function, to eliminate redundant per-iteration
        // reloads of loop-invariant locals. But the added complexity did not
        // significantly improve performance; the current strategy works well enough
        // and a pre-pass is not worth it.
        self.asm.spill_locals();
        self.asm.spill_loop_args(loop_.start_merge.arity as i32);
        // Loop labels bind at the beginning of the block.
        self.asm.bind(loop_.label.get());
        // Save the current cache state for the merge when jumping to this loop.
        loop_.label_state.split(self.asm.cache_state_mut());
        self.push_control(loop_);
        if V8_FLAGS.wasm_code_coverage.to_value() {
            self.emit_coverage_instrumentation_if_reachable(decoder, EXPR_LOOP);
        }
        if !self.dynamic_tiering() {
            // When the budget-based tiering mechanism is enabled, use that to
            // check for interrupt requests; otherwise execute a stack check in the
            // loop header.
            self.stack_check(decoder, decoder.position());
        }
    }

    #[inline]
    pub unsafe fn try_(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, block: Ptr<LiftoffCompilerControl>) {
        block.m().try_info = self.zone.make_try_info(self.zone);
        self.push_control(block);
    }

    /// Load the property in {RETURN_REGISTER0}.
    #[inline]
    pub unsafe fn get_exception_property(
        &self,
        exception: Ptr<LiftoffVarState>,
        root_index: RootIndex,
    ) -> LiftoffRegister {
        rt::dcheck!(matches!(root_index, RootIndex::KwasmExceptionTagSymbol | RootIndex::KwasmExceptionValuesSymbol));
        let pinned = LiftoffRegList::new();
        let tag_symbol_reg =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.load_exception_symbol(tag_symbol_reg.gp(), pinned, root_index);
        let tag_symbol = LiftoffVarState::with_value(ValueKind::Ref, tag_symbol_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin::WasmGetOwnProperty,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::Ref);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[*exception, tag_symbol]),
                NO_SOURCE_POSITION,
            );
        }
        LiftoffRegister::new(RETURN_REGISTER0)
    }

    #[inline]
    pub unsafe fn catch_exception(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<TagIndexImmediate>,
        block: Ptr<LiftoffCompilerControl>,
        values: Vector<ValueBaseNoValidationTag>,
    ) {
        // DCHECK(block->is_try_catch());
        self.asm.emit_jump(block.label.get());
        // This is the last use of this label. Reuse the field for the label of the
        // next catch block, and jump there if the tag does not match.
        self.asm.bind(block.try_info.catch_label.p());
        block.try_info.catch_label.unuse();
        block.try_info.catch_label.unuse_near();
        self.asm.cache_state_mut().split(block.try_info.catch_state.p());
        // DCHECK_EQ(__ cache_state()->stack_state.back().kind(), Ref);
        let caught_tag = self.get_exception_property(
            self.asm.cache_state_mut().stack_state.back_mut(),
            RootIndex::KwasmExceptionTagSymbol,
        );
        let pinned = LiftoffRegList::new();
        pinned.set_liftoff_register(caught_tag);
        let imm_tag = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        const {
            assert!(
                WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET_END as i32 + 1
                    - WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET as i32
                    == TAGGED_SIZE,
                "field in WasmTrustedInstanceData does not have the expected size"
            )
        };
        self.asm.load_protected_pointer(
            imm_tag,
            self.load_instance_into_register(pinned, imm_tag),
            WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET as i32,
        );
        self.asm.load_tagged_pointer(
            imm_tag,
            imm_tag,
            NO_REG,
            TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::offset_of_element_at(imm.index as i32)
                .wrapping_sub(HEAP_OBJECT_TAG),
            Ptr::null(),
            false,
        );
        if imm.tag.sig.parameter_count() == 1 && WASM_EXTERN_REF.eq(imm.tag.sig.get_param(0)) {
            // Check for the special case where the tag is WebAssembly.JSTag and the
            // exception is not a WebAssembly.Exception. In this case the exception is
            // caught and pushed on the operand stack.
            // Only perform this check if the tag signature is the same as
            // the JSTag signature, i.e. a single externref, otherwise we know
            // statically that it cannot be the JSTag.
            let undefined =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
            self.asm.load_full_pointer(
                undefined.gp(),
                ROOT_REGISTER,
                IsolateData::root_slot_offset(RootIndex::UndefinedValue),
            );
            let js_tag = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
            const {
                assert!(
                    WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET_END as i32 + 1
                        - WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32
                        == TAGGED_SIZE,
                    "field in WasmTrustedInstanceData does not have the expected size"
                )
            };
            self.asm.load_tagged_pointer_from_instance(
                js_tag.gp(),
                self.load_instance_into_register(pinned, js_tag.gp()),
                WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32,
            );
            self.asm.load_tagged_pointer(
                js_tag.gp(),
                js_tag.gp(),
                NO_REG,
                Context::slot_offset(ContextField::WASM_JS_TAG_INDEX as i32),
                Ptr::null(),
                false,
            );
            self.asm.load_tagged_pointer(
                js_tag.gp(),
                js_tag.gp(),
                NO_REG,
                (offset_of!(WasmTagObject, tag) as i32).wrapping_sub(HEAP_OBJECT_TAG),
                Ptr::null(),
                false,
            );
            rt::local!(initial_state = CacheState::construct(self.zone));
            rt::local!(end_state = CacheState::construct(self.zone));
            let mut js_exception = Label::new();
            let mut done = Label::new();
            let mut uncaught = Label::new();
            initial_state.split(self.asm.cache_state_mut());
            let state_merged_explicitly = FreezeCacheState::new(self.asm.p());
            // If the tag is undefined, this is not a wasm exception. Go to a
            // different block to process the JS exception. Otherwise compare it
            // with the expected tag.
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                js_exception.p(),
                ValueKind::RefNull,
                caught_tag.gp(),
                undefined.gp(),
                state_merged_explicitly,
            );
            self.asm.emit_cond_jump(
                Condition::NOT_EQUAL,
                uncaught.p(),
                ValueKind::RefNull,
                imm_tag,
                caught_tag.gp(),
                state_merged_explicitly,
            );
            // Case 1: A wasm exception with a matching tag.
            self.get_exception_values(decoder, self.asm.cache_state_mut().stack_state.back_mut(), imm.tag);
            // get_exception_values modified the cache state. Remember the new state
            // to merge the end state of case 2 into it.
            end_state.steal(self.asm.cache_state_mut());
            self.asm.emit_jump(done.p());
            self.asm.bind(js_exception.p());
            self.asm.cache_state_mut().split(initial_state);
            let state_merged_explicitly = FreezeCacheState::new(self.asm.p());
            self.asm.emit_cond_jump(
                Condition::NOT_EQUAL,
                uncaught.p(),
                ValueKind::RefNull,
                imm_tag,
                js_tag.gp(),
                state_merged_explicitly,
            );
            // Case 2: A JS exception, and the expected tag is JSTag.
            // TODO(thibaudm): Can we avoid some state splitting/stealing by
            // reserving this register earlier and not modifying the state in this
            // block?
            let exception = self.asm.peek_to_register(0, pinned);
            self.asm.push_register(ValueKind::Ref, exception);
            // The exception is now on the stack twice: once as an implicit operand
            // for rethrow, and once as the "unpacked" value.
            self.asm.merge_full_stack_with(end_state);
            self.asm.emit_jump(done.p());
            // Case 3: Either a wasm exception with a mismatching tag, or a JS
            // exception but the expected tag is not JSTag.
            self.asm.bind(uncaught.p());
            self.asm.cache_state_mut().steal(initial_state);
            self.asm.merge_full_stack_with(block.try_info.catch_state.p());
            self.asm.emit_jump(block.try_info.catch_label.p());
            self.asm.bind(done.p());
            self.asm.cache_state_mut().steal(end_state);
        } else {
            let frozen = FreezeCacheState::new(self.asm.p());
            let mut caught = Label::new();
            self.asm.emit_cond_jump(Condition::EQUAL, caught.p(), ValueKind::RefNull, imm_tag, caught_tag.gp(), frozen);
            // The tags don't match, merge the current state into the catch state
            // and jump to the next handler.
            self.asm.merge_full_stack_with(block.try_info.catch_state.p());
            self.asm.emit_jump(block.try_info.catch_label.p());
            self.asm.bind(caught.p());
            self.get_exception_values(decoder, self.asm.cache_state_mut().stack_state.back_mut(), imm.tag);
        }
        if !block.try_info.in_handler {
            block.try_info.m().in_handler = true;
            self.m().num_exceptions = self.num_exceptions.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn rethrow(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, exception: Ptr<LiftoffVarState>) {
        let mut t = rt::room!(FixedSizeSignature<ValueKind, 0, 1, 1>);
        self.call_builtin(
            builtin::WasmRethrow,
            ({
                FixedSizeSignature0::params_with_param_type(t.p(), ValueKind::Ref);
                t.p()
            })
            .cast(),
            initializer_list::of(&[*exception]),
            decoder.position(),
        );
    }

    #[inline]
    pub unsafe fn delegate(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        depth: u32,
        block: Ptr<LiftoffCompilerControl>,
    ) {
        // DCHECK_EQ(block, decoder->control_at(0));
        let target = decoder.control_at(depth);
        // DCHECK(block->is_incomplete_try());
        self.asm.bind(block.try_info.catch_label.p());
        if block.try_info.catch_reached {
            self.asm.cache_state_mut().steal(block.try_info.catch_state.p());
            if depth == decoder.control_depth().wrapping_sub(1) {
                // Delegate to the caller, do not emit a landing pad.
                self.rethrow(decoder, self.asm.cache_state_mut().stack_state.back_mut());
                self.maybe_osr();
            } else {
                // DCHECK(target->is_incomplete_try());
                if target.try_info.catch_reached {
                    self.asm.merge_stack_with(target.try_info.catch_state.p(), 1, JumpDirection::ForwardJump);
                } else {
                    {
                        rt::local!(
                            CacheState,
                            t = self.asm.merge_into_new_state(
                                self.asm.num_locals(),
                                1,
                                target.stack_depth.wrapping_add(target.num_exceptions as u32),
                                IgnoreLocals::IncludeLocals
                            )
                        );
                        target.try_info.catch_state.assign_move(t);
                    }
                    target.try_info.m().catch_reached = true;
                }
                self.asm.emit_jump(target.try_info.catch_label.p());
            }
        }
    }

    #[inline]
    pub unsafe fn rethrow_liftoff_compiler_control(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        try_block: Ptr<LiftoffCompilerControl>,
    ) {
        let index = try_block.try_info.catch_state.stack_height().wrapping_sub(1) as i32;
        let exception = self.asm.cache_state_mut().stack_state.index_mut(index as usize);
        self.rethrow(decoder, exception);
        let pc_offset = self.asm.pc_offset();
        self.maybe_osr();
        self.emit_landing_pad(decoder, pc_offset);
    }

    #[inline]
    pub unsafe fn catch_all(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, block: Ptr<LiftoffCompilerControl>) {
        // DCHECK(block->is_try_catchall() || block->is_try_catch());
        // DCHECK_EQ(decoder->control_at(0), block);
        self.asm.bind(block.try_info.catch_label.p());
        self.asm.cache_state_mut().split(block.try_info.catch_state.p());
        if !block.try_info.in_handler {
            block.try_info.m().in_handler = true;
            self.m().num_exceptions = self.num_exceptions.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn try_table(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, block: Ptr<LiftoffCompilerControl>) {
        block.m().try_info = self.zone.make_try_info(self.zone);
        self.push_control(block);
    }

    #[inline]
    pub unsafe fn catch_case(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        block: Ptr<LiftoffCompilerControl>,
        catch_case: Ptr<CatchCase>,
        values: Vector<ValueBaseNoValidationTag>,
    ) {
        // DCHECK(block->is_try_table());
        // This is the last use of this label. Reuse the field for the label of the
        // next catch block, and jump there if the tag does not match.
        self.asm.bind(block.try_info.catch_label.p());
        block.try_info.catch_label.unuse();
        block.try_info.catch_label.unuse_near();
        self.asm.cache_state_mut().split(block.try_info.catch_state.p());
        if catch_case.kind == CATCH_ALL || catch_case.kind == CATCH_ALL_REF {
            // The landing pad pushed the exception on the stack, so keep
            // it there for {CATCH_ALL_REF}, and drop it for {CATCH_ALL}.
            if catch_case.kind == CATCH_ALL {
                self.asm.drop_values(1);
            }
            self.br_or_ret(decoder, catch_case.br_imm.depth);
            return;
        }
        // DCHECK_EQ(__ cache_state()->stack_state.back().kind(), Ref);
        let caught_tag = self.get_exception_property(
            self.asm.cache_state_mut().stack_state.back_mut(),
            RootIndex::KwasmExceptionTagSymbol,
        );
        let mut pinned = LiftoffRegList::new();
        pinned.set_liftoff_register(caught_tag);
        let imm_tag = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        const {
            assert!(
                WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET_END as i32 + 1
                    - WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET as i32
                    == TAGGED_SIZE,
                "field in WasmTrustedInstanceData does not have the expected size"
            )
        };
        self.asm.load_protected_pointer(
            imm_tag,
            self.load_instance_into_register(pinned, imm_tag),
            WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET as i32,
        );
        self.asm.load_tagged_pointer(
            imm_tag,
            imm_tag,
            NO_REG,
            TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::offset_of_element_at(
                catch_case.maybe_tag.tag_imm.index as i32,
            )
            .wrapping_sub(HEAP_OBJECT_TAG),
            Ptr::null(),
            false,
        );
        let exn = *self.asm.cache_state_mut().stack_state.back_mut();
        if catch_case.maybe_tag.tag_imm.tag.sig.parameter_count() == 1
            && WASM_EXTERN_REF.eq(catch_case.maybe_tag.tag_imm.tag.sig.get_param(0))
        {
            // Check for the special case where the tag is WebAssembly.JSTag and the
            // exception is not a WebAssembly.Exception. In this case the exception is
            // caught and pushed on the operand stack.
            // Only perform this check if the tag signature is the same as
            // the JSTag signature, i.e. a single externref, otherwise we know
            // statically that it cannot be the JSTag.
            let undefined =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
            self.asm.load_full_pointer(
                undefined.gp(),
                ROOT_REGISTER,
                IsolateData::root_slot_offset(RootIndex::UndefinedValue),
            );
            let js_tag = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
            const {
                assert!(
                    WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET_END as i32 + 1
                        - WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32
                        == TAGGED_SIZE,
                    "field in WasmTrustedInstanceData does not have the expected size"
                )
            };
            self.asm.load_tagged_pointer_from_instance(
                js_tag.gp(),
                self.load_instance_into_register(pinned, js_tag.gp()),
                WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32,
            );
            self.asm.load_tagged_pointer(
                js_tag.gp(),
                js_tag.gp(),
                NO_REG,
                Context::slot_offset(ContextField::WASM_JS_TAG_INDEX as i32),
                Ptr::null(),
                false,
            );
            self.asm.load_tagged_pointer(
                js_tag.gp(),
                js_tag.gp(),
                NO_REG,
                (offset_of!(WasmTagObject, tag) as i32).wrapping_sub(HEAP_OBJECT_TAG),
                Ptr::null(),
                false,
            );
            rt::local!(initial_state = CacheState::construct(self.zone));
            rt::local!(end_state = CacheState::construct(self.zone));
            let mut js_exception = Label::new();
            let mut done = Label::new();
            let mut uncaught = Label::new();
            initial_state.split(self.asm.cache_state_mut());
            let state_merged_explicitly = FreezeCacheState::new(self.asm.p());
            // If the tag is undefined, this is not a wasm exception. Go to a
            // different block to process the JS exception. Otherwise compare it
            // with the expected tag.
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                js_exception.p(),
                ValueKind::RefNull,
                caught_tag.gp(),
                undefined.gp(),
                state_merged_explicitly,
            );
            self.asm.emit_cond_jump(
                Condition::NOT_EQUAL,
                uncaught.p(),
                ValueKind::RefNull,
                imm_tag,
                caught_tag.gp(),
                state_merged_explicitly,
            );
            // Case 1: A wasm exception with a matching tag.
            self.get_exception_values(
                decoder,
                self.asm.cache_state_mut().stack_state.back_mut(),
                catch_case.maybe_tag.tag_imm.tag,
            );
            // get_exception_values modified the cache state. Remember the new state
            // to merge the end state of case 2 into it.
            end_state.steal(self.asm.cache_state_mut());
            self.asm.emit_jump(done.p());
            self.asm.bind(js_exception.p());
            self.asm.cache_state_mut().split(initial_state);
            let state_merged_explicitly = FreezeCacheState::new(self.asm.p());
            self.asm.emit_cond_jump(
                Condition::NOT_EQUAL,
                uncaught.p(),
                ValueKind::RefNull,
                imm_tag,
                js_tag.gp(),
                state_merged_explicitly,
            );
            // Case 2: A JS exception, and the expected tag is JSTag.
            // TODO(thibaudm): Can we avoid some state splitting/stealing by
            // reserving this register earlier and not modifying the state in this
            // block?
            let exception = self.asm.peek_to_register(0, pinned);
            self.asm.push_register(ValueKind::RefNull, exception);
            // The exception is now on the stack twice: once as an implicit operand
            // for rethrow, and once as the "unpacked" value.
            self.asm.merge_full_stack_with(end_state);
            self.asm.emit_jump(done.p());
            // Case 3: Either a wasm exception with a mismatching tag, or a JS
            // exception but the expected tag is not JSTag.
            self.asm.bind(uncaught.p());
            self.asm.cache_state_mut().steal(initial_state);
            self.asm.merge_full_stack_with(block.try_info.catch_state.p());
            self.asm.emit_jump(block.try_info.catch_label.p());
            self.asm.bind(done.p());
            self.asm.cache_state_mut().steal(end_state);
        } else {
            let frozen = FreezeCacheState::new(self.asm.p());
            let mut caught = Label::new();
            self.asm.emit_cond_jump(Condition::EQUAL, caught.p(), ValueKind::RefNull, imm_tag, caught_tag.gp(), frozen);
            // The tags don't match, merge the current state into the catch state
            // and jump to the next handler.
            self.asm.merge_full_stack_with(block.try_info.catch_state.p());
            self.asm.emit_jump(block.try_info.catch_label.p());
            self.asm.bind(caught.p());
            pinned = LiftoffRegList::new();
            self.get_exception_values(
                decoder,
                self.asm.cache_state_mut().stack_state.back_mut(),
                catch_case.maybe_tag.tag_imm.tag,
            );
        }
        if catch_case.kind == CATCH_REF {
            // Append the exception on the operand stack.
            rt::dcheck!(exn.is_stack());
            let rc = reg_class_for(ValueKind::RefNull);
            let reg = self.asm.get_unused_register_reg_class(rc, pinned);
            self.asm.fill(reg, exn.offset(), ValueKind::RefNull);
            self.asm.push_register(ValueKind::RefNull, reg);
        }
        // There is an extra copy of the exception at this point, below the unpacked
        // values (if any). It will be dropped in the branch below.
        self.br_or_ret(decoder, catch_case.br_imm.depth);
        let is_last = catch_case == block.catch_cases.back();
        if is_last && !decoder.has_catch_all(block) {
            self.asm.bind(block.try_info.catch_label.p());
            self.asm.cache_state_mut().steal(block.try_info.catch_state.p());
            self.throw_ref(decoder, Ptr::null());
        }
    }

    #[inline]
    pub unsafe fn throw_ref(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, p2: Ptr<ValueBaseNoValidationTag>) {
        // Like Rethrow, but pops the exception from the stack.
        let exn = self.asm.pop_var_state();
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 0, 1, 1>);
            self.call_builtin(
                builtin::WasmThrowRef,
                ({
                    FixedSizeSignature0::params_with_param_type(t.p(), ValueKind::Ref);
                    t.p()
                })
                .cast(),
                initializer_list::of(&[exn]),
                decoder.position(),
            );
        }
        let pc_offset = self.asm.pc_offset_for_safepoint();
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.maybe_osr();
        self.emit_landing_pad(decoder, pc_offset);
    }

    /// LINT.IfChange
    #[inline]
    pub unsafe fn cont_new(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<ContIndexImmediate>,
        func_ref: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        // Use UNIMPLEMENTED under --liftoff-only to avoid spurious fuzzer reports.
        // Otherwise, bail out to Turboshaft.
        if V8_FLAGS.liftoff_only.to_value() {
            unimplemented!();
        } else {
            self.unsupported(decoder, LiftoffBailoutReason::Wasmfx, c"unimplemented Liftoff instruction: cont.new".p());
        }
    }

    // LINT.ThenChange(/test/mjsunit/wasm/compilation-hints/hints-and-deopts.js)

    #[inline]
    pub unsafe fn cont_bind(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        orig_imm: Ptr<ContIndexImmediate>,
        input_cont: ValueBaseNoValidationTag,
        args: Ptr<ValueBaseNoValidationTag>,
        new_imm: Ptr<ContIndexImmediate>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        // Use UNIMPLEMENTED under --liftoff-only to avoid spurious fuzzer reports.
        // Otherwise, bail out to Turboshaft.
        if V8_FLAGS.liftoff_only.to_value() {
            unimplemented!();
        } else {
            self.unsupported(
                decoder,
                LiftoffBailoutReason::Wasmfx,
                c"unimplemented Liftoff instruction: cont.bind".p(),
            );
        }
    }

    #[inline]
    pub unsafe fn resume(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<ContIndexImmediate>,
        handlers: Vector<HandlerCase>,
        cont_ref: Ptr<ValueBaseNoValidationTag>,
        args: Ptr<ValueBaseNoValidationTag>,
        returns: Ptr<ValueBaseNoValidationTag>,
    ) {
        // Use UNIMPLEMENTED under --liftoff-only to avoid spurious fuzzer reports.
        // Otherwise, bail out to Turboshaft.
        if V8_FLAGS.liftoff_only.to_value() {
            unimplemented!();
        } else {
            self.unsupported(decoder, LiftoffBailoutReason::Wasmfx, c"unimplemented Liftoff instruction: resume".p());
        }
    }

    #[inline]
    pub unsafe fn resume_handler(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        handler: Ptr<HandlerCase>,
        handler_index: usize,
        cont: Ptr<ValueBaseNoValidationTag>,
        tag_params: Ptr<ValueBaseNoValidationTag>,
    ) {
        // "Resume" bails out before this can be reached.
        unreachable!()
    }

    #[inline]
    pub unsafe fn resume_throw(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        cont_imm: Ptr<ContIndexImmediate>,
        exc_imm: Ptr<TagIndexImmediate>,
        handlers: Vector<HandlerCase>,
        cont: Ptr<ValueBaseNoValidationTag>,
        args: Ptr<ValueBaseNoValidationTag>,
        returns: Ptr<ValueBaseNoValidationTag>,
    ) {
        // Use UNIMPLEMENTED under --liftoff-only to avoid spurious fuzzer reports.
        // Otherwise, bail out to Turboshaft.
        if V8_FLAGS.liftoff_only.to_value() {
            unimplemented!();
        } else {
            self.unsupported(
                decoder,
                LiftoffBailoutReason::Wasmfx,
                c"unimplemented Liftoff instruction: resume_throw".p(),
            );
        }
    }

    #[inline]
    pub unsafe fn resume_throw_ref(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        cont_imm: Ptr<ContIndexImmediate>,
        handlers: Vector<HandlerCase>,
        cont: Ptr<ValueBaseNoValidationTag>,
        exn: Ptr<ValueBaseNoValidationTag>,
        returns: Ptr<ValueBaseNoValidationTag>,
    ) {
        // Use UNIMPLEMENTED under --liftoff-only to avoid spurious fuzzer reports.
        // Otherwise, bail out to Turboshaft.
        if V8_FLAGS.liftoff_only.to_value() {
            unimplemented!();
        } else {
            self.unsupported(
                decoder,
                LiftoffBailoutReason::Wasmfx,
                c"unimplemented Liftoff instruction: resume_throw_ref".p(),
            );
        }
    }

    #[inline]
    pub unsafe fn switch(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        tag_imm: Ptr<TagIndexImmediate>,
        con_imm: Ptr<ContIndexImmediate>,
        cont_ref: Ptr<ValueBaseNoValidationTag>,
        args: Ptr<ValueBaseNoValidationTag>,
        returns: Ptr<ValueBaseNoValidationTag>,
    ) {
        // Use UNIMPLEMENTED under --liftoff-only to avoid spurious fuzzer reports.
        // Otherwise, bail out to Turboshaft.
        if V8_FLAGS.liftoff_only.to_value() {
            unimplemented!();
        } else {
            self.unsupported(decoder, LiftoffBailoutReason::Wasmfx, c"unimplemented Liftoff instruction: switch".p());
        }
    }

    #[inline]
    pub unsafe fn begin_effect_handlers(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) { unreachable!() }

    #[inline]
    pub unsafe fn end_effect_handlers(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) { unreachable!() }

    #[inline]
    pub unsafe fn suspend(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<TagIndexImmediate>,
        args: Ptr<ValueBaseNoValidationTag>,
        returns: Ptr<ValueBaseNoValidationTag>,
    ) {
        // Use UNIMPLEMENTED under --liftoff-only to avoid spurious fuzzer reports.
        // Otherwise, bail out to Turboshaft.
        if V8_FLAGS.liftoff_only.to_value() {
            unimplemented!();
        } else {
            self.unsupported(decoder, LiftoffBailoutReason::Wasmfx, c"unimplemented Liftoff instruction: suspend".p());
        }
    }

    /// Before emitting the conditional branch, {will_freeze} will be initialized
    /// to prevent cache state changes in conditionally executed code.
    #[inline]
    pub unsafe fn jump_if_false(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        false_dst: Ptr<Label>,
        will_freeze: Ptr<optional_3<FreezeCacheState>>,
    ) {
        // DCHECK(!will_freeze.has_value());
        let mut cond: Condition =
            if self.test_and_reset_outstanding_op(EXPR_I32_EQZ) { Condition::NOT_ZERO_ } else { Condition::ZERO_ };
        if !self.has_outstanding_op() {
            // Unary comparison.
            let value = self.asm.pop_to_register(LiftoffRegList::new()).gp();
            will_freeze.emplace_0(self.asm.p());
            self.asm.emit_cond_jump(cond, false_dst, ValueKind::I32, value, NO_REG, *(*will_freeze).deref_mut_2());
            return;
        }
        // Binary comparison of i32 values.
        cond = negate(get_compare_condition(self.outstanding_op));
        self.m().outstanding_op = Self::NO_OUTSTANDING_OP;
        let rhs_slot = *self.asm.cache_state_mut().stack_state.back_mut();
        if rhs_slot.is_const() {
            // Compare to a constant.
            let rhs_imm = rhs_slot.i32_const();
            self.asm.cache_state_mut().stack_state.pop_back(1);
            let lhs = self.asm.pop_to_register(LiftoffRegList::new()).gp();
            will_freeze.emplace_0(self.asm.p());
            self.asm.emit_i32_cond_jumpi(cond, false_dst, lhs, rhs_imm, *(*will_freeze).deref_mut_2());
            return;
        }
        let rhs = self.asm.pop_to_register(LiftoffRegList::new()).gp();
        let lhs_slot = *self.asm.cache_state_mut().stack_state.back_mut();
        if lhs_slot.is_const() {
            // Compare a constant to an arbitrary value.
            let lhs_imm = lhs_slot.i32_const();
            self.asm.cache_state_mut().stack_state.pop_back(1);
            // Flip the condition, because {lhs} and {rhs} are swapped.
            will_freeze.emplace_0(self.asm.p());
            self.asm.emit_i32_cond_jumpi(flip(cond), false_dst, rhs, lhs_imm, *(*will_freeze).deref_mut_2());
            return;
        }
        // Compare two arbitrary values.
        let lhs = self.asm.pop_to_register(LiftoffRegList::with_regs(rhs)).gp();
        will_freeze.emplace_0(self.asm.p());
        self.asm.emit_cond_jump(cond, false_dst, ValueKind::I32, lhs, rhs, *(*will_freeze).deref_mut_2());
    }

    #[inline]
    pub unsafe fn if_(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        cond: Ptr<ValueBaseNoValidationTag>,
        if_block: Ptr<LiftoffCompilerControl>,
    ) {
        // DCHECK_EQ(if_block, decoder->control_at(0));
        // DCHECK(if_block->is_if());
        // Allocate the else state.
        if_block.m().else_state = self.zone.make_else_state(self.zone);
        // Test the condition on the value stack, jump to else if zero.
        let mut frozen = optional_3::<FreezeCacheState>::new();
        self.jump_if_false(decoder, if_block.else_state.label.get(), frozen.p());
        frozen.base.reset();
        // Store the state (after popping the value) for executing the else branch.
        if_block.else_state.state.split(self.asm.cache_state_mut());
        self.push_control(if_block);
    }

    #[inline]
    pub unsafe fn fall_thru_to(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, c: Ptr<LiftoffCompilerControl>) {
        // DCHECK_IMPLIES(c->is_try_catchall(), !c->end_merge.reached);
        if c.end_merge.reached {
            self.asm.merge_stack_with(c.label_state.p(), c.br_merge().arity, JumpDirection::ForwardJump);
        } else {
            rt::local!(t, CacheState);
            c.label_state.assign_move({
                self.asm.merge_into_new_state(
                    t,
                    self.asm.num_locals(),
                    c.end_merge.arity,
                    c.stack_depth.wrapping_add(c.num_exceptions as u32),
                    IgnoreLocals::IncludeLocals,
                );
                t
            });
        }
        self.asm.emit_jump(c.label.get());
        self.trace_cache_state(decoder);
    }

    #[inline]
    pub unsafe fn finish_one_armed_if(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        c: Ptr<LiftoffCompilerControl>,
    ) {
        // DCHECK(c->is_onearmed_if());
        if c.end_merge.reached {
            // Someone already merged to the end of the if. Merge both arms into that.
            if c.reachable() {
                // Merge the if state into the end state.
                self.asm.merge_full_stack_with(c.label_state.p());
                self.asm.emit_jump(c.label.get());
            }
            // Merge the else state into the end state. Set this state as the current
            // state first so helper functions know which registers are in use.
            self.asm.bind(c.else_state.label.get());
            self.asm.cache_state_mut().steal(c.else_state.state.p());
            self.asm.merge_full_stack_with(c.label_state.p());
            self.asm.cache_state_mut().steal(c.label_state.p());
        } else if c.reachable() {
            // No merge yet at the end of the if, but we need to create a merge for
            // the both arms of this if. Thus init the merge point from the current
            // state, then merge the else state into that.
            rt::dcheck!(c.start_merge.arity == c.end_merge.arity);
            {
                rt::local!(t, CacheState);
                c.label_state.assign_move({
                    self.asm.merge_into_new_state(
                        t,
                        self.asm.num_locals(),
                        c.start_merge.arity,
                        c.stack_depth.wrapping_add(c.num_exceptions as u32),
                        IgnoreLocals::IncludeLocals,
                    );
                    t
                });
            }
            self.asm.emit_jump(c.label.get());
            // Merge the else state into the end state. Set this state as the current
            // state first so helper functions know which registers are in use.
            self.asm.bind(c.else_state.label.get());
            self.asm.cache_state_mut().steal(c.else_state.state.p());
            self.asm.merge_full_stack_with(c.label_state.p());
            self.asm.cache_state_mut().steal(c.label_state.p());
        } else {
            // No merge needed, just continue with the else state.
            self.asm.bind(c.else_state.label.get());
            self.asm.cache_state_mut().steal(c.else_state.state.p());
        }
    }

    #[inline]
    pub unsafe fn finish_try(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, c: Ptr<LiftoffCompilerControl>) {
        // DCHECK(c->is_try_catch() || c->is_try_catchall() || c->is_try_table());
        if !c.end_merge.reached {
            if c.try_info.catch_reached && !c.is_try_table() {
                // Drop the implicit exception ref.
                self.asm.drop_exception_value_at_offset(
                    self.asm.num_locals().wrapping_add(c.stack_depth).wrapping_add(c.num_exceptions as u32) as i32,
                );
            }
            // Else we did not enter the catch state, continue with the current state.
        } else {
            if c.reachable() {
                self.asm.merge_stack_with(c.label_state.p(), c.br_merge().arity, JumpDirection::ForwardJump);
            }
            self.asm.cache_state_mut().steal(c.label_state.p());
        }
        if c.try_info.catch_reached && !c.is_try_table() {
            self.m().num_exceptions = self.num_exceptions.wrapping_sub(1);
        }
    }

    #[inline]
    pub unsafe fn pop_control(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, c: Ptr<LiftoffCompilerControl>) {
        if c.is_loop() {
            // A loop just falls through.
            return;
        }
        if c.is_onearmed_if() {
            // Special handling for one-armed ifs.
            self.finish_one_armed_if(decoder, c);
        } else if c.is_try_catch() || c.is_try_catchall() || c.is_try_table() {
            self.finish_try(decoder, c);
        } else if c.end_merge.reached {
            // There is a merge already. Merge our state into that, then continue with
            // that state.
            if c.reachable() {
                self.asm.merge_full_stack_with(c.label_state.p());
            }
            self.asm.cache_state_mut().steal(c.label_state.p());
        } else {
            // No merge, just continue with our current state.
        }
        if !c.label.get().is_bound() {
            self.asm.bind(c.label.get());
        }
    }

    /// Call a C function (with default C calling conventions). Returns the
    /// register holding the result if any.
    #[inline]
    pub unsafe fn generate_c_call(
        &self,
        return_kind: ValueKind,
        args: initializer_list<LiftoffVarState>,
        ext_ref: ExternalReference,
    ) -> LiftoffRegister {
        self.asm.spill_all_registers();
        self.asm.call_c(args, ext_ref);
        if needs_gp_reg_pair(return_kind) {
            return LiftoffRegister::for_pair(RETURN_REGISTER0, RETURN_REGISTER1);
        }
        LiftoffRegister::new(RETURN_REGISTER0)
    }

    #[inline]
    pub unsafe fn generate_c_call_with_stack_buffer(
        &self,
        result_regs: Ptr<LiftoffRegister>,
        return_kind: ValueKind,
        out_argument_kind: ValueKind,
        args: initializer_list<LiftoffVarState>,
        ext_ref: ExternalReference,
    ) {
        // Before making a call, spill all cache registers.
        self.asm.spill_all_registers();
        // Store arguments on our stack, then align the stack for calling to C.
        let mut param_bytes: i32 = 0;
        for arg in rt::each(args.begin(), args.end()) {
            param_bytes = param_bytes.wrapping_add(value_kind_size(arg.kind()));
        }
        let out_arg_bytes: i32 =
            if matches!(out_argument_kind, ValueKind::Void) { 0 } else { value_kind_size(out_argument_kind) };
        let stack_bytes = param_bytes.max(out_arg_bytes);
        self.asm.call_c_with_stack_buffer(args, result_regs, return_kind, out_argument_kind, stack_bytes, ext_ref);
    }

    #[inline]
    pub unsafe fn call_emit_fn_closure(
        &self,
        fn_: impl Fn(LiftoffRegister, LiftoffRegister) + Copy,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
    ) {
        fn_(args, args_2);
    }

    #[inline]
    pub unsafe fn call_emit_fn(
        &self,
        fn_: impl Fn(LiftoffRegister, LiftoffRegister, LiftoffRegister) + Copy,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: LiftoffRegister,
    ) {
        fn_(args, args_2, args_3);
    }

    /// Convert {LiftoffRegister} to {AssemblerRegisterConverter}, other types stay
    /// unchanged.
    #[inline]
    pub unsafe fn convert_assembler_arg<T: Copy>(&self, t: T) -> T { t }

    #[inline]
    pub unsafe fn bind_first(&self, fn_: rt::MemberFn, arg: Condition) -> EmitFnWithFirstArg {
        EmitFnWithFirstArg { fn_, first_arg: arg }
    }

    #[inline]
    pub unsafe fn emit_un_op_void_closure<const RESULT_KIND: u8, const N: u8>(
        &self,
        fn_: impl Fn(LiftoffRegister, LiftoffRegister) + Copy,
    ) {
        let src_rc = RegClass::from_raw(N);
        let result_rc = RegClass::from_raw(N);
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let dst: LiftoffRegister = if src_rc == result_rc {
            self.asm.get_unused_register_reg_class_liftoff_register(
                result_rc,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(result_rc, LiftoffRegList::new())
        };
        self.call_emit_fn_closure(fn_, dst, src);
        self.asm.push_register(ValueKind::from_raw(RESULT_KIND), dst);
    }

    #[inline]
    pub unsafe fn emit_un_op_void_member<const SRC_KIND: u8>(&self, fn_: rt::MemberFn) {
        let src_rc = RegClass::FpReg;
        let result_rc = RegClass::FpReg;
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let dst: LiftoffRegister = if src_rc == result_rc {
            self.asm.get_unused_register_reg_class_liftoff_register(
                result_rc,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(result_rc, LiftoffRegList::new())
        };
        self.call_emit_fn_member_with_2_args_3(fn_, dst, src);
        self.asm.push_register(ValueKind::from_raw(SRC_KIND), dst);
    }

    #[inline]
    pub unsafe fn emit_un_op<const RESULT_KIND: u8, const N: u8, const M: u8>(&self, fn_: rt::MemberFn) {
        let src_rc = RegClass::from_raw(N);
        let result_rc = RegClass::from_raw(M);
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let dst: LiftoffRegister = if src_rc == result_rc {
            self.asm.get_unused_register_reg_class_liftoff_register(
                result_rc,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(result_rc, LiftoffRegList::new())
        };
        self.call_emit_fn_member_with_2_args_4(fn_, dst, src);
        self.asm.push_register(ValueKind::from_raw(RESULT_KIND), dst);
    }

    #[inline]
    pub unsafe fn emit_float_un_op_with_c_fallback<const KIND: u8>(
        &self,
        emit_fn: rt::MemberFn,
        fallback_fn: Option<unsafe fn() -> ExternalReference>,
    ) {
        let emit_with_c_fallback = move |mut dst: LiftoffRegister, src: LiftoffRegister| {
            if emit_fn.get::<unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool, _>(self.asm.p())(
                emit_fn.adjust(self.asm.p()).raw(),
                rt::same_bytes(dst.fp()),
                rt::same_bytes(src.fp()),
            ) {
                return;
            }
            let ext_ref: ExternalReference = rt::known(fallback_fn)();
            self.generate_c_call_with_stack_buffer(
                dst.p(),
                ValueKind::Void,
                ValueKind::from_raw(KIND),
                initializer_list::of(&[LiftoffVarState::with_value(ValueKind::from_raw(KIND), src, 0)]),
                ext_ref,
            );
        };
        self.emit_un_op_void_closure::<KIND, { RegClass::FpReg as u8 }>(emit_with_c_fallback);
    }

    #[inline]
    pub unsafe fn emit_type_conversion<const DST_KIND: u8, const N: u8, const M: u8, const K: bool>(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let dst: LiftoffRegister = if RegClass::from_raw(N) == RegClass::from_raw(M) {
            self.asm.get_unused_register_reg_class_liftoff_register(
                RegClass::from_raw(M),
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(RegClass::from_raw(M), LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(K as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(K as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            unreachable!();
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::from_raw(DST_KIND), dst);
    }

    #[inline]
    pub unsafe fn emit_bin_op_member<const SRC_KIND: u8>(&self, fn_: rt::MemberFn) {
        let rhs = self.asm.pop_to_register(LiftoffRegList::new());
        let lhs = self.asm.pop_to_register(LiftoffRegList::with_regs(rhs));
        let dst: LiftoffRegister = if EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS == EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS {
            self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS,
                initializer_list::of(&[lhs, rhs]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS, LiftoffRegList::new())
        };
        self.call_emit_fn_member_with_3_args_2(fn_, dst, lhs, rhs);
        self.asm.push_register(ValueKind::from_raw(SRC_KIND), dst);
    }

    #[inline]
    pub unsafe fn emit_bin_op_member_emit_fn_with_first_arg(&self, fn_: EmitFnWithFirstArg) {
        let rhs = self.asm.pop_to_register(LiftoffRegList::new());
        let lhs = self.asm.pop_to_register(LiftoffRegList::with_regs(rhs));
        let dst: LiftoffRegister = if EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS == EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS {
            self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS,
                initializer_list::of(&[lhs, rhs]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS, LiftoffRegList::new())
        };
        self.call_emit_fn_member_emit_fn_with_first_arg_2(fn_, dst, lhs, rhs);
        self.asm.push_register(ValueKind::I32, dst);
    }

    #[inline]
    pub unsafe fn emit_bin_op_closure<const SRC_KIND: u8>(
        &self,
        fn_: impl Fn(LiftoffRegister, LiftoffRegister, LiftoffRegister) + Copy,
    ) {
        let rhs = self.asm.pop_to_register(LiftoffRegList::new());
        let lhs = self.asm.pop_to_register(LiftoffRegList::with_regs(rhs));
        let dst: LiftoffRegister = if EMIT_BIN_OP_SRC_RC_NO_SWAP_LHS_RHS == EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS {
            self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS,
                initializer_list::of(&[lhs, rhs]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS, LiftoffRegList::new())
        };
        self.call_emit_fn(fn_, dst, lhs, rhs);
        self.asm.push_register(ValueKind::from_raw(SRC_KIND), dst);
    }

    #[inline]
    pub unsafe fn emit_bin_op_member_emit_fn_with_first_arg_2(&self, fn_: EmitFnWithFirstArg) {
        let rhs = self.asm.pop_to_register(LiftoffRegList::new());
        let lhs = self.asm.pop_to_register(LiftoffRegList::with_regs(rhs));
        let dst: LiftoffRegister = if EMIT_BIN_OP_SRC_RC_NO_SWAP_LHS_RHS == EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS {
            self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS,
                initializer_list::of(&[lhs, rhs]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS, LiftoffRegList::new())
        };
        self.call_emit_fn_member_emit_fn_with_first_arg(fn_, dst, lhs, rhs);
        self.asm.push_register(ValueKind::I32, dst);
    }

    #[inline]
    pub unsafe fn emit_bin_op<const SRC_KIND: u8, const N: u8, const M: u8>(&self, fn_: rt::MemberFn) {
        let rhs = self.asm.pop_to_register(LiftoffRegList::new());
        let lhs = self.asm.pop_to_register(LiftoffRegList::with_regs(rhs));
        let dst: LiftoffRegister = if RegClass::from_raw(N) == RegClass::from_raw(M) {
            self.asm.get_unused_register_reg_class_liftoff_register(
                RegClass::from_raw(M),
                initializer_list::of(&[lhs, rhs]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(RegClass::from_raw(M), LiftoffRegList::new())
        };
        self.call_emit_fn_member_with_3_args_3(fn_, dst, lhs, rhs);
        self.asm.push_register(ValueKind::from_raw(SRC_KIND), dst);
    }

    #[inline]
    pub unsafe fn emit_i32_cmp_op<const OPCODE: u32>(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        // DCHECK(decoder->lookahead(0, opcode));
        if (decoder.lookahead(1, EXPR_BR_IF as u8) || decoder.lookahead(1, EXPR_IF as u8))
            && matches!(self.for_debugging, ForDebugging::NotForDebugging)
        {
            // DCHECK(!has_outstanding_op());
            self.m().outstanding_op = OPCODE;
            return;
        }
        self.emit_bin_op_member_emit_fn_with_first_arg_2(self.bind_first(
            rt::MemberFn::new(
                LiftoffAssembler::emit_i32_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
            ),
            get_compare_condition(OPCODE),
        ));
    }

    #[inline]
    pub unsafe fn emit_simd_float_rounding_op_with_c_fallback(
        &self,
        emit_fn: rt::MemberFn,
        ext_ref: Option<unsafe fn() -> ExternalReference>,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst = self.asm.get_unused_register_reg_class_liftoff_register(
            EMIT_SIMD_FLOAT_ROUNDING_OP_WITH_C_FALLBACK_RC,
            initializer_list::of(&[src]),
            LiftoffRegList::new(),
        );
        if !emit_fn.get::<unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool, _>(self.asm.p())(
            emit_fn.adjust(self.asm.p()).raw(),
            rt::same_bytes(dst),
            rt::same_bytes(src),
        ) {
            // Return v128 via stack for ARM.
            self.generate_c_call_with_stack_buffer(
                dst.p(),
                ValueKind::Void,
                ValueKind::S128,
                initializer_list::of(&[LiftoffVarState::with_value(ValueKind::S128, src, 0)]),
                rt::known(ext_ref)(),
            );
        }
        self.asm.push_register(ValueKind::S128, dst);
    }

    #[inline]
    pub unsafe fn emit_simd_float_bin_op_with_c_fallback(
        &self,
        emit_fn: rt::MemberFn,
        ext_ref: Option<unsafe fn() -> ExternalReference>,
    ) {
        let src2 = self.asm.pop_to_register(LiftoffRegList::new());
        let src1 = self.asm.pop_to_register(LiftoffRegList::with_regs(src2));
        let mut dst = self.asm.get_unused_register_reg_class_liftoff_register(
            EMIT_SIMD_FLOAT_BIN_OP_WITH_C_FALLBACK_RC,
            initializer_list::of(&[src1, src2]),
            LiftoffRegList::new(),
        );
        if !emit_fn.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool, _>(self.asm.p())(
            emit_fn.adjust(self.asm.p()).raw(),
            rt::same_bytes(dst),
            rt::same_bytes(src1),
            rt::same_bytes(src2),
        ) {
            // Return v128 via stack for ARM.
            self.generate_c_call_with_stack_buffer(
                dst.p(),
                ValueKind::Void,
                ValueKind::S128,
                initializer_list::of(&[
                    LiftoffVarState::with_value(ValueKind::S128, src1, 0),
                    LiftoffVarState::with_value(ValueKind::S128, src2, 0),
                ]),
                rt::known(ext_ref)(),
            );
        }
        self.asm.push_register(ValueKind::S128, dst);
    }

    #[inline]
    pub unsafe fn emit_simd_fma_op(&self, emit_fn: rt::MemberFn) {
        let pinned = LiftoffRegList::new();
        let src3 = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let src2 = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let src1 = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let dst_rc = reg_class_for(ValueKind::S128);
        let dst = self.asm.get_unused_register_reg_class(dst_rc, LiftoffRegList::new());
        emit_fn.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8), _>(self.asm.p())(
            emit_fn.adjust(self.asm.p()).raw(),
            rt::same_bytes(dst),
            rt::same_bytes(src1),
            rt::same_bytes(src2),
            rt::same_bytes(src3),
        );
        self.asm.push_register(ValueKind::S128, dst);
    }

    #[inline]
    pub unsafe fn emit_simd_extract_lane_op<const RESULT_KIND: u8, const N: u8>(
        &self,
        fn_: impl Fn(LiftoffRegister, LiftoffRegister, u8) + Copy,
        imm: Ptr<SimdLaneImmediate>,
    ) {
        let lhs = self.asm.pop_to_register(LiftoffRegList::new());
        let dst: LiftoffRegister = if EMIT_SIMD_EXTRACT_LANE_OP_SRC_RC == RegClass::from_raw(N) {
            self.asm.get_unused_register_reg_class_liftoff_register(
                RegClass::from_raw(N),
                initializer_list::of(&[lhs]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(RegClass::from_raw(N), LiftoffRegList::new())
        };
        fn_(dst, lhs, imm.lane);
        self.asm.push_register(ValueKind::from_raw(RESULT_KIND), dst);
    }

    #[inline]
    pub unsafe fn emit_simd_replace_lane_op<const N: u8>(
        &self,
        fn_: impl Fn(LiftoffRegister, LiftoffRegister, LiftoffRegister, u8) + Copy,
        imm: Ptr<SimdLaneImmediate>,
    ) {
        // On backends which need fp pair, src1_rc and result_rc end up being
        // FP_REG_PAIR, which is != FpReg, but we still want to pin src2 when it is
        // FpReg, since it can overlap with those pairs.
        // Does not work for arm
        let src2 = self.asm.pop_to_register(LiftoffRegList::new());
        let src1: LiftoffRegister = if SRC1_RC == RegClass::from_raw(N) || PIN_SRC2 {
            self.asm.pop_to_register(LiftoffRegList::with_regs(src2))
        } else {
            self.asm.pop_to_register(LiftoffRegList::new())
        };
        let dst: LiftoffRegister = if RegClass::from_raw(N) == EMIT_SIMD_REPLACE_LANE_OP_RESULT_RC || PIN_SRC2 {
            self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_SIMD_REPLACE_LANE_OP_RESULT_RC,
                initializer_list::of(&[src1]),
                LiftoffRegList::with_regs(src2),
            )
        } else {
            self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_SIMD_REPLACE_LANE_OP_RESULT_RC,
                initializer_list::of(&[src1]),
                LiftoffRegList::new(),
            )
        };
        fn_(dst, src1, src2, imm.lane);
        self.asm.push_register(ValueKind::S128, dst);
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_assembler_register_converter(
        &self,
        fn_: rt::MemberFn,
        args: Condition,
        args_2: AssemblerRegisterConverter,
        args_3: AssemblerRegisterConverter,
        args_4: AssemblerRegisterConverter,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            self.convert_assembler_arg(args) as i32,
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg(args_2)).to_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg(args_3)).to_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg(args_4)).to_register()),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_assembler_register_converter_2(
        &self,
        fn_: rt::MemberFn,
        args: Condition,
        args_2: AssemblerRegisterConverter,
        args_3: AssemblerRegisterConverter,
        args_4: AssemblerRegisterConverter,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            self.convert_assembler_arg(args) as i32,
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg(args_2)).to_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg(args_3)).to_xmm_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg(args_4)).to_xmm_register()),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_assembler_register_converter_3(
        &self,
        fn_: rt::MemberFn,
        args: Condition,
        args_2: AssemblerRegisterConverter,
        args_3: AssemblerRegisterConverter,
        args_4: AssemblerRegisterConverter,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            self.convert_assembler_arg(args) as i32,
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg(args_2)).to_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg(args_3)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg(args_4)).to_liftoff_register()),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_with_2_args(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_register()),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_i32(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: i32,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, i32), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_register()),
            self.convert_assembler_arg(args_3),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_with_3_args(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: LiftoffRegister,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, u8), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_3)).to_register()),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_with_2_args_2(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_liftoff_register()),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_with_2_args_3(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_xmm_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_xmm_register()),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_with_3_args_2(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: LiftoffRegister,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, u8), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_xmm_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_xmm_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_3)).to_xmm_register()),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_with_2_args_4(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_liftoff_register()),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_i32_2(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: i32,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, i32), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_liftoff_register()),
            self.convert_assembler_arg(args_3),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_i32_3(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: i32,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, isize), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_liftoff_register()),
            self.convert_assembler_arg(args_3) as isize,
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_register(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: Register,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, u8), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_liftoff_register()),
            rt::same_bytes(self.convert_assembler_arg(args_3)),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_with_3_args_3(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: LiftoffRegister,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, u8), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_3)).to_liftoff_register()),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_with_4_args(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: LiftoffRegister,
        args_4: LiftoffRegister,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_3)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_4)).to_liftoff_register()),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_liftoff_register(
        &self,
        fn_: rt::MemberFn,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: LiftoffRegister,
        args_4: LiftoffRegister,
        args_5: i32,
    ) {
        fn_.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8, i32), _>(self.asm.p())(
            fn_.adjust(self.asm.p()).raw(),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_2)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_3)).to_liftoff_register()),
            rt::same_bytes(Ptr::to(&mut self.convert_assembler_arg_liftoff_register(args_4)).to_liftoff_register()),
            self.convert_assembler_arg(args_5),
        );
    }

    #[inline]
    pub unsafe fn convert_assembler_arg_liftoff_register(&self, t: LiftoffRegister) -> AssemblerRegisterConverter {
        AssemblerRegisterConverter { reg: t }
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_emit_fn_with_first_arg(
        &self,
        bound_fn: EmitFnWithFirstArg,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: LiftoffRegister,
    ) {
        self.call_emit_fn_member_assembler_register_converter(
            bound_fn.fn_,
            bound_fn.first_arg,
            self.convert_assembler_arg_liftoff_register(args),
            self.convert_assembler_arg_liftoff_register(args_2),
            self.convert_assembler_arg_liftoff_register(args_3),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_emit_fn_with_first_arg_2(
        &self,
        bound_fn: EmitFnWithFirstArg,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: LiftoffRegister,
    ) {
        self.call_emit_fn_member_assembler_register_converter_2(
            bound_fn.fn_,
            bound_fn.first_arg,
            self.convert_assembler_arg_liftoff_register(args),
            self.convert_assembler_arg_liftoff_register(args_2),
            self.convert_assembler_arg_liftoff_register(args_3),
        );
    }

    #[inline]
    pub unsafe fn call_emit_fn_member_emit_fn_with_first_arg_3(
        &self,
        bound_fn: EmitFnWithFirstArg,
        args: LiftoffRegister,
        args_2: LiftoffRegister,
        args_3: LiftoffRegister,
    ) {
        self.call_emit_fn_member_assembler_register_converter_3(
            bound_fn.fn_,
            bound_fn.first_arg,
            self.convert_assembler_arg_liftoff_register(args),
            self.convert_assembler_arg_liftoff_register(args_2),
            self.convert_assembler_arg_liftoff_register(args_3),
        );
    }

    #[inline]
    pub unsafe fn emit_un_op_i32(&self, fn_: rt::MemberFn) {
        let src_rc = RegClass::GpReg;
        let result_rc = RegClass::GpReg;
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let dst: LiftoffRegister = if src_rc == result_rc {
            self.asm.get_unused_register_reg_class_liftoff_register(
                result_rc,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(result_rc, LiftoffRegList::new())
        };
        self.call_emit_fn_member_with_2_args(fn_, dst, src);
        self.asm.push_register(ValueKind::I32, dst);
    }

    #[inline]
    pub unsafe fn emit_un_op_i64(&self, fn_: rt::MemberFn) {
        let src_rc = RegClass::GpReg;
        let result_rc = RegClass::GpReg;
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let dst: LiftoffRegister = if src_rc == result_rc {
            self.asm.get_unused_register_reg_class_liftoff_register(
                result_rc,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(result_rc, LiftoffRegList::new())
        };
        self.call_emit_fn_member_with_2_args_2(fn_, dst, src);
        self.asm.push_register(ValueKind::I32, dst);
    }
}

impl TypeConversionTrapping {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::CanTrap as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn emit_type_conversion_wasm_int64_to_float32(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst: LiftoffRegister = if SRC_RC_NO_TRAP == DST_RC_NO_TRAP {
            self.asm.get_unused_register_reg_class_liftoff_register(
                DST_RC_NO_TRAP,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(DST_RC_NO_TRAP, LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            let ext_ref = ExternalReference::wasm_int64_to_float32();
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                // TODO(clemensb): Resetting the OolTrapLabel here and then capturing a
                // new one later is problematic as it will result in showing the state
                // of the stack *after* the operation instead of before.
                trap.base.reset();
                // External references for potentially trapping conversions return int.
                let ret_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(dst));
                let mut dst_regs: [LiftoffRegister; 2] = [ret_reg, dst];
                self.generate_c_call_with_stack_buffer(
                    dst_regs.p().cast(),
                    ValueKind::I32,
                    ValueKind::F32,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I64, src, 0)]),
                    ext_ref,
                );
                trap.emplace::<OolTrapLabel, _>(Ptr::to(
                    &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
                ));
                self.asm.emit_cond_jump(
                    Condition::EQUAL,
                    trap.arrow_mut_2().label(),
                    ValueKind::I32,
                    ret_reg.gp(),
                    NO_REG,
                    *trap.arrow_mut_2().frozen(),
                );
            } else {
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::F32,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I64, src, 0)]),
                    ext_ref,
                );
            }
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::F32, dst);
    }

    #[inline]
    pub unsafe fn emit_type_conversion_wasm_uint64_to_float32(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst: LiftoffRegister = if SRC_RC_NO_TRAP == DST_RC_NO_TRAP {
            self.asm.get_unused_register_reg_class_liftoff_register(
                DST_RC_NO_TRAP,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(DST_RC_NO_TRAP, LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            let ext_ref = ExternalReference::wasm_uint64_to_float32();
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                // TODO(clemensb): Resetting the OolTrapLabel here and then capturing a
                // new one later is problematic as it will result in showing the state
                // of the stack *after* the operation instead of before.
                trap.base.reset();
                // External references for potentially trapping conversions return int.
                let ret_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(dst));
                let mut dst_regs: [LiftoffRegister; 2] = [ret_reg, dst];
                self.generate_c_call_with_stack_buffer(
                    dst_regs.p().cast(),
                    ValueKind::I32,
                    ValueKind::F32,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I64, src, 0)]),
                    ext_ref,
                );
                trap.emplace::<OolTrapLabel, _>(Ptr::to(
                    &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
                ));
                self.asm.emit_cond_jump(
                    Condition::EQUAL,
                    trap.arrow_mut_2().label(),
                    ValueKind::I32,
                    ret_reg.gp(),
                    NO_REG,
                    *trap.arrow_mut_2().frozen(),
                );
            } else {
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::F32,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I64, src, 0)]),
                    ext_ref,
                );
            }
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::F32, dst);
    }

    #[inline]
    pub unsafe fn emit_type_conversion_wasm_int64_to_float64(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst: LiftoffRegister = if SRC_RC_NO_TRAP == DST_RC_NO_TRAP {
            self.asm.get_unused_register_reg_class_liftoff_register(
                DST_RC_NO_TRAP,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(DST_RC_NO_TRAP, LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            let ext_ref = ExternalReference::wasm_int64_to_float64();
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                // TODO(clemensb): Resetting the OolTrapLabel here and then capturing a
                // new one later is problematic as it will result in showing the state
                // of the stack *after* the operation instead of before.
                trap.base.reset();
                // External references for potentially trapping conversions return int.
                let ret_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(dst));
                let mut dst_regs: [LiftoffRegister; 2] = [ret_reg, dst];
                self.generate_c_call_with_stack_buffer(
                    dst_regs.p().cast(),
                    ValueKind::I32,
                    ValueKind::F64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I64, src, 0)]),
                    ext_ref,
                );
                trap.emplace::<OolTrapLabel, _>(Ptr::to(
                    &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
                ));
                self.asm.emit_cond_jump(
                    Condition::EQUAL,
                    trap.arrow_mut_2().label(),
                    ValueKind::I32,
                    ret_reg.gp(),
                    NO_REG,
                    *trap.arrow_mut_2().frozen(),
                );
            } else {
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::F64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I64, src, 0)]),
                    ext_ref,
                );
            }
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::F64, dst);
    }

    #[inline]
    pub unsafe fn emit_type_conversion_wasm_uint64_to_float64(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst: LiftoffRegister = if SRC_RC_NO_TRAP == DST_RC_NO_TRAP {
            self.asm.get_unused_register_reg_class_liftoff_register(
                DST_RC_NO_TRAP,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(DST_RC_NO_TRAP, LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            let ext_ref = ExternalReference::wasm_uint64_to_float64();
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                // TODO(clemensb): Resetting the OolTrapLabel here and then capturing a
                // new one later is problematic as it will result in showing the state
                // of the stack *after* the operation instead of before.
                trap.base.reset();
                // External references for potentially trapping conversions return int.
                let ret_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(dst));
                let mut dst_regs: [LiftoffRegister; 2] = [ret_reg, dst];
                self.generate_c_call_with_stack_buffer(
                    dst_regs.p().cast(),
                    ValueKind::I32,
                    ValueKind::F64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I64, src, 0)]),
                    ext_ref,
                );
                trap.emplace::<OolTrapLabel, _>(Ptr::to(
                    &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
                ));
                self.asm.emit_cond_jump(
                    Condition::EQUAL,
                    trap.arrow_mut_2().label(),
                    ValueKind::I32,
                    ret_reg.gp(),
                    NO_REG,
                    *trap.arrow_mut_2().frozen(),
                );
            } else {
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::F64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I64, src, 0)]),
                    ext_ref,
                );
            }
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::F64, dst);
    }

    #[inline]
    pub unsafe fn emit_type_conversion_wasm_float32_to_int64(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst: LiftoffRegister = if SRC_RC == DST_RC {
            self.asm.get_unused_register_reg_class_liftoff_register(
                DST_RC,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(DST_RC, LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(true as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(true as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            let ext_ref = ExternalReference::wasm_float32_to_int64();
            if !matches!(TypeConversionTrapping::from_raw(true as u8), TypeConversionTrapping::NoTrap) {
                // TODO(clemensb): Resetting the OolTrapLabel here and then capturing a
                // new one later is problematic as it will result in showing the state
                // of the stack *after* the operation instead of before.
                trap.base.reset();
                // External references for potentially trapping conversions return int.
                let ret_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(dst));
                let mut dst_regs: [LiftoffRegister; 2] = [ret_reg, dst];
                self.generate_c_call_with_stack_buffer(
                    dst_regs.p().cast(),
                    ValueKind::I32,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F32, src, 0)]),
                    ext_ref,
                );
                trap.emplace::<OolTrapLabel, _>(Ptr::to(
                    &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
                ));
                self.asm.emit_cond_jump(
                    Condition::EQUAL,
                    trap.arrow_mut_2().label(),
                    ValueKind::I32,
                    ret_reg.gp(),
                    NO_REG,
                    *trap.arrow_mut_2().frozen(),
                );
            } else {
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F32, src, 0)]),
                    ext_ref,
                );
            }
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::I64, dst);
    }

    #[inline]
    pub unsafe fn emit_type_conversion_wasm_float32_to_uint64(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst: LiftoffRegister = if SRC_RC == DST_RC {
            self.asm.get_unused_register_reg_class_liftoff_register(
                DST_RC,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(DST_RC, LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(true as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(true as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            let ext_ref = ExternalReference::wasm_float32_to_uint64();
            if !matches!(TypeConversionTrapping::from_raw(true as u8), TypeConversionTrapping::NoTrap) {
                // TODO(clemensb): Resetting the OolTrapLabel here and then capturing a
                // new one later is problematic as it will result in showing the state
                // of the stack *after* the operation instead of before.
                trap.base.reset();
                // External references for potentially trapping conversions return int.
                let ret_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(dst));
                let mut dst_regs: [LiftoffRegister; 2] = [ret_reg, dst];
                self.generate_c_call_with_stack_buffer(
                    dst_regs.p().cast(),
                    ValueKind::I32,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F32, src, 0)]),
                    ext_ref,
                );
                trap.emplace::<OolTrapLabel, _>(Ptr::to(
                    &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
                ));
                self.asm.emit_cond_jump(
                    Condition::EQUAL,
                    trap.arrow_mut_2().label(),
                    ValueKind::I32,
                    ret_reg.gp(),
                    NO_REG,
                    *trap.arrow_mut_2().frozen(),
                );
            } else {
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F32, src, 0)]),
                    ext_ref,
                );
            }
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::I64, dst);
    }

    #[inline]
    pub unsafe fn emit_type_conversion_wasm_float32_to_int64_sat(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst: LiftoffRegister = if SRC_RC == DST_RC {
            self.asm.get_unused_register_reg_class_liftoff_register(
                DST_RC,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(DST_RC, LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            let ext_ref = ExternalReference::wasm_float32_to_int64_sat();
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                // TODO(clemensb): Resetting the OolTrapLabel here and then capturing a
                // new one later is problematic as it will result in showing the state
                // of the stack *after* the operation instead of before.
                trap.base.reset();
                // External references for potentially trapping conversions return int.
                let ret_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(dst));
                let mut dst_regs: [LiftoffRegister; 2] = [ret_reg, dst];
                self.generate_c_call_with_stack_buffer(
                    dst_regs.p().cast(),
                    ValueKind::I32,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F32, src, 0)]),
                    ext_ref,
                );
                trap.emplace::<OolTrapLabel, _>(Ptr::to(
                    &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
                ));
                self.asm.emit_cond_jump(
                    Condition::EQUAL,
                    trap.arrow_mut_2().label(),
                    ValueKind::I32,
                    ret_reg.gp(),
                    NO_REG,
                    *trap.arrow_mut_2().frozen(),
                );
            } else {
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F32, src, 0)]),
                    ext_ref,
                );
            }
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::I64, dst);
    }

    #[inline]
    pub unsafe fn emit_type_conversion_wasm_float32_to_uint64_sat(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst: LiftoffRegister = if SRC_RC == DST_RC {
            self.asm.get_unused_register_reg_class_liftoff_register(
                DST_RC,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(DST_RC, LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            let ext_ref = ExternalReference::wasm_float32_to_uint64_sat();
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                // TODO(clemensb): Resetting the OolTrapLabel here and then capturing a
                // new one later is problematic as it will result in showing the state
                // of the stack *after* the operation instead of before.
                trap.base.reset();
                // External references for potentially trapping conversions return int.
                let ret_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(dst));
                let mut dst_regs: [LiftoffRegister; 2] = [ret_reg, dst];
                self.generate_c_call_with_stack_buffer(
                    dst_regs.p().cast(),
                    ValueKind::I32,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F32, src, 0)]),
                    ext_ref,
                );
                trap.emplace::<OolTrapLabel, _>(Ptr::to(
                    &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
                ));
                self.asm.emit_cond_jump(
                    Condition::EQUAL,
                    trap.arrow_mut_2().label(),
                    ValueKind::I32,
                    ret_reg.gp(),
                    NO_REG,
                    *trap.arrow_mut_2().frozen(),
                );
            } else {
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F32, src, 0)]),
                    ext_ref,
                );
            }
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::I64, dst);
    }

    #[inline]
    pub unsafe fn emit_type_conversion_wasm_float64_to_int64(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst: LiftoffRegister = if SRC_RC == DST_RC {
            self.asm.get_unused_register_reg_class_liftoff_register(
                DST_RC,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(DST_RC, LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(true as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(true as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            let ext_ref = ExternalReference::wasm_float64_to_int64();
            if !matches!(TypeConversionTrapping::from_raw(true as u8), TypeConversionTrapping::NoTrap) {
                // TODO(clemensb): Resetting the OolTrapLabel here and then capturing a
                // new one later is problematic as it will result in showing the state
                // of the stack *after* the operation instead of before.
                trap.base.reset();
                // External references for potentially trapping conversions return int.
                let ret_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(dst));
                let mut dst_regs: [LiftoffRegister; 2] = [ret_reg, dst];
                self.generate_c_call_with_stack_buffer(
                    dst_regs.p().cast(),
                    ValueKind::I32,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F64, src, 0)]),
                    ext_ref,
                );
                trap.emplace::<OolTrapLabel, _>(Ptr::to(
                    &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
                ));
                self.asm.emit_cond_jump(
                    Condition::EQUAL,
                    trap.arrow_mut_2().label(),
                    ValueKind::I32,
                    ret_reg.gp(),
                    NO_REG,
                    *trap.arrow_mut_2().frozen(),
                );
            } else {
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F64, src, 0)]),
                    ext_ref,
                );
            }
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::I64, dst);
    }

    #[inline]
    pub unsafe fn emit_type_conversion_wasm_float64_to_uint64(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst: LiftoffRegister = if SRC_RC == DST_RC {
            self.asm.get_unused_register_reg_class_liftoff_register(
                DST_RC,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(DST_RC, LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(true as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(true as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            let ext_ref = ExternalReference::wasm_float64_to_uint64();
            if !matches!(TypeConversionTrapping::from_raw(true as u8), TypeConversionTrapping::NoTrap) {
                // TODO(clemensb): Resetting the OolTrapLabel here and then capturing a
                // new one later is problematic as it will result in showing the state
                // of the stack *after* the operation instead of before.
                trap.base.reset();
                // External references for potentially trapping conversions return int.
                let ret_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(dst));
                let mut dst_regs: [LiftoffRegister; 2] = [ret_reg, dst];
                self.generate_c_call_with_stack_buffer(
                    dst_regs.p().cast(),
                    ValueKind::I32,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F64, src, 0)]),
                    ext_ref,
                );
                trap.emplace::<OolTrapLabel, _>(Ptr::to(
                    &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
                ));
                self.asm.emit_cond_jump(
                    Condition::EQUAL,
                    trap.arrow_mut_2().label(),
                    ValueKind::I32,
                    ret_reg.gp(),
                    NO_REG,
                    *trap.arrow_mut_2().frozen(),
                );
            } else {
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F64, src, 0)]),
                    ext_ref,
                );
            }
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::I64, dst);
    }

    #[inline]
    pub unsafe fn emit_type_conversion_wasm_float64_to_int64_sat(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst: LiftoffRegister = if SRC_RC == DST_RC {
            self.asm.get_unused_register_reg_class_liftoff_register(
                DST_RC,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(DST_RC, LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            let ext_ref = ExternalReference::wasm_float64_to_int64_sat();
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                // TODO(clemensb): Resetting the OolTrapLabel here and then capturing a
                // new one later is problematic as it will result in showing the state
                // of the stack *after* the operation instead of before.
                trap.base.reset();
                // External references for potentially trapping conversions return int.
                let ret_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(dst));
                let mut dst_regs: [LiftoffRegister; 2] = [ret_reg, dst];
                self.generate_c_call_with_stack_buffer(
                    dst_regs.p().cast(),
                    ValueKind::I32,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F64, src, 0)]),
                    ext_ref,
                );
                trap.emplace::<OolTrapLabel, _>(Ptr::to(
                    &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
                ));
                self.asm.emit_cond_jump(
                    Condition::EQUAL,
                    trap.arrow_mut_2().label(),
                    ValueKind::I32,
                    ret_reg.gp(),
                    NO_REG,
                    *trap.arrow_mut_2().frozen(),
                );
            } else {
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F64, src, 0)]),
                    ext_ref,
                );
            }
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::I64, dst);
    }

    #[inline]
    pub unsafe fn emit_type_conversion_wasm_float64_to_uint64_sat(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let mut dst: LiftoffRegister = if SRC_RC == DST_RC {
            self.asm.get_unused_register_reg_class_liftoff_register(
                DST_RC,
                initializer_list::of(&[src]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(DST_RC, LiftoffRegList::new())
        };
        let trap = optional_3::<OolTrapLabel>::new();
        if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
            trap.emplace::<OolTrapLabel, _>(Ptr::to(
                &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
            ));
        }
        let emitted = self.asm.emit_type_conversion(
            opcode,
            dst,
            src,
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                trap.arrow_mut_2().label()
            } else {
                Ptr::null()
            },
        );
        if !emitted {
            let ext_ref = ExternalReference::wasm_float64_to_uint64_sat();
            if !matches!(TypeConversionTrapping::from_raw(false as u8), TypeConversionTrapping::NoTrap) {
                // TODO(clemensb): Resetting the OolTrapLabel here and then capturing a
                // new one later is problematic as it will result in showing the state
                // of the stack *after* the operation instead of before.
                trap.base.reset();
                // External references for potentially trapping conversions return int.
                let ret_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(dst));
                let mut dst_regs: [LiftoffRegister; 2] = [ret_reg, dst];
                self.generate_c_call_with_stack_buffer(
                    dst_regs.p().cast(),
                    ValueKind::I32,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F64, src, 0)]),
                    ext_ref,
                );
                trap.emplace::<OolTrapLabel, _>(Ptr::to(
                    &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFloatUnrepresentable),
                ));
                self.asm.emit_cond_jump(
                    Condition::EQUAL,
                    trap.arrow_mut_2().label(),
                    ValueKind::I32,
                    ret_reg.gp(),
                    NO_REG,
                    *trap.arrow_mut_2().frozen(),
                );
            } else {
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::I64,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F64, src, 0)]),
                    ext_ref,
                );
            }
        }
        trap.base.reset();
        self.asm.push_register(ValueKind::I64, dst);
    }
}

pub const SRC_RC: RegClass = RegClass::FpReg;

pub const SRC_RC_NO_TRAP: RegClass = RegClass::GpReg;

pub const DST_RC_NO_TRAP: RegClass = RegClass::FpReg;

pub const DST_RC: RegClass = RegClass::GpReg;

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn emit_is_null(&self, opcode: WasmOpcode, type_: ValueType) {
        let pinned = LiftoffRegList::new();
        let ref_ = pinned.set_liftoff_register(self.asm.pop_to_register(LiftoffRegList::new()));
        let null = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned);
        self.load_null_value_for_compare(null.gp(), pinned, type_);
        // Prefer to overwrite one of the input registers with the result
        // of the comparison.
        let dst = self.asm.get_unused_register_reg_class_liftoff_register(
            RegClass::GpReg,
            initializer_list::of(&[ref_, null]),
            LiftoffRegList::new(),
        );
        // As the value in the {null} register is only the tagged pointer part,
        // we may only compare 32 bits, not the full pointer size.
        self.asm.emit_i32_set_cond(
            if opcode == EXPR_REF_IS_NULL { Condition::EQUAL } else { Condition::NOT_EQUAL },
            dst.gp(),
            ref_.gp(),
            null.gp(),
        );
        self.asm.push_register(ValueKind::I32, dst);
    }

    #[inline]
    pub unsafe fn un_op(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
        value: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        match opcode {
            EXPR_I32_CLZ => {
                self.emit_un_op_i32(rt::MemberFn::new(
                    LiftoffAssembler::emit_i32_clz_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                ));
            }
            EXPR_I32_CTZ => {
                self.emit_un_op_i32(rt::MemberFn::new(
                    LiftoffAssembler::emit_i32_ctz_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                ));
            }
            EXPR_F32_ABS => {
                self.emit_un_op_void_member::<{ ValueKind::F32 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32_abs_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                ));
            }
            EXPR_F32_NEG => {
                self.emit_un_op_void_member::<{ ValueKind::F32 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32_neg_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                ));
            }
            EXPR_F32_CEIL => {
                self.emit_float_un_op_with_c_fallback::<{ ValueKind::F32 as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32_ceil_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f32_ceil),
                );
            }
            EXPR_F32_FLOOR => {
                self.emit_float_un_op_with_c_fallback::<{ ValueKind::F32 as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32_floor_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f32_floor),
                );
            }
            EXPR_F32_TRUNC => {
                self.emit_float_un_op_with_c_fallback::<{ ValueKind::F32 as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32_trunc_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f32_trunc),
                );
            }
            EXPR_F32_NEAREST_INT => {
                self.emit_float_un_op_with_c_fallback::<{ ValueKind::F32 as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32_nearest_int_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f32_nearest_int),
                );
            }
            EXPR_F32_SQRT => {
                self.emit_un_op_void_member::<{ ValueKind::F32 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32_sqrt_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                ));
            }
            EXPR_F64_ABS => {
                self.emit_un_op_void_member::<{ ValueKind::F64 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64_abs_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                ));
            }
            EXPR_F64_NEG => {
                self.emit_un_op_void_member::<{ ValueKind::F64 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64_neg_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                ));
            }
            EXPR_F64_CEIL => {
                self.emit_float_un_op_with_c_fallback::<{ ValueKind::F64 as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64_ceil_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f64_ceil),
                );
            }
            EXPR_F64_FLOOR => {
                self.emit_float_un_op_with_c_fallback::<{ ValueKind::F64 as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64_floor_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f64_floor),
                );
            }
            EXPR_F64_TRUNC => {
                self.emit_float_un_op_with_c_fallback::<{ ValueKind::F64 as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64_trunc_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f64_trunc),
                );
            }
            EXPR_F64_NEAREST_INT => {
                self.emit_float_un_op_with_c_fallback::<{ ValueKind::F64 as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64_nearest_int_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f64_nearest_int),
                );
            }
            EXPR_F64_SQRT => {
                self.emit_un_op_void_member::<{ ValueKind::F64 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64_sqrt_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                ));
            }
            EXPR_I32_CONVERT_I64 => {
                self.emit_type_conversion::<{ ValueKind::I32 as u8 }, { SRC_RC_NO_TRAP as u8 }, { DST_RC as u8 }, false>(decoder, EXPR_I32_CONVERT_I64);
            }
            EXPR_I32_S_CONVERT_F32 => {
                self.emit_type_conversion::<{ ValueKind::I32 as u8 }, { SRC_RC as u8 }, { DST_RC as u8 }, true>(
                    decoder,
                    EXPR_I32_S_CONVERT_F32,
                );
            }
            EXPR_I32_U_CONVERT_F32 => {
                self.emit_type_conversion::<{ ValueKind::I32 as u8 }, { SRC_RC as u8 }, { DST_RC as u8 }, true>(
                    decoder,
                    EXPR_I32_U_CONVERT_F32,
                );
            }
            EXPR_I32_S_CONVERT_F64 => {
                self.emit_type_conversion::<{ ValueKind::I32 as u8 }, { SRC_RC as u8 }, { DST_RC as u8 }, true>(
                    decoder,
                    EXPR_I32_S_CONVERT_F64,
                );
            }
            EXPR_I32_U_CONVERT_F64 => {
                self.emit_type_conversion::<{ ValueKind::I32 as u8 }, { SRC_RC as u8 }, { DST_RC as u8 }, true>(
                    decoder,
                    EXPR_I32_U_CONVERT_F64,
                );
            }
            EXPR_I32_REINTERPRET_F32 => {
                self.emit_type_conversion::<{ ValueKind::I32 as u8 }, { SRC_RC as u8 }, { DST_RC as u8 }, false>(
                    decoder,
                    EXPR_I32_REINTERPRET_F32,
                );
            }
            EXPR_I64_S_CONVERT_I32 => {
                self.emit_type_conversion::<{ ValueKind::I64 as u8 }, { SRC_RC_NO_TRAP as u8 }, { DST_RC as u8 }, false>(decoder, EXPR_I64_S_CONVERT_I32);
            }
            EXPR_I64_U_CONVERT_I32 => {
                self.emit_type_conversion::<{ ValueKind::I64 as u8 }, { SRC_RC_NO_TRAP as u8 }, { DST_RC as u8 }, false>(decoder, EXPR_I64_U_CONVERT_I32);
            }
            EXPR_I64_S_CONVERT_F32 => {
                self.emit_type_conversion_wasm_float32_to_int64(decoder, EXPR_I64_S_CONVERT_F32);
            }
            EXPR_I64_U_CONVERT_F32 => {
                self.emit_type_conversion_wasm_float32_to_uint64(decoder, EXPR_I64_U_CONVERT_F32);
            }
            EXPR_I64_S_CONVERT_F64 => {
                self.emit_type_conversion_wasm_float64_to_int64(decoder, EXPR_I64_S_CONVERT_F64);
            }
            EXPR_I64_U_CONVERT_F64 => {
                self.emit_type_conversion_wasm_float64_to_uint64(decoder, EXPR_I64_U_CONVERT_F64);
            }
            EXPR_I64_REINTERPRET_F64 => {
                self.emit_type_conversion::<{ ValueKind::I64 as u8 }, { SRC_RC as u8 }, { DST_RC as u8 }, false>(
                    decoder,
                    EXPR_I64_REINTERPRET_F64,
                );
            }
            EXPR_F32_S_CONVERT_I32 => {
                self.emit_type_conversion::<{ ValueKind::F32 as u8 }, { SRC_RC_NO_TRAP as u8 }, { DST_RC_NO_TRAP as u8 }, false>(decoder, EXPR_F32_S_CONVERT_I32);
            }
            EXPR_F32_U_CONVERT_I32 => {
                self.emit_type_conversion::<{ ValueKind::F32 as u8 }, { SRC_RC_NO_TRAP as u8 }, { DST_RC_NO_TRAP as u8 }, false>(decoder, EXPR_F32_U_CONVERT_I32);
            }
            EXPR_F32_S_CONVERT_I64 => {
                self.emit_type_conversion_wasm_int64_to_float32(decoder, EXPR_F32_S_CONVERT_I64);
            }
            EXPR_F32_U_CONVERT_I64 => {
                self.emit_type_conversion_wasm_uint64_to_float32(decoder, EXPR_F32_U_CONVERT_I64);
            }
            EXPR_F32_CONVERT_F64 => {
                self.emit_type_conversion::<{ ValueKind::F32 as u8 }, { SRC_RC as u8 }, { DST_RC_NO_TRAP as u8 }, false>(decoder, EXPR_F32_CONVERT_F64);
            }
            EXPR_F32_REINTERPRET_I32 => {
                self.emit_type_conversion::<{ ValueKind::F32 as u8 }, { SRC_RC_NO_TRAP as u8 }, { DST_RC_NO_TRAP as u8 }, false>(decoder, EXPR_F32_REINTERPRET_I32);
            }
            EXPR_F64_S_CONVERT_I32 => {
                self.emit_type_conversion::<{ ValueKind::F64 as u8 }, { SRC_RC_NO_TRAP as u8 }, { DST_RC_NO_TRAP as u8 }, false>(decoder, EXPR_F64_S_CONVERT_I32);
            }
            EXPR_F64_U_CONVERT_I32 => {
                self.emit_type_conversion::<{ ValueKind::F64 as u8 }, { SRC_RC_NO_TRAP as u8 }, { DST_RC_NO_TRAP as u8 }, false>(decoder, EXPR_F64_U_CONVERT_I32);
            }
            EXPR_F64_S_CONVERT_I64 => {
                self.emit_type_conversion_wasm_int64_to_float64(decoder, EXPR_F64_S_CONVERT_I64);
            }
            EXPR_F64_U_CONVERT_I64 => {
                self.emit_type_conversion_wasm_uint64_to_float64(decoder, EXPR_F64_U_CONVERT_I64);
            }
            EXPR_F64_CONVERT_F32 => {
                self.emit_type_conversion::<{ ValueKind::F64 as u8 }, { SRC_RC as u8 }, { DST_RC_NO_TRAP as u8 }, false>(decoder, EXPR_F64_CONVERT_F32);
            }
            EXPR_F64_REINTERPRET_I64 => {
                self.emit_type_conversion::<{ ValueKind::F64 as u8 }, { SRC_RC_NO_TRAP as u8 }, { DST_RC_NO_TRAP as u8 }, false>(decoder, EXPR_F64_REINTERPRET_I64);
            }
            EXPR_I32_S_EXTEND_I8 => {
                self.emit_un_op_i32(rt::MemberFn::new(
                    LiftoffAssembler::emit_i32_signextend_i8_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                ));
            }
            EXPR_I32_S_EXTEND_I16 => {
                self.emit_un_op_i32(rt::MemberFn::new(
                    LiftoffAssembler::emit_i32_signextend_i16_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                ));
            }
            EXPR_I64_S_EXTEND_I8 => {
                self.emit_un_op::<{ ValueKind::I64 as u8 }, { RegClass::GpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_signextend_i8_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I64_S_EXTEND_I16 => {
                self.emit_un_op::<{ ValueKind::I64 as u8 }, { RegClass::GpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_signextend_i16_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I64_S_EXTEND_I32 => {
                self.emit_un_op::<{ ValueKind::I64 as u8 }, { RegClass::GpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_signextend_i32_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I64_CLZ => {
                self.emit_un_op::<{ ValueKind::I64 as u8 }, { RegClass::GpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(LiftoffAssembler::emit_i64_clz_plain as unsafe fn(*mut LiftoffAssembler, u8, u8)),
                );
            }
            EXPR_I64_CTZ => {
                self.emit_un_op::<{ ValueKind::I64 as u8 }, { RegClass::GpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(LiftoffAssembler::emit_i64_ctz_plain as unsafe fn(*mut LiftoffAssembler, u8, u8)),
                );
            }
            EXPR_I32_S_CONVERT_SAT_F32 => {
                self.emit_type_conversion::<{ ValueKind::I32 as u8 }, { SRC_RC as u8 }, { DST_RC as u8 }, false>(
                    decoder,
                    EXPR_I32_S_CONVERT_SAT_F32,
                );
            }
            EXPR_I32_U_CONVERT_SAT_F32 => {
                self.emit_type_conversion::<{ ValueKind::I32 as u8 }, { SRC_RC as u8 }, { DST_RC as u8 }, false>(
                    decoder,
                    EXPR_I32_U_CONVERT_SAT_F32,
                );
            }
            EXPR_I32_S_CONVERT_SAT_F64 => {
                self.emit_type_conversion::<{ ValueKind::I32 as u8 }, { SRC_RC as u8 }, { DST_RC as u8 }, false>(
                    decoder,
                    EXPR_I32_S_CONVERT_SAT_F64,
                );
            }
            EXPR_I32_U_CONVERT_SAT_F64 => {
                self.emit_type_conversion::<{ ValueKind::I32 as u8 }, { SRC_RC as u8 }, { DST_RC as u8 }, false>(
                    decoder,
                    EXPR_I32_U_CONVERT_SAT_F64,
                );
            }
            EXPR_I64_S_CONVERT_SAT_F32 => {
                self.emit_type_conversion_wasm_float32_to_int64_sat(decoder, EXPR_I64_S_CONVERT_SAT_F32);
            }
            EXPR_I64_U_CONVERT_SAT_F32 => {
                self.emit_type_conversion_wasm_float32_to_uint64_sat(decoder, EXPR_I64_U_CONVERT_SAT_F32);
            }
            EXPR_I64_S_CONVERT_SAT_F64 => {
                self.emit_type_conversion_wasm_float64_to_int64_sat(decoder, EXPR_I64_S_CONVERT_SAT_F64);
            }
            EXPR_I64_U_CONVERT_SAT_F64 => {
                self.emit_type_conversion_wasm_float64_to_uint64_sat(decoder, EXPR_I64_U_CONVERT_SAT_F64);
            }
            EXPR_I32_EQZ => 'switch: {
                rt::dcheck!(Decoder::lookahead(&*decoder, 0, EXPR_I32_EQZ as u8));
                if (Decoder::lookahead(&*decoder, 1, EXPR_BR_IF as u8)
                    || Decoder::lookahead(&*decoder, 1, EXPR_IF as u8))
                    && matches!(self.for_debugging, ForDebugging::NotForDebugging)
                {
                    rt::dcheck!(!self.has_outstanding_op());
                    self.m().outstanding_op = EXPR_I32_EQZ;
                    break 'switch;
                }
                self.emit_un_op_i32(rt::MemberFn::new(
                    LiftoffAssembler::emit_i32_eqz_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                ));
                return;
            }
            EXPR_I64_EQZ => {
                self.emit_un_op_i64(rt::MemberFn::new(
                    LiftoffAssembler::emit_i64_eqz_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                ));
            }
            EXPR_I32_POPCNT => {
                self.emit_un_op_void_closure::<{ ValueKind::I32 as u8 }, { RegClass::GpReg as u8 }>(
                    move |dst: LiftoffRegister, src: LiftoffRegister| {
                        if self.asm.emit_i32_popcnt(dst.gp(), src.gp()) {
                            return;
                        }
                        let result = self.generate_c_call(
                            ValueKind::I32,
                            initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I32, src, 0)]),
                            ExternalReference::wasm_word32_popcnt(),
                        );
                        if !result.eq(dst) {
                            self.asm.move_(dst.gp(), result.gp(), ValueKind::I32);
                        }
                    },
                );
            }
            EXPR_I64_POPCNT => {
                self.emit_un_op_void_closure::<{ ValueKind::I64 as u8 }, { RegClass::GpReg as u8 }>(
                    move |dst: LiftoffRegister, src: LiftoffRegister| {
                        if self.asm.emit_i64_popcnt(dst, src) {
                            return;
                        }
                        // The c function returns i32. We will zero-extend later.
                        let result = self.generate_c_call(
                            ValueKind::I32,
                            initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I64, src, 0)]),
                            ExternalReference::wasm_word64_popcnt(),
                        );
                        // Now zero-extend the result to i64.
                        self.asm.emit_type_conversion(EXPR_I64_U_CONVERT_I32, dst, result, Ptr::null());
                    },
                );
            }
            // We abuse ref.as_non_null, which isn't otherwise used in this switch, as
            // a sentinel for the negation of ref.is_null.
            EXPR_REF_IS_NULL | EXPR_REF_AS_NON_NULL => {
                self.emit_is_null(opcode, value.type_);
            }
            EXPR_ANY_CONVERT_EXTERN => {
                let input_state = *self.asm.cache_state_mut().stack_state.back_mut();
                let is_shared = value.type_.is_shared();
                {
                    let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
                    let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
                    self.call_builtin(
                        if *is_shared.to_ref() {
                            builtin::WasmAnyConvertExternShared
                        } else {
                            builtin::WasmAnyConvertExtern
                        },
                        ({
                            FixedSizeSignature0::returns(t.p(), ValueKind::RefNull);
                            t.params_with_param_type_2(t_2.p(), ValueKind::RefNull);
                            t_2.p()
                        })
                        .cast(),
                        initializer_list::of(&[input_state]),
                        decoder.position(),
                    );
                }
                self.asm.drop_values(1);
                self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
                self.asm.push_register(ValueKind::Ref, LiftoffRegister::new(RETURN_REGISTER0));
            }
            EXPR_EXTERN_CONVERT_ANY => {
                let input_state = *self.asm.cache_state_mut().stack_state.back_mut();
                {
                    let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
                    let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
                    self.call_builtin(
                        builtin::WasmExternConvertAny,
                        ({
                            FixedSizeSignature0::returns(t.p(), ValueKind::RefNull);
                            t.params_with_param_type_2(t_2.p(), ValueKind::RefNull);
                            t_2.p()
                        })
                        .cast(),
                        initializer_list::of(&[input_state]),
                        decoder.position(),
                    );
                }
                self.asm.drop_values(1);
                self.asm.push_register(ValueKind::Ref, LiftoffRegister::new(RETURN_REGISTER0));
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn emit_bin_op_imm_i32(&self, fn_: rt::MemberFn, fn_imm: rt::MemberFn) {
        let rhs_slot = *self.asm.cache_state_mut().stack_state.back_mut();
        // Check if the RHS is an immediate.
        if rhs_slot.is_const() {
            self.asm.cache_state_mut().stack_state.pop_back(1);
            let imm = rhs_slot.i32_const();
            let lhs = self.asm.pop_to_register(LiftoffRegList::new());
            // Either reuse {lhs} for {dst}, or choose a register (pair) which does
            // not overlap, for easier code generation.
            let pinned = LiftoffRegList::with_regs(lhs);
            let dst: LiftoffRegister = if EMIT_BIN_OP_IMM_SRC_RC == RESULT_RC {
                self.asm.get_unused_register_reg_class_liftoff_register(RESULT_RC, initializer_list::of(&[lhs]), pinned)
            } else {
                self.asm.get_unused_register_reg_class(RESULT_RC, pinned)
            };
            self.call_emit_fn_member_i32(fn_imm, dst, lhs, imm);
            self.asm.push_register(ValueKind::I32, dst);
        } else {
            // The RHS was not an immediate.
            self.emit_bin_op_i32(fn_);
        }
    }

    #[inline]
    pub unsafe fn emit_bin_op_imm_i64_closure(
        &self,
        fn_: impl Fn(LiftoffRegister, LiftoffRegister, LiftoffRegister) + Copy,
        fn_imm: rt::MemberFn,
    ) {
        let rhs_slot = *self.asm.cache_state_mut().stack_state.back_mut();
        // Check if the RHS is an immediate.
        if rhs_slot.is_const() {
            self.asm.cache_state_mut().stack_state.pop_back(1);
            let imm = rhs_slot.i32_const();
            let lhs = self.asm.pop_to_register(LiftoffRegList::new());
            // Either reuse {lhs} for {dst}, or choose a register (pair) which does
            // not overlap, for easier code generation.
            let pinned = LiftoffRegList::with_regs(lhs);
            let dst: LiftoffRegister = if EMIT_BIN_OP_IMM_SRC_RC == RESULT_RC {
                self.asm.get_unused_register_reg_class_liftoff_register(RESULT_RC, initializer_list::of(&[lhs]), pinned)
            } else {
                self.asm.get_unused_register_reg_class(RESULT_RC, pinned)
            };
            self.call_emit_fn_member_i32_2(fn_imm, dst, lhs, imm);
            self.asm.push_register(ValueKind::I64, dst);
        } else {
            // The RHS was not an immediate.
            self.emit_bin_op_closure::<{ ValueKind::I64 as u8 }>(fn_);
        }
    }

    #[inline]
    pub unsafe fn emit_bin_op_imm_i64_member(&self, fn_: rt::MemberFn, fn_imm: rt::MemberFn) {
        let rhs_slot = *self.asm.cache_state_mut().stack_state.back_mut();
        // Check if the RHS is an immediate.
        if rhs_slot.is_const() {
            self.asm.cache_state_mut().stack_state.pop_back(1);
            let imm = rhs_slot.i32_const();
            let lhs = self.asm.pop_to_register(LiftoffRegList::new());
            // Either reuse {lhs} for {dst}, or choose a register (pair) which does
            // not overlap, for easier code generation.
            let pinned = LiftoffRegList::with_regs(lhs);
            let dst: LiftoffRegister = if EMIT_BIN_OP_IMM_SRC_RC == RESULT_RC {
                self.asm.get_unused_register_reg_class_liftoff_register(RESULT_RC, initializer_list::of(&[lhs]), pinned)
            } else {
                self.asm.get_unused_register_reg_class(RESULT_RC, pinned)
            };
            self.call_emit_fn_member_i32_2(fn_imm, dst, lhs, imm);
            self.asm.push_register(ValueKind::I64, dst);
        } else {
            // The RHS was not an immediate.
            self.emit_bin_op::<{ ValueKind::I64 as u8 }, { EMIT_BIN_OP_SRC_RC_NO_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS as u8 }>(fn_);
        }
    }

    #[inline]
    pub unsafe fn emit_bin_op_imm_i64_member_2(&self, fn_: rt::MemberFn, fn_imm: rt::MemberFn) {
        let rhs_slot = *self.asm.cache_state_mut().stack_state.back_mut();
        // Check if the RHS is an immediate.
        if rhs_slot.is_const() {
            self.asm.cache_state_mut().stack_state.pop_back(1);
            let imm = rhs_slot.i32_const();
            let lhs = self.asm.pop_to_register(LiftoffRegList::new());
            // Either reuse {lhs} for {dst}, or choose a register (pair) which does
            // not overlap, for easier code generation.
            let pinned = LiftoffRegList::with_regs(lhs);
            let dst: LiftoffRegister = if EMIT_BIN_OP_IMM_SRC_RC == RESULT_RC {
                self.asm.get_unused_register_reg_class_liftoff_register(RESULT_RC, initializer_list::of(&[lhs]), pinned)
            } else {
                self.asm.get_unused_register_reg_class(RESULT_RC, pinned)
            };
            self.call_emit_fn_member_i32_3(fn_imm, dst, lhs, imm);
            self.asm.push_register(ValueKind::I64, dst);
        } else {
            // The RHS was not an immediate.
            self.emit_bin_op::<{ ValueKind::I64 as u8 }, { EMIT_BIN_OP_SRC_RC_NO_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS as u8 }>(fn_);
        }
    }
}

pub const EMIT_BIN_OP_IMM_SRC_RC: RegClass = RegClass::GpReg;

pub const RESULT_RC: RegClass = RegClass::GpReg;

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn emit_bin_op_i32(&self, fn_: rt::MemberFn) {
        let rhs = self.asm.pop_to_register(LiftoffRegList::new());
        let lhs = self.asm.pop_to_register(LiftoffRegList::with_regs(rhs));
        let dst: LiftoffRegister = if EMIT_BIN_OP_SRC_RC_NO_SWAP_LHS_RHS == EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS {
            self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS,
                initializer_list::of(&[lhs, rhs]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS, LiftoffRegList::new())
        };
        self.call_emit_fn_member_with_3_args(fn_, dst, lhs, rhs);
        self.asm.push_register(ValueKind::I32, dst);
    }

    #[inline]
    pub unsafe fn emit_bin_op_i64(&self, fn_: EmitFnWithFirstArg) {
        let rhs = self.asm.pop_to_register(LiftoffRegList::new());
        let lhs = self.asm.pop_to_register(LiftoffRegList::with_regs(rhs));
        let dst: LiftoffRegister = if EMIT_BIN_OP_SRC_RC_NO_SWAP_LHS_RHS == EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS {
            self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS,
                initializer_list::of(&[lhs, rhs]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS, LiftoffRegList::new())
        };
        self.call_emit_fn_member_emit_fn_with_first_arg_3(fn_, dst, lhs, rhs);
        self.asm.push_register(ValueKind::I32, dst);
    }

    #[inline]
    pub unsafe fn emit_bin_op_s128(&self, fn_: rt::MemberFn) {
        let mut rhs = self.asm.pop_to_register(LiftoffRegList::new());
        let mut lhs = self.asm.pop_to_register(LiftoffRegList::with_regs(rhs));
        let dst: LiftoffRegister = if EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS == EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS {
            self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS,
                initializer_list::of(&[lhs, rhs]),
                LiftoffRegList::new(),
            )
        } else {
            self.asm.get_unused_register_reg_class(EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS, LiftoffRegList::new())
        };
        swap_mut(lhs.p(), rhs.p());
        self.call_emit_fn_member_with_3_args_3(fn_, dst, lhs, rhs);
        self.asm.push_register(ValueKind::S128, dst);
    }
}

pub const EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS: RegClass = RegClass::FpReg;

pub const EMIT_BIN_OP_SRC_RC_NO_SWAP_LHS_RHS: RegClass = RegClass::GpReg;

pub const EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS: RegClass = RegClass::FpReg;

pub const EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS: RegClass = RegClass::GpReg;

impl LiftoffCompiler {
    /// We do not use emit_bin_op for Swizzle because in the no-avx case, we have the
    /// additional constraint that dst does not alias the mask.
    #[inline]
    pub unsafe fn emit_i8x16_swizzle(&self, relaxed: bool) {
        let mask = self.asm.pop_to_register(LiftoffRegList::new());
        let src = self.asm.pop_to_register(LiftoffRegList::with_regs(mask));
        let dst: LiftoffRegister = if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_I8X16_SWIZZLE_RESULT_RC,
                initializer_list::of(&[src, mask]),
                LiftoffRegList::new(),
            )
        } else if src.eq(mask) {
            self.asm.get_unused_register_reg_class(EMIT_I8X16_SWIZZLE_RESULT_RC, LiftoffRegList::with_regs(mask))
        } else {
            self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_I8X16_SWIZZLE_RESULT_RC,
                initializer_list::of(&[src]),
                LiftoffRegList::with_regs(mask),
            )
        };
        if relaxed {
            self.asm.emit_i8x16_relaxed_swizzle(dst, src, mask);
        } else {
            self.asm.emit_i8x16_swizzle(dst, src, mask);
        }
        self.asm.push_register(ValueKind::S128, dst);
    }
}

pub const EMIT_I8X16_SWIZZLE_RESULT_RC: RegClass = RegClass::FpReg;

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn emit_bit_rotation_c_call_wasm_word32_rol(&self) {
        self.emit_bin_op_closure::<{ ValueKind::I32 as u8 }>(
            move |dst: LiftoffRegister, input: LiftoffRegister, mut shift: LiftoffRegister| {
                // The shift is always passed as 32-bit value.
                if needs_gp_reg_pair(ValueKind::I32) {
                    shift = shift.low();
                }
                let result = self.generate_c_call(
                    ValueKind::I32,
                    initializer_list::of(&[
                        LiftoffVarState::with_value(ValueKind::I32, input, 0),
                        LiftoffVarState::with_value(ValueKind::I32, shift, 0),
                    ]),
                    ExternalReference::wasm_word32_rol(),
                );
                if !dst.eq(result) {
                    self.asm.move_liftoff_register(dst, result, ValueKind::I32);
                }
            },
        );
    }

    #[inline]
    pub unsafe fn emit_bit_rotation_c_call_wasm_word32_ror(&self) {
        self.emit_bin_op_closure::<{ ValueKind::I32 as u8 }>(
            move |dst: LiftoffRegister, input: LiftoffRegister, mut shift: LiftoffRegister| {
                // The shift is always passed as 32-bit value.
                if needs_gp_reg_pair(ValueKind::I32) {
                    shift = shift.low();
                }
                let result = self.generate_c_call(
                    ValueKind::I32,
                    initializer_list::of(&[
                        LiftoffVarState::with_value(ValueKind::I32, input, 0),
                        LiftoffVarState::with_value(ValueKind::I32, shift, 0),
                    ]),
                    ExternalReference::wasm_word32_ror(),
                );
                if !dst.eq(result) {
                    self.asm.move_liftoff_register(dst, result, ValueKind::I32);
                }
            },
        );
    }

    #[inline]
    pub unsafe fn emit_i64_shift(&self, fn_: rt::MemberFn, fn_imm: rt::MemberFn) {
        self.emit_bin_op_imm_i64_closure(
            move |dst: LiftoffRegister, src: LiftoffRegister, amount: LiftoffRegister| {
                self.call_emit_fn_member_register(
                    fn_,
                    dst,
                    src,
                    if amount.is_gp_pair() { amount.low_gp() } else { amount.gp() },
                );
            },
            fn_imm,
        );
    }

    #[inline]
    pub unsafe fn bin_op(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
        lhs: Ptr<ValueBaseNoValidationTag>,
        rhs: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        match opcode {
            EXPR_I32_ADD => {
                self.emit_bin_op_imm_i32(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_add_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_addi_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I32_SUB => {
                self.emit_bin_op_imm_i32(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_sub_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_subi_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I32_MUL => {
                self.emit_bin_op_i32(rt::MemberFn::new(
                    LiftoffAssembler::emit_i32_mul_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I32_AND => {
                self.emit_bin_op_imm_i32(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_and_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_andi_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I32_IOR => {
                self.emit_bin_op_imm_i32(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_or_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_ori_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I32_XOR => {
                self.emit_bin_op_imm_i32(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_xor_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_xori_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I32_EQ => {
                self.emit_i32_cmp_op::<{ EXPR_I32_EQ }>(decoder);
            }
            EXPR_I32_NE => {
                self.emit_i32_cmp_op::<{ EXPR_I32_NE }>(decoder);
            }
            EXPR_I32_LT_S => {
                self.emit_i32_cmp_op::<{ EXPR_I32_LT_S }>(decoder);
            }
            EXPR_I32_LT_U => {
                self.emit_i32_cmp_op::<{ EXPR_I32_LT_U }>(decoder);
            }
            EXPR_I32_GT_S => {
                self.emit_i32_cmp_op::<{ EXPR_I32_GT_S }>(decoder);
            }
            EXPR_I32_GT_U => {
                self.emit_i32_cmp_op::<{ EXPR_I32_GT_U }>(decoder);
            }
            EXPR_I32_LE_S => {
                self.emit_i32_cmp_op::<{ EXPR_I32_LE_S }>(decoder);
            }
            EXPR_I32_LE_U => {
                self.emit_i32_cmp_op::<{ EXPR_I32_LE_U }>(decoder);
            }
            EXPR_I32_GE_S => {
                self.emit_i32_cmp_op::<{ EXPR_I32_GE_S }>(decoder);
            }
            EXPR_I32_GE_U => {
                self.emit_i32_cmp_op::<{ EXPR_I32_GE_U }>(decoder);
            }
            EXPR_I64_ADD => {
                self.emit_bin_op_imm_i64_member_2(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_add_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_addi_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, isize),
                    ),
                );
            }
            EXPR_I64_SUB => {
                self.emit_bin_op::<{ ValueKind::I64 as u8 }, { EMIT_BIN_OP_SRC_RC_NO_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64_sub_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64_MUL => {
                self.emit_bin_op::<{ ValueKind::I64 as u8 }, { EMIT_BIN_OP_SRC_RC_NO_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_NO_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64_mul_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64_AND => {
                self.emit_bin_op_imm_i64_member(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_and_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_andi_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I64_IOR => {
                self.emit_bin_op_imm_i64_member(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_or_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_ori_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I64_XOR => {
                self.emit_bin_op_imm_i64_member(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_xor_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_xori_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I64_EQ => {
                self.emit_bin_op_i64(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::EQUAL,
                ));
            }
            EXPR_I64_NE => {
                self.emit_bin_op_i64(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::NOT_EQUAL,
                ));
            }
            EXPR_I64_LT_S => {
                self.emit_bin_op_i64(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::LESS_THAN,
                ));
            }
            EXPR_I64_LT_U => {
                self.emit_bin_op_i64(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::UNSIGNED_LESS_THAN,
                ));
            }
            EXPR_I64_GT_S => {
                self.emit_bin_op_i64(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::GREATER_THAN,
                ));
            }
            EXPR_I64_GT_U => {
                self.emit_bin_op_i64(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::UNSIGNED_GREATER_THAN,
                ));
            }
            EXPR_I64_LE_S => {
                self.emit_bin_op_i64(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::LESS_THAN_EQUAL,
                ));
            }
            EXPR_I64_LE_U => {
                self.emit_bin_op_i64(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::UNSIGNED_LESS_THAN_EQUAL,
                ));
            }
            EXPR_I64_GE_S => {
                self.emit_bin_op_i64(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::GREATER_THAN_EQUAL,
                ));
            }
            EXPR_I64_GE_U => {
                self.emit_bin_op_i64(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::UNSIGNED_GREATER_THAN_EQUAL,
                ));
            }
            EXPR_F32_EQ => {
                self.emit_bin_op_member_emit_fn_with_first_arg(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::EQUAL,
                ));
            }
            EXPR_F32_NE => {
                self.emit_bin_op_member_emit_fn_with_first_arg(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::NOT_EQUAL,
                ));
            }
            EXPR_F32_LT => {
                self.emit_bin_op_member_emit_fn_with_first_arg(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::UNSIGNED_LESS_THAN,
                ));
            }
            EXPR_F32_GT => {
                self.emit_bin_op_member_emit_fn_with_first_arg(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::UNSIGNED_GREATER_THAN,
                ));
            }
            EXPR_F32_LE => {
                self.emit_bin_op_member_emit_fn_with_first_arg(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::UNSIGNED_LESS_THAN_EQUAL,
                ));
            }
            EXPR_F32_GE => {
                self.emit_bin_op_member_emit_fn_with_first_arg(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::UNSIGNED_GREATER_THAN_EQUAL,
                ));
            }
            EXPR_F64_EQ => {
                self.emit_bin_op_member_emit_fn_with_first_arg(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::EQUAL,
                ));
            }
            EXPR_F64_NE => {
                self.emit_bin_op_member_emit_fn_with_first_arg(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::NOT_EQUAL,
                ));
            }
            EXPR_F64_LT => {
                self.emit_bin_op_member_emit_fn_with_first_arg(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::UNSIGNED_LESS_THAN,
                ));
            }
            EXPR_F64_GT => {
                self.emit_bin_op_member_emit_fn_with_first_arg(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::UNSIGNED_GREATER_THAN,
                ));
            }
            EXPR_F64_LE => {
                self.emit_bin_op_member_emit_fn_with_first_arg(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::UNSIGNED_LESS_THAN_EQUAL,
                ));
            }
            EXPR_F64_GE => {
                self.emit_bin_op_member_emit_fn_with_first_arg(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::UNSIGNED_GREATER_THAN_EQUAL,
                ));
            }
            EXPR_I32_SHL => {
                self.emit_bin_op_imm_i32(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_shl_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_shli_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I32_SHR_S => {
                self.emit_bin_op_imm_i32(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_sar_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_sari_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I32_SHR_U => {
                self.emit_bin_op_imm_i32(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_shr_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_shri_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I32_ROL => {
                self.emit_bit_rotation_c_call_wasm_word32_rol();
            }
            EXPR_I32_ROR => {
                self.emit_bit_rotation_c_call_wasm_word32_ror();
            }
            EXPR_I64_SHL => {
                self.emit_i64_shift(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_shl_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_shli_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I64_SHR_S => {
                self.emit_i64_shift(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_sar_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_sari_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I64_SHR_U => {
                self.emit_i64_shift(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_shr_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_shri_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I64_ROL => {
                self.emit_i64_shift(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_rol_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_roli_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I64_ROR => {
                self.emit_i64_shift(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_ror_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64_rori_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_F32_ADD => {
                self.emit_bin_op_member::<{ ValueKind::F32 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32_add_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F32_SUB => {
                self.emit_bin_op_member::<{ ValueKind::F32 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32_sub_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F32_MUL => {
                self.emit_bin_op_member::<{ ValueKind::F32 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32_mul_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F32_DIV => {
                self.emit_bin_op_member::<{ ValueKind::F32 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32_div_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F32_MIN => {
                self.emit_bin_op_member::<{ ValueKind::F32 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32_min_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F32_MAX => {
                self.emit_bin_op_member::<{ ValueKind::F32 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32_max_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F32_COPY_SIGN => {
                self.emit_bin_op_member::<{ ValueKind::F32 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32_copysign_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F64_ADD => {
                self.emit_bin_op_member::<{ ValueKind::F64 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64_add_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F64_SUB => {
                self.emit_bin_op_member::<{ ValueKind::F64 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64_sub_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F64_MUL => {
                self.emit_bin_op_member::<{ ValueKind::F64 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64_mul_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F64_DIV => {
                self.emit_bin_op_member::<{ ValueKind::F64 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64_div_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F64_MIN => {
                self.emit_bin_op_member::<{ ValueKind::F64 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64_min_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F64_MAX => {
                self.emit_bin_op_member::<{ ValueKind::F64 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64_max_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F64_COPY_SIGN => {
                self.emit_bin_op_member::<{ ValueKind::F64 as u8 }>(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64_copysign_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I32_DIV_S => {
                self.emit_bin_op_closure::<{ ValueKind::I32 as u8 }>(
                    move |dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister| {
                        self.asm.spill_div_registers();
                        let div_by_zero = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapDivByZero);
                        let div_unrepresentable =
                            self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapDivUnrepresentable);
                        self.asm.emit_i32_divs(
                            dst.gp(),
                            lhs.gp(),
                            rhs.gp(),
                            div_by_zero.label(),
                            div_unrepresentable.label(),
                        );
                    },
                );
            }
            EXPR_I32_DIV_U => {
                self.emit_bin_op_closure::<{ ValueKind::I32 as u8 }>(
                    move |dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister| {
                        self.asm.spill_div_registers();
                        let div_by_zero = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapDivByZero);
                        self.asm.emit_i32_divu(dst.gp(), lhs.gp(), rhs.gp(), div_by_zero.label());
                    },
                );
            }
            EXPR_I32_REM_S => {
                self.emit_bin_op_closure::<{ ValueKind::I32 as u8 }>(
                    move |dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister| {
                        self.asm.spill_div_registers();
                        let rem_by_zero = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapRemByZero);
                        self.asm.emit_i32_rems(dst.gp(), lhs.gp(), rhs.gp(), rem_by_zero.label());
                    },
                );
            }
            EXPR_I32_REM_U => {
                self.emit_bin_op_closure::<{ ValueKind::I32 as u8 }>(
                    move |dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister| {
                        self.asm.spill_div_registers();
                        let rem_by_zero = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapRemByZero);
                        self.asm.emit_i32_remu(dst.gp(), lhs.gp(), rhs.gp(), rem_by_zero.label());
                    },
                );
            }
            EXPR_I64_DIV_S => {
                self.emit_bin_op_closure::<{ ValueKind::I64 as u8 }>(
                    move |dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister| {
                        self.asm.spill_div_registers();
                        let div_by_zero = optional_3::<OolTrapLabel>::new();
                        div_by_zero.emplace::<OolTrapLabel, _>(Ptr::to(
                            &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapDivByZero),
                        ));
                        let div_unrepresentable = optional_3::<OolTrapLabel>::new();
                        div_unrepresentable.emplace::<OolTrapLabel, _>(Ptr::to(
                            &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapDivUnrepresentable),
                        ));
                        if !self.asm.emit_i64_divs(
                            dst,
                            lhs,
                            rhs,
                            div_by_zero.arrow_mut_2().label(),
                            div_unrepresentable.arrow_mut_2().label(),
                        ) {
                            unreachable!();
                        }
                    },
                );
            }
            EXPR_I64_DIV_U => {
                self.emit_bin_op_closure::<{ ValueKind::I64 as u8 }>(
                    move |dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister| {
                        self.asm.spill_div_registers();
                        let div_by_zero = optional_3::<OolTrapLabel>::new();
                        div_by_zero.emplace::<OolTrapLabel, _>(Ptr::to(
                            &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapDivByZero),
                        ));
                        if !self.asm.emit_i64_divu(dst, lhs, rhs, div_by_zero.arrow_mut_2().label()) {
                            unreachable!();
                        }
                    },
                );
            }
            EXPR_I64_REM_S => {
                self.emit_bin_op_closure::<{ ValueKind::I64 as u8 }>(
                    move |dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister| {
                        self.asm.spill_div_registers();
                        let rem_by_zero = optional_3::<OolTrapLabel>::new();
                        rem_by_zero.emplace::<OolTrapLabel, _>(Ptr::to(
                            &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapRemByZero),
                        ));
                        if !self.asm.emit_i64_rems(dst, lhs, rhs, rem_by_zero.arrow_mut_2().label()) {
                            unreachable!();
                        }
                    },
                );
            }
            EXPR_I64_REM_U => {
                self.emit_bin_op_closure::<{ ValueKind::I64 as u8 }>(
                    move |dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister| {
                        self.asm.spill_div_registers();
                        let rem_by_zero = optional_3::<OolTrapLabel>::new();
                        rem_by_zero.emplace::<OolTrapLabel, _>(Ptr::to(
                            &mut self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapRemByZero),
                        ));
                        if !self.asm.emit_i64_remu(dst, lhs, rhs, rem_by_zero.arrow_mut_2().label()) {
                            unreachable!();
                        }
                    },
                );
            }
            EXPR_REF_EQ => {
                // In pointer compression, we smi-corrupt (the upper bits of a
                // Smi are arbitrary). So, we should only compare the lower 32 bits.
                self.emit_bin_op_member_emit_fn_with_first_arg_2(self.bind_first(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32_set_cond_plain as unsafe fn(*mut LiftoffAssembler, i32, u8, u8, u8),
                    ),
                    Condition::EQUAL,
                ));
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn wide_op2(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
        lhs_val: Ptr<ValueBaseNoValidationTag>,
        rhs_val: Ptr<ValueBaseNoValidationTag>,
        result_low: Ptr<ValueBaseNoValidationTag>,
        result_high: Ptr<ValueBaseNoValidationTag>,
    ) {
        match opcode {
            EXPR_I64_MUL_WIDE_S => {
                self.asm.emit_i64_mul_wide_s();
            }
            EXPR_I64_MUL_WIDE_U => {
                self.asm.emit_i64_mul_wide_u();
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn wide_op4(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
        lhs_lo_val: Ptr<ValueBaseNoValidationTag>,
        lhs_hi_val: Ptr<ValueBaseNoValidationTag>,
        rhs_lo_val: Ptr<ValueBaseNoValidationTag>,
        rhs_hi_val: Ptr<ValueBaseNoValidationTag>,
        result_low: Ptr<ValueBaseNoValidationTag>,
        result_high: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let bh = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let bl = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let ah = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let al = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        // If al (low input) aliases with any pinned registers for dest_low
        // ({ah, bh, bl}), we must not specify it as a `try_first` register.
        // get_unused_register reuses `try_first` registers without checking the
        // pinned mask, which would cause a register collision if the physical
        // register is in both lists.
        let dest_low: LiftoffRegister = if LiftoffRegList::with_regs_2(ah, bh, bl).has(al) {
            self.asm.get_unused_register_reg_class_liftoff_register(
                WIDE_OP4_RC,
                initializer_list::new(),
                LiftoffRegList::with_regs_2(ah, bh, bl),
            )
        } else {
            self.asm.get_unused_register_reg_class_liftoff_register(
                WIDE_OP4_RC,
                initializer_list::of(&[al]),
                LiftoffRegList::with_regs_2(ah, bh, bl),
            )
        };
        let dest_high = self.asm.get_unused_register_reg_class_liftoff_register(
            WIDE_OP4_RC,
            initializer_list::of(&[ah]),
            LiftoffRegList::with_regs_3(dest_low, bh),
        );
        match opcode {
            EXPR_I64_ADD128 => {
                // TODO(491766259): Check if high sections are 0 constants and
                // fall back to simpler add + set carry bit.
                self.asm.emit_i64_add128(dest_low.gp(), dest_high.gp(), al.gp(), ah.gp(), bl.gp(), bh.gp());
            }
            EXPR_I64_SUB128 => {
                self.asm.emit_i64_sub128(dest_low.gp(), dest_high.gp(), al.gp(), ah.gp(), bl.gp(), bh.gp());
            }
            _ => {
                unreachable!();
            }
        }
        self.asm.push_register(ValueKind::I64, dest_low);
        self.asm.push_register(ValueKind::I64, dest_high);
    }
}

pub const WIDE_OP4_RC: RegClass = RegClass::GpReg;

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn trace_instruction(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, markid: u32) {
        self.asm.emit_trace_instruction(markid);
    }

    #[inline]
    pub unsafe fn i32_const(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        result: Ptr<ValueBaseNoValidationTag>,
        value: i32,
    ) {
        self.asm.push_constant(ValueKind::I32, value);
    }

    #[inline]
    pub unsafe fn i64_const(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        result: Ptr<ValueBaseNoValidationTag>,
        value: isize,
    ) {
        // The {VarState} stores constant values as int32_t, thus we only store
        // 64-bit constants in this field if it fits in an int32_t. Larger values
        // cannot be used as immediate value anyway, so we can also just put them in
        // a register immediately.
        let value_i32 = value as i32;
        if value_i32 as isize == value {
            self.asm.push_constant(ValueKind::I64, value_i32);
        } else {
            let reg = self.asm.get_unused_register_reg_class(reg_class_for(ValueKind::I64), LiftoffRegList::new());
            self.asm.load_constant(reg, {
                rt::local!(v = WasmValue::construct_from_isize(value));
                *v
            });
            self.asm.push_register(ValueKind::I64, reg);
        }
    }

    #[inline]
    pub unsafe fn f32_const(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        result: Ptr<ValueBaseNoValidationTag>,
        value: f32,
    ) {
        self.asm.push_constant(ValueKind::F32, bit_cast::<i32, _>(value.p()));
    }

    #[inline]
    pub unsafe fn f64_const(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        result: Ptr<ValueBaseNoValidationTag>,
        value: f64,
    ) {
        let value_bits = bit_cast::<isize, _>(value.p());
        let value_i32 = value_bits as i32;
        if value_i32 as isize == value_bits {
            self.asm.push_constant(ValueKind::F64, value_i32);
        } else {
            let reg = self.asm.get_unused_register_reg_class(RegClass::FpReg, LiftoffRegList::new());
            self.asm.load_constant(reg, {
                rt::local!(v = WasmValue::construct_from_f64(value));
                *v
            });
            self.asm.push_register(ValueKind::F64, reg);
        }
    }

    #[inline]
    pub unsafe fn ref_null(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        type_: ValueType,
        p3: Ptr<ValueBaseNoValidationTag>,
    ) {
        let null = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::new());
        self.load_null_value(null.gp(), type_);
        self.asm.push_register(type_.kind(), null);
    }

    #[inline]
    pub unsafe fn ref_func(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        function_index: u32,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let mut instance_data = self.asm.cache_state_mut().cached_instance_data;
        if instance_data.eq(NO_REG.base) {
            instance_data = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::new()).gp();
            self.asm.load_instance_data_from_frame(instance_data);
        }
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin::WasmRefFunc,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[
                    LiftoffVarState::with_value(ValueKind::Ref, LiftoffRegister::new(instance_data), 0),
                    LiftoffVarState::with_offset(ValueKind::I32, function_index as i32, 0),
                ]),
                decoder.position(),
            );
        }
        self.asm.push_register(ValueKind::Ref, LiftoffRegister::new(RETURN_REGISTER0));
    }

    #[inline]
    pub unsafe fn ref_as_non_null(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        arg: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        // The decoder only calls this function if the type is nullable.
        rt::dcheck!(arg.type_.base.is_nullable());
        let pinned = LiftoffRegList::new();
        let obj = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        if matches!(self.null_check_strategy, NullCheckStrategy::Explicit)
            || arg.type_.can_be_i31()
            || is_subtype_of_value_type(WASM_EXN_REF.to_value_type(), arg.type_.as_non_shared(), decoder.module)
            || !arg.type_.use_wasm_null()
        {
            // Use an explicit null check if
            // (1) we cannot use trap handler or
            // (2) the object might be a Smi or
            // (3) the object might be a JS object.
            self.maybe_emit_null_check(decoder, obj.gp(), pinned, arg.type_);
        } else if !V8_FLAGS.wasm_skip_null_checks.to_value() {
            // Otherwise, load the word after the map word.
            const { assert!(WasmStruct::HEADER_SIZE > TAGGED_SIZE) };
            const { assert!(WasmCustomMap::HEADER_SIZE > TAGGED_SIZE) };
            let dst = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
            let mut trapping_load_pc: u32 = 0;
            self.asm.load(
                dst,
                obj.gp(),
                NO_REG,
                (TAGGED_SIZE - HEAP_OBJECT_TAG) as usize,
                LoadType::new(LoadTypeValue::I32Load),
                trapping_load_pc.p(),
                false,
                false,
                false,
            );
            self.register_trapping_instruction(decoder, trapping_load_pc);
        }
        self.asm.push_register(ValueKind::Ref, obj);
    }

    #[inline]
    pub unsafe fn drop_(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) { self.asm.drop_values(1); }

    #[inline]
    pub unsafe fn tierup_check_on_tail_call(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        if !self.dynamic_tiering() {
            return;
        }
        self.tierup_check(
            decoder,
            decoder.position(),
            self.asm.pc_offset().wrapping_add(Self::TIER_UP_COST_FOR_FUNCTION_ENTRY),
        );
    }

    #[inline]
    pub unsafe fn do_return(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, p2: u32) {
        // If we are at the end of the function body, we can just fall through to
        // the epilogue instead of emitting a redundant branch.
        if Decoder::pc(&*decoder).add(1) == Decoder::end(&*decoder) {
            // DCHECK_EQ(1, decoder->control_depth());
            self.m().falls_through_to_implicit_return = true;
            return;
        }
        self.br_or_ret(decoder, decoder.control_depth().wrapping_sub(1));
    }

    #[inline]
    pub unsafe fn return_impl(&self, mut decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        rt::object!(trace_exit = OptionalTraceFunctionExit::construct());
        if V8_FLAGS.trace_wasm.to_value() {
            trace_exit.emplace_with_2_args_3::<Ptr<Self>, _>(Ptr::to(&mut { self.p() }), decoder.p());
        }
        // A function returning an uninhabitable type can't ever actually reach
        // a {ret} instruction (it can only return by throwing or trapping). So
        // if we do get here, there must have been a bug. Crash to flush it out.
        let returns = decoder.sig.returns();
        if any_of(returns.begin(), returns.end(), |type_: ValueType| type_.is_uninhabited()) {
            self.asm.p().cast::<MacroAssembler>().abort(AbortReason::UninhabitableType);
            return;
        }
        if self.dynamic_tiering() {
            self.tierup_check(
                decoder,
                decoder.position(),
                self.asm.pc_offset().wrapping_add(Self::TIER_UP_COST_FOR_FUNCTION_ENTRY),
            );
        }
        let num_returns = decoder.sig.return_count();
        if num_returns > 0 {
            self.asm.move_to_return_locations(decoder.sig, self.descriptor);
        }
        self.asm.p().cast::<MacroAssembler>().leave_frame(StackFrame::WASM);
        self.asm.drop_stack_slots_and_ret(self.descriptor.parameter_slot_count() as u32);
    }

    #[inline]
    pub unsafe fn local_get(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        result: Ptr<ValueBaseNoValidationTag>,
        imm: IndexImmediate,
    ) {
        let local_slot = *self.asm.cache_state_mut().stack_state.index_mut(imm.index as usize);
        self.asm.cache_state_mut().stack_state.emplace_back_i32(
            Ptr::to(&mut local_slot.kind()),
            Ptr::to(&mut self.asm.next_spill_offset(local_slot.kind())),
        );
        let slot = self.asm.cache_state_mut().stack_state.back_mut();
        if local_slot.is_reg() {
            self.asm.cache_state_mut().inc_used(local_slot.reg());
            slot.make_register(local_slot.reg());
        } else if local_slot.is_const() {
            slot.make_constant(local_slot.i32_const());
        } else {
            rt::dcheck!(local_slot.is_stack());
            let rc = reg_class_for(local_slot.kind());
            let reg = self.asm.get_unused_register_reg_class(rc, LiftoffRegList::new());
            self.asm.cache_state_mut().inc_used(reg);
            slot.make_register(reg);
            self.asm.fill(reg, local_slot.offset(), local_slot.kind());
        }
    }

    #[inline]
    pub unsafe fn local_set_from_stack_slot(&self, dst_slot: Ptr<LiftoffVarState>, local_index: u32) {
        let state = self.asm.cache_state_mut();
        let src_slot = state.stack_state.back_mut();
        let kind = dst_slot.kind();
        if dst_slot.is_reg() {
            let slot_reg = dst_slot.reg();
            if state.get_use_count(slot_reg) == 1 {
                self.asm.fill(dst_slot.reg(), (*src_slot).offset(), kind);
                return;
            }
            state.dec_used(slot_reg);
            dst_slot.make_stack();
        }
        // DCHECK(CompatibleStackSlotTypes(kind, __ local_kind(local_index)));
        let rc = reg_class_for(kind);
        let dst_reg = self.asm.get_unused_register_reg_class(rc, LiftoffRegList::new());
        self.asm.fill(dst_reg, (*src_slot).offset(), kind);
        *dst_slot.m() = LiftoffVarState::with_value(kind, dst_reg, (*dst_slot).offset());
        self.asm.cache_state_mut().inc_used(dst_reg);
    }

    #[inline]
    pub unsafe fn local_set(&self, local_index: u32, is_tee: bool) {
        let state = self.asm.cache_state_mut();
        let source_slot = state.stack_state.back_mut();
        let target_slot = state.stack_state.index_mut(local_index as usize);
        match source_slot.loc() {
            LiftoffVarStateLocation::Register => {
                if target_slot.is_reg() {
                    state.dec_used(target_slot.reg());
                }
                target_slot.copy(*source_slot);
                if is_tee {
                    state.inc_used(target_slot.reg());
                }
            }
            LiftoffVarStateLocation::IntConst => {
                if target_slot.is_reg() {
                    state.dec_used(target_slot.reg());
                }
                target_slot.copy(*source_slot);
            }
            LiftoffVarStateLocation::Stack => {
                self.local_set_from_stack_slot(target_slot, local_index);
            }
        }
        if !is_tee {
            self.asm.cache_state_mut().stack_state.pop_back(1);
        }
    }

    #[inline]
    pub unsafe fn local_set_no_validation_tag(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        value: Ptr<ValueBaseNoValidationTag>,
        imm: IndexImmediate,
    ) {
        self.local_set(imm.index, false);
    }

    #[inline]
    pub unsafe fn local_tee(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        value: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
        imm: IndexImmediate,
    ) {
        self.local_set(imm.index, true);
    }

    #[inline]
    pub unsafe fn get_buffer_and_offset_for_numeric_global(
        &self,
        global: Ptr<WasmGlobal>,
        buffer: Register,
        offset: Ptr<i32>,
        pinned: LiftoffRegList,
    ) {
        rt::dcheck!(!global.mutability || !global.imported);
        rt::dcheck!(!global.type_.base.is_ref());
        const {
            assert!(
                WasmTrustedInstanceData::UNTAGGED_GLOBALS_BUFFER_OFFSET_END as i32 + 1
                    - WasmTrustedInstanceData::UNTAGGED_GLOBALS_BUFFER_OFFSET as i32
                    == TAGGED_SIZE,
                "field in WasmTrustedInstanceData does not have the expected size"
            )
        };
        self.asm.load_tagged_pointer_from_instance(
            buffer,
            self.load_instance_into_register(pinned, buffer),
            WasmTrustedInstanceData::UNTAGGED_GLOBALS_BUFFER_OFFSET as i32,
        );
        *offset.m() = <PrimitiveArrayBase<ByteArray, u8>>::offset_of_element_at(*global.index_in_buffer() as i32)
            .wrapping_sub(HEAP_OBJECT_TAG);
    }

    #[inline]
    pub unsafe fn get_buffer_and_offset_for_ref_global(
        &self,
        global: Ptr<WasmGlobal>,
        buffer: Register,
        offset: Ptr<i32>,
        pinned: LiftoffRegList,
    ) {
        rt::dcheck!(!global.mutability || !global.imported);
        rt::dcheck!(global.type_.base.is_ref());
        const {
            assert!(
                WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET_END as i32 + 1
                    - WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET as i32
                    == TAGGED_SIZE,
                "field in WasmTrustedInstanceData does not have the expected size"
            )
        };
        self.asm.load_tagged_pointer_from_instance(
            buffer,
            self.load_instance_into_register(pinned, buffer),
            WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET as i32,
        );
        *offset.m() = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*global.index_in_buffer() as i32)
            .wrapping_sub(HEAP_OBJECT_TAG);
    }

    /// Loads the tagged buffer (ByteArray or FixedArray) and the offset from that
    /// tagged address (no need to subtract HEAP_OBJECT_TAG; this makes the
    /// generated code more compact).
    #[inline]
    pub unsafe fn get_buffer_and_offset_for_imported_mutable_global(
        &self,
        global: Ptr<WasmGlobal>,
        buffer: Register,
        offset: Register,
        pinned: LiftoffRegList,
    ) {
        const {
            assert!(
                WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET_END as i32 + 1
                    - WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET as i32
                    == TAGGED_SIZE,
                "field in WasmTrustedInstanceData does not have the expected size"
            )
        };
        self.asm.load_tagged_pointer_from_instance(
            buffer,
            self.load_instance_into_register(pinned, buffer),
            WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_BUFFERS_OFFSET as i32,
        );
        // Load the global-specific `FixedArray` from the
        // `imported_mutable_globals_buffers` `FixedArray`.
        self.asm.load_tagged_pointer(
            buffer,
            buffer,
            NO_REG,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(global.mutable_imported_global_index as i32)
                .wrapping_sub(HEAP_OBJECT_TAG),
            Ptr::null(),
            false,
        );
        // Load the offset of the global within its buffer.
        const {
            assert!(
                WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET_END as i32 + 1
                    - WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET as i32
                    == TAGGED_SIZE,
                "field in WasmTrustedInstanceData does not have the expected size"
            )
        };
        self.asm.load_tagged_pointer_from_instance(
            offset,
            self.load_instance_into_register(pinned, offset),
            WasmTrustedInstanceData::IMPORTED_MUTABLE_GLOBALS_OFFSETS_OFFSET as i32,
        );
        self.asm.load(
            LiftoffRegister::new(offset),
            offset,
            NO_REG,
            FixedUInt32Array::offset_of_element_at(global.mutable_imported_global_index as i32)
                .wrapping_sub(HEAP_OBJECT_TAG) as usize,
            LoadType::new(LoadTypeValue::I32Load),
            Ptr::null(),
            false,
            false,
            false,
        );
    }

    #[inline]
    pub unsafe fn global_get(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        result: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<GlobalIndexImmediate>,
    ) {
        let global = self.env.module.globals.index(imm.index as usize);
        let kind = global.type_.kind();
        if !self.check_supported_type(decoder, kind, c"global".p()) {
            return;
        }
        let pinned = LiftoffRegList::new();
        let buffer = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        let mut offset_reg = NO_REG;
        let mut offset_imm: i32 = 0;
        let mut dst = LiftoffRegister::new(buffer);
        if global.mutability && global.imported {
            offset_reg =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
            self.get_buffer_and_offset_for_imported_mutable_global(global, buffer, offset_reg, pinned);
            let dst_reg_class = reg_class_for(kind);
            dst = if matches!(dst_reg_class, RegClass::GpReg) {
                LiftoffRegister::new(buffer)
            } else {
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(dst_reg_class, pinned))
            };
            if is_reference(kind) {
                self.asm.load_tagged_pointer(dst.gp(), buffer, offset_reg, 0, Ptr::null(), false);
            } else {
                let type_ = LoadType::for_value_kind(kind, false);
                self.asm.load(dst, buffer, offset_reg, offset_imm as usize, type_, Ptr::null(), false, false, false);
            }
        } else if is_reference(kind) {
            self.get_buffer_and_offset_for_ref_global(global, buffer, offset_imm.p(), pinned);
            dst = LiftoffRegister::new(buffer);
            self.asm.load_tagged_pointer(dst.gp(), buffer, offset_reg, offset_imm, Ptr::null(), false);
        } else {
            self.get_buffer_and_offset_for_numeric_global(global, buffer, offset_imm.p(), pinned);
            let dst_reg_class = reg_class_for(kind);
            dst = if matches!(dst_reg_class, RegClass::GpReg) {
                LiftoffRegister::new(buffer)
            } else {
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(dst_reg_class, pinned))
            };
            let type_ = LoadType::for_value_kind(kind, false);
            self.asm.load(dst, buffer, offset_reg, offset_imm as usize, type_, Ptr::null(), false, false, false);
        }
        self.asm.push_register(kind, dst);
        if V8_FLAGS.trace_wasm_globals.to_value() {
            self.trace_global_operation(imm.index, false, decoder.position());
        }
    }

    #[inline]
    pub unsafe fn global_set(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        p2: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<GlobalIndexImmediate>,
    ) {
        let global = self.env.module.globals.index(imm.index as usize);
        let kind = global.type_.kind();
        if !self.check_supported_type(decoder, kind, c"global".p()) {
            return;
        }
        let pinned = LiftoffRegList::new();
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let buffer = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        let mut offset_reg = NO_REG;
        let mut offset_imm: i32 = 0;
        if global.mutability && global.imported {
            offset_reg =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
            self.get_buffer_and_offset_for_imported_mutable_global(global, buffer, offset_reg, pinned);
            if global.type_.is_ref() {
                self.asm.store_tagged_pointer(
                    buffer,
                    offset_reg,
                    offset_imm,
                    value.gp(),
                    pinned,
                    Ptr::null(),
                    WriteBarrierKind::FullWriteBarrier,
                );
            } else {
                let type_ = StoreType::for_value_kind(kind);
                self.asm.store(
                    buffer,
                    offset_reg,
                    offset_imm as usize,
                    value,
                    type_,
                    pinned,
                    Ptr::null(),
                    false,
                    false,
                );
            }
        } else if is_reference(kind) {
            self.get_buffer_and_offset_for_ref_global(global, buffer, offset_imm.p(), pinned);
            self.asm.store_tagged_pointer(
                buffer,
                offset_reg,
                offset_imm,
                value.gp(),
                pinned,
                Ptr::null(),
                WriteBarrierKind::FullWriteBarrier,
            );
        } else {
            self.get_buffer_and_offset_for_numeric_global(global, buffer, offset_imm.p(), pinned);
            let type_ = StoreType::for_value_kind(kind);
            self.asm.store(buffer, offset_reg, offset_imm as usize, value, type_, pinned, Ptr::null(), false, false);
        }
        if V8_FLAGS.trace_wasm_globals.to_value() {
            self.trace_global_operation(imm.index, true, decoder.position());
        }
    }

    #[inline]
    pub unsafe fn table_get(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        p2: Ptr<ValueBaseNoValidationTag>,
        p3: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<TableIndexImmediate>,
    ) {
        let mut index_high_word = NO_REG;
        let mut pinned = LiftoffRegList::new();
        let table_index = LiftoffVarState::with_offset(ValueKind::I32, imm.index as i32, 0);
        // Convert the index to the table to an intptr.
        let index = self.pop_index_to_var_state(index_high_word.p(), pinned.p());
        // Trap if any bit in the high word was set.
        self.check_high_word_empty_for_table_type(decoder, index_high_word, pinned.p());
        let type_ = imm.table.type_;
        let is_funcref = is_subtype_of_value_type(type_, WASM_FUNC_REF.to_value_type(), self.env.module);
        let stub: Builtin = if is_funcref { builtin::WasmTableGetFuncRef } else { builtin::WasmTableGet };
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                stub,
                ({
                    FixedSizeSignature0::returns(t.p(), type_.kind());
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::I32, INT_PTR_KIND);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[table_index, index]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.asm.push_register(type_.kind(), LiftoffRegister::new(RETURN_REGISTER0));
    }

    #[inline]
    pub unsafe fn table_set(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        p2: Ptr<ValueBaseNoValidationTag>,
        p3: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<TableIndexImmediate>,
    ) {
        let mut index_high_word = NO_REG;
        let mut pinned = LiftoffRegList::new();
        let table_index = LiftoffVarState::with_offset(ValueKind::I32, imm.index as i32, 0);
        let value = self.asm.pop_var_state();
        if value.is_reg() {
            pinned.set_liftoff_register(value.reg());
        }
        // Convert the index to the table to an intptr.
        let index = self.pop_index_to_var_state(index_high_word.p(), pinned.p());
        // Trap if any bit in the high word was set.
        self.check_high_word_empty_for_table_type(decoder, index_high_word, pinned.p());
        let is_funcref = is_subtype_of_value_type(imm.table.type_, WASM_FUNC_REF.to_value_type(), self.env.module);
        let stub: Builtin = if is_funcref { builtin::WasmTableSetFuncRef } else { builtin::WasmTableSet };
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 0, 3, 3>);
            self.call_builtin(
                stub,
                ({
                    FixedSizeSignature0::<ValueKind>::params_with_3_param_types(
                        t.p(),
                        ValueKind::I32,
                        INT_PTR_KIND,
                        ValueKind::RefNull,
                    );
                    t.p()
                })
                .cast(),
                initializer_list::of(&[table_index, index, value]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
    }

    #[inline]
    pub unsafe fn get_builtin_for_trap_reason(&self, reason: TrapReason) -> Builtin {
        match reason {
            TrapReason::TrapUnreachable => builtin::ThrowWasmTrapUnreachable,
            TrapReason::TrapMemOutOfBounds => builtin::ThrowWasmTrapMemOutOfBounds,
            TrapReason::TrapUnalignedAccess => builtin::ThrowWasmTrapUnalignedAccess,
            TrapReason::TrapDivByZero => builtin::ThrowWasmTrapDivByZero,
            TrapReason::TrapDivUnrepresentable => builtin::ThrowWasmTrapDivUnrepresentable,
            TrapReason::TrapRemByZero => builtin::ThrowWasmTrapRemByZero,
            TrapReason::TrapFloatUnrepresentable => builtin::ThrowWasmTrapFloatUnrepresentable,
            TrapReason::TrapNullFunc => builtin::ThrowWasmTrapNullFunc,
            TrapReason::TrapFuncSigMismatch => builtin::ThrowWasmTrapFuncSigMismatch,
            TrapReason::TrapDataSegmentOutOfBounds => builtin::ThrowWasmTrapDataSegmentOutOfBounds,
            TrapReason::TrapElementSegmentOutOfBounds => builtin::ThrowWasmTrapElementSegmentOutOfBounds,
            TrapReason::TrapTableOutOfBounds => builtin::ThrowWasmTrapTableOutOfBounds,
            TrapReason::TrapRethrowNull => builtin::ThrowWasmTrapRethrowNull,
            TrapReason::TrapNullDereference => builtin::ThrowWasmTrapNullDereference,
            TrapReason::TrapIllegalCast => builtin::ThrowWasmTrapIllegalCast,
            TrapReason::TrapArrayOutOfBounds => builtin::ThrowWasmTrapArrayOutOfBounds,
            TrapReason::TrapArrayTooLarge => builtin::ThrowWasmTrapArrayTooLarge,
            TrapReason::TrapResume => builtin::ThrowWasmTrapResume,
            TrapReason::TrapSuspend => builtin::ThrowWasmTrapSuspend,
            TrapReason::TrapSwitch => builtin::ThrowWasmTrapSwitch,
            TrapReason::TrapStringOffsetOutOfBounds => builtin::ThrowWasmTrapStringOffsetOutOfBounds,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn get_message_template_for_builtin(builtin: Builtin) -> optional_2<MessageTemplate> {
        match builtin {
            builtin::ThrowWasmTrapUnreachable => optional_2::from_value(MessageTemplate::WasmTrapUnreachable),
            builtin::ThrowWasmTrapMemOutOfBounds => optional_2::from_value(MessageTemplate::WasmTrapMemOutOfBounds),
            builtin::ThrowWasmTrapUnalignedAccess => optional_2::from_value(MessageTemplate::WasmTrapUnalignedAccess),
            builtin::ThrowWasmTrapDivByZero => optional_2::from_value(MessageTemplate::WasmTrapDivByZero),
            builtin::ThrowWasmTrapDivUnrepresentable => {
                optional_2::from_value(MessageTemplate::WasmTrapDivUnrepresentable)
            }
            builtin::ThrowWasmTrapRemByZero => optional_2::from_value(MessageTemplate::WasmTrapRemByZero),
            builtin::ThrowWasmTrapFloatUnrepresentable => {
                optional_2::from_value(MessageTemplate::WasmTrapFloatUnrepresentable)
            }
            builtin::ThrowWasmTrapNullFunc => optional_2::from_value(MessageTemplate::WasmTrapNullFunc),
            builtin::ThrowWasmTrapFuncSigMismatch => optional_2::from_value(MessageTemplate::WasmTrapFuncSigMismatch),
            builtin::ThrowWasmTrapDataSegmentOutOfBounds => {
                optional_2::from_value(MessageTemplate::WasmTrapDataSegmentOutOfBounds)
            }
            builtin::ThrowWasmTrapElementSegmentOutOfBounds => {
                optional_2::from_value(MessageTemplate::WasmTrapElementSegmentOutOfBounds)
            }
            builtin::ThrowWasmTrapTableOutOfBounds => optional_2::from_value(MessageTemplate::WasmTrapTableOutOfBounds),
            builtin::ThrowWasmTrapRethrowNull => optional_2::from_value(MessageTemplate::WasmTrapRethrowNull),
            builtin::ThrowWasmTrapNullDereference => optional_2::from_value(MessageTemplate::WasmTrapNullDereference),
            builtin::ThrowWasmTrapIllegalCast => optional_2::from_value(MessageTemplate::WasmTrapIllegalCast),
            builtin::ThrowWasmTrapArrayOutOfBounds => optional_2::from_value(MessageTemplate::WasmTrapArrayOutOfBounds),
            builtin::ThrowWasmTrapArrayTooLarge => optional_2::from_value(MessageTemplate::WasmTrapArrayTooLarge),
            builtin::ThrowWasmTrapResume => optional_2::from_value(MessageTemplate::WasmTrapResume),
            builtin::ThrowWasmTrapSuspend => optional_2::from_value(MessageTemplate::WasmTrapSuspend),
            builtin::ThrowWasmTrapSwitch => optional_2::from_value(MessageTemplate::WasmTrapSwitch),
            builtin::ThrowWasmTrapStringOffsetOutOfBounds => {
                optional_2::from_value(MessageTemplate::WasmTrapStringOffsetOutOfBounds)
            }
            _ => optional_2::<MessageTemplate>::new(),
        }
    }

    #[inline]
    pub unsafe fn trap(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, reason: TrapReason) {
        let trap = self.add_out_of_line_trap(decoder, self.get_builtin_for_trap_reason(reason));
        self.asm.emit_jump(trap.label());
    }

    #[inline]
    pub unsafe fn assert_null_typecheck_impl(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        arg: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
        cond: Condition,
    ) {
        let pinned = LiftoffRegList::new();
        let obj = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let null = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned);
        self.load_null_value_for_compare(null.gp(), pinned, arg.type_);
        let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapIllegalCast);
        self.asm.emit_cond_jump(cond, trap.label(), ValueKind::RefNull, obj.gp(), null.gp(), *trap.frozen());
        self.asm.push_register(ValueKind::RefNull, obj);
    }

    #[inline]
    pub unsafe fn assert_null_typecheck(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        arg: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.assert_null_typecheck_impl(decoder, arg, result, Condition::NOT_EQUAL);
    }

    #[inline]
    pub unsafe fn assert_not_null_typecheck(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        arg: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.assert_null_typecheck_impl(decoder, arg, result, Condition::EQUAL);
    }

    #[inline]
    pub unsafe fn nop_for_testing_unsupported_in_liftoff(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        self.unsupported(decoder, LiftoffBailoutReason::OtherReason, c"testing opcode".p());
    }

    #[inline]
    pub unsafe fn select(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        cond: Ptr<ValueBaseNoValidationTag>,
        fval: Ptr<ValueBaseNoValidationTag>,
        tval: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let condition = pinned.set_liftoff_register(self.asm.pop_to_register(LiftoffRegList::new())).gp();
        let kind = self.asm.cache_state_mut().stack_state.end_mut().offset(-1).kind();
        // DCHECK(CompatibleStackSlotTypes(kind, __ cache_state()->stack_state.end()[-2].kind()));
        let false_value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let true_value = self.asm.pop_to_register(pinned);
        let dst = self.asm.get_unused_register_reg_class_liftoff_register(
            true_value.reg_class(),
            initializer_list::of(&[true_value, false_value]),
            LiftoffRegList::new(),
        );
        if !self.asm.emit_select(dst, condition, true_value, false_value, kind) {
            let frozen = FreezeCacheState::new(self.asm.p());
            // Emit generic code (using branches) instead.
            let mut cont = Label::new();
            let mut case_false = Label::new();
            self.asm.emit_cond_jump(Condition::EQUAL, case_false.p(), ValueKind::I32, condition, NO_REG, frozen);
            if !dst.eq(true_value) {
                self.asm.move_liftoff_register(dst, true_value, kind);
            }
            self.asm.emit_jump(cont.p());
            self.asm.bind(case_false.p());
            if !dst.eq(false_value) {
                self.asm.move_liftoff_register(dst, false_value, kind);
            }
            self.asm.bind(cont.p());
        }
        self.asm.push_register(kind, dst);
    }

    #[inline]
    pub unsafe fn br_impl(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, target: Ptr<LiftoffCompilerControl>) {
        if self.dynamic_tiering() {
            if target.is_loop() {
                rt::dcheck!(target.label.get().is_bound());
                let jump_distance = self.asm.pc_offset().wrapping_sub(target.label.get().pos());
                self.tierup_check(decoder, decoder.position(), jump_distance);
            } else {
                // To estimate time spent in this function more accurately, we could
                // increment the tiering budget on forward jumps. However, we don't
                // know the jump distance yet; using a blanket value has been tried
                // and found to not make a difference.
            }
        }
        if target.br_merge().reached {
            self.asm.merge_stack_with(
                target.label_state.p(),
                target.br_merge().arity,
                if target.is_loop() { JumpDirection::BackwardJump } else { JumpDirection::ForwardJump },
            );
        } else {
            rt::local!(t, CacheState);
            target.label_state.assign_move({
                self.asm.merge_into_new_state(
                    t,
                    self.asm.num_locals(),
                    target.br_merge().arity,
                    target.stack_depth.wrapping_add(target.num_exceptions as u32),
                    IgnoreLocals::IncludeLocals,
                );
                t
            });
        }
        self.asm.jmp(target.label.get(), LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn br_or_ret(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, depth: u32) {
        if depth != decoder.control_depth().wrapping_sub(1) {
            self.br_impl(decoder, decoder.control_at(depth));
            return;
        }
        let num_returns = decoder.sig.return_count() as u32;
        if self.return_label.is_unused() {
            rt::local!(t, CacheState);
            self.return_label_state.assign_move({
                self.asm.merge_into_new_state(t, self.asm.num_locals(), num_returns, 0, IgnoreLocals::IgnoreLocals);
                t
            });
        } else {
            self.asm.merge_stack_with(self.return_label_state.p(), num_returns, JumpDirection::ForwardJump);
        }
        self.asm.jmp(self.return_label.p(), LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn br_if(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        p2: Ptr<ValueBaseNoValidationTag>,
        depth: u32,
    ) {
        // Avoid having sequences of branches do duplicate work.
        let is_return = depth == decoder.control_depth().wrapping_sub(1);
        self.asm.prepare_for_branch(
            decoder.control_at(depth).br_merge().arity,
            LiftoffRegList::new(),
            if is_return { IgnoreLocals::IgnoreLocals } else { IgnoreLocals::IncludeLocals },
        );
        let mut cont_false = Label::new();
        // Test the condition on the value stack, jump to {cont_false} if zero.
        let mut frozen = optional_3::<FreezeCacheState>::new();
        self.jump_if_false(decoder, cont_false.p(), frozen.p());
        self.br_or_ret(decoder, depth);
        self.asm.bind(cont_false.p());
    }

    /// Generate a branch table case, potentially reusing previously generated
    /// stack transfer code.
    #[inline]
    pub unsafe fn generate_br_case(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        mut br_depth: u32,
        br_targets: Ptr<ZoneMapLess<u32, MovableLabel>>,
    ) {
        let pair { first: iterator, second: is_new_target } = br_targets.emplace(br_depth.p(), self.zone.p());
        let label = iterator.arrow().second.get();
        rt::dcheck!(is_new_target == !label.is_bound());
        if is_new_target {
            self.asm.bind(label);
            self.br_or_ret(decoder, br_depth);
        } else {
            self.asm.jmp(label, LabelDistance::Far);
        }
    }

    /// Generate a branch table for input in [min, max).
    /// TODO(wasm): Generate a real branch table (like TF TableSwitch).
    #[inline]
    pub unsafe fn generate_br_table(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        value: LiftoffRegister,
        min: u32,
        max: u32,
        table_iterator: Ptr<BranchTableIterator<NoValidationTag>>,
        br_targets: Ptr<ZoneMapLess<u32, MovableLabel>>,
        frozen: Ptr<FreezeCacheState>,
    ) {
        rt::dcheck!(min < max);
        // Check base case.
        if max == min.wrapping_add(1) {
            // DCHECK_EQ(min, table_iterator->cur_index());
            self.generate_br_case(decoder, table_iterator.next(), br_targets);
            return;
        }
        let split = min.wrapping_add(max.wrapping_sub(min) / 2);
        let mut upper_half = Label::new();
        self.asm.emit_i32_cond_jumpi(
            Condition::UNSIGNED_GREATER_THAN_EQUAL,
            upper_half.p(),
            value.gp(),
            split as i32,
            *frozen,
        );
        // Emit br table for lower half:
        self.generate_br_table(decoder, value, min, split, table_iterator, br_targets, frozen);
        self.asm.bind(upper_half.p());
        // table_iterator will trigger a DCHECK if we don't stop decoding now.
        if self.did_bailout() {
            return;
        }
        // Emit br table for upper half:
        self.generate_br_table(decoder, value, split, max, table_iterator, br_targets, frozen);
    }

    #[inline]
    pub unsafe fn br_table(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<BranchTableImmediate>,
        key: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(LiftoffRegList::new()));
        // All targets must have the same arity (checked by validation), so
        // we can just sample any of them to find that arity.
        let sample_depth = Decoder::read_u32v::<NoValidationTag, DecoderNoName>(
            &*decoder,
            imm.table,
            DecoderNoName::new(c"first depth".p()),
        )
        .first;
        self.asm.prepare_for_branch(
            decoder.control_at(sample_depth).br_merge().arity,
            pinned,
            IgnoreLocals::IncludeLocals,
        );
        let mut table_iterator = BranchTableIterator::<NoValidationTag>::new(decoder.cast(), imm);
        rt::object!(br_targets = ZoneMapLess::<u32, MovableLabel>::construct(self.zone));
        if imm.table_count > 0 {
            let frozen = FreezeCacheState::new(self.asm.p());
            let mut case_default = Label::new();
            self.asm.emit_i32_cond_jumpi(
                Condition::UNSIGNED_GREATER_THAN_EQUAL,
                case_default.p(),
                value.gp(),
                imm.table_count as i32,
                frozen,
            );
            self.generate_br_table(decoder, value, 0, imm.table_count, table_iterator.p(), br_targets, frozen.p());
            self.asm.bind(case_default.p());
            // table_iterator will trigger a DCHECK if we don't stop decoding now.
            if self.did_bailout() {
                return;
            }
        }
        // Generate the default case.
        self.generate_br_case(decoder, table_iterator.next(), br_targets);
        // DCHECK(!table_iterator.has_next());
    }

    #[inline]
    pub unsafe fn else_(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, c: Ptr<LiftoffCompilerControl>) {
        if c.reachable() {
            if c.end_merge.reached {
                self.asm.merge_full_stack_with(c.label_state.p());
            } else {
                rt::local!(t, CacheState);
                c.label_state.assign_move({
                    self.asm.merge_into_new_state(
                        t,
                        self.asm.num_locals(),
                        c.end_merge.arity,
                        c.stack_depth.wrapping_add(c.num_exceptions as u32),
                        IgnoreLocals::IncludeLocals,
                    );
                    t
                });
            }
            self.asm.emit_jump(c.label.get());
        }
        self.asm.bind(c.else_state.label.get());
        self.asm.cache_state_mut().steal(c.else_state.state.p());
    }

    #[inline]
    pub unsafe fn get_spilled_registers_for_inspection(&self) -> Ptr<SpilledRegistersForInspection> {
        rt::dcheck!(!matches!(self.for_debugging, ForDebugging::NotForDebugging));
        // If we are generating debugging code, we really need to spill all
        // registers to make them inspectable when stopping at the trap.
        let spilled = self.zone.make(SpilledRegistersForInspection::new(self.zone));
        let mut i: u32 = 0;
        let e = self.asm.cache_state_mut().stack_height();
        while i < e {
            'next: {
                let slot = self.asm.cache_state_mut().stack_state.index_mut(i as usize);
                if !slot.is_reg() {
                    break 'next;
                }
                spilled.entries.push_back(Ptr::to(&mut SpilledRegistersForInspectionEntry {
                    offset: (*slot).offset(),
                    reg: slot.reg(),
                    kind: slot.kind(),
                }));
                self.asm.record_used_spill_offset((*slot).offset());
            }
            i += 1;
        }
        spilled
    }

    #[inline]
    pub unsafe fn add_out_of_line_trap(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        builtin: Builtin,
    ) -> OolTrapLabel {
        // DCHECK_IMPLIES(builtin == Builtin::kThrowWasmTrapMemOutOfBounds, v8_flags.wasm_bounds_checks);
        let mut safepoint_info: Ptr<OutOfLineSafepointInfo> = Ptr::null();
        let mut list = self.out_of_line_code_without_safepoints.p();
        let mut spilling = AssumeSpilling::AssumeSpilling;
        // Execution does not return after a trap. Therefore we don't have to define
        // a safepoint for traps that would preserve references on the stack.
        // However, if this is debug code, then we have to preserve the references
        // so that they can be inspected.
        if !matches!(self.for_debugging, ForDebugging::NotForDebugging) {
            // DCHECK(get_message_template_for_builtin(builtin).has_value());
            // Debug traps allow registers in the side table because the debug trap
            // builtin saves them for inspection.
            spilling = AssumeSpilling::AllowRegisters;
            safepoint_info = self.zone.make(OutOfLineSafepointInfo::new(self.zone));
            self.asm.cache_state_mut().get_tagged_slots_for_ool_code(
                safepoint_info.slots.p(),
                safepoint_info.spills.p(),
                SpillLocation::TopOfStack,
            );
            list = self.out_of_line_code.p();
        }
        let ool = LiftoffCompilerOutOfLineCode::trap(
            self.zone,
            list,
            builtin,
            decoder.position(),
            safepoint_info,
            self.register_ool_debug_side_table_entry(decoder, spilling),
        );
        OolTrapLabel::new(self.asm.p(), ool.label.p())
    }

    /// Returns the GP {index} register holding the ptrsized index.
    /// Note that the {index} will typically not be pinned, but the returned
    /// register will be pinned by the caller. This avoids one pinned register if
    /// {full_index} is a pair.
    #[inline]
    pub unsafe fn bounds_check_mem(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        memory: Ptr<WasmMemory>,
        access_size: u32,
        offset: usize,
        index: LiftoffRegister,
        pinned: LiftoffRegList,
        force_check: ForceCheck,
        check_alignment: LiftoffCompilerAlignmentCheck,
    ) -> Register {
        // The decoder ensures that the access is not statically OOB.
        rt::dcheck!(is_in_bounds_usize(offset, access_size as usize, memory.max_memory_size));
        let bounds_checks = memory.bounds_checks;
        // After bounds checking, we know that the index must be ptrsize, hence only
        // look at the lower word on 32-bit systems (the high word is bounds-checked
        // further down).
        let index_ptrsize: Register = if NEED_I64_REG_PAIR && index.is_gp_pair() { index.low_gp() } else { index.gp() };
        if !matches!(check_alignment, LiftoffCompilerAlignmentCheck::DontCheckAlignment) {
            self.alignment_check_mem(
                decoder,
                access_size,
                offset,
                index_ptrsize,
                pinned.bitor(LiftoffRegList::with_regs(index)),
            );
        }
        // Without bounds checks (testing only), just return the ptrsize index.
        if matches!(bounds_checks, BoundsCheckStrategy::NoBoundsChecks) {
            return index_ptrsize;
        }
        // We already checked that an access at `offset` is within max memory size.
        let end_offset = offset.wrapping_add(access_size as usize).wrapping_sub(1);
        rt::dcheck!(end_offset < memory.max_memory_size);
        // Early return for trap handler.
        let use_trap_handler = matches!(force_check, ForceCheck::DontForceCheck)
            && matches!(bounds_checks, BoundsCheckStrategy::TrapHandler);
        // DCHECK_IMPLIES(memory->is_memory64() && !v8_flags.wasm_memory64_trap_handling, bounds_checks ==
        //     ExplicitBoundsChecks);
        if use_trap_handler {
            if memory.is_memory64() {
                let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapMemOutOfBounds);
                // Bounds check `index` against `max_mem_size - end_offset`, such that
                // at runtime `index + end_offset` will be < `max_mem_size`, where the
                // trap handler can handle out-of-bound accesses.
                self.asm.set_trap_on_oob_mem64(index_ptrsize, MAX_MEMORY64_SIZE.wrapping_sub(end_offset), trap.label());
            }
            // With trap handlers we should not have a register pair as input (we
            // would only return the lower half).
            rt::dcheck!(index.is_gp());
            return index_ptrsize;
        }
        pinned.set(index_ptrsize);
        // Convert the index to ptrsize, bounds-checking the high word on 32-bit
        // systems for memory64.
        if !memory.is_memory64() {
            self.asm.emit_u32_to_uintptr(index_ptrsize, index_ptrsize);
        } else if SYSTEM_POINTER_SIZE == INT32_SIZE {
            rt::dcheck!(MAX_UINT32 as usize >= memory.max_memory_size);
            let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapMemOutOfBounds);
            self.asm.emit_cond_jump(
                Condition::NOT_ZERO_,
                trap.label(),
                ValueKind::I32,
                index.high_gp(),
                NO_REG,
                *trap.frozen(),
            );
        }
        // Note that allocating the registers here before creating the trap label is
        // needed to prevent the tagged bits for the ool safe point to be
        // invalidated!
        let end_offset_reg =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        let mem_size = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        // TODO(13957): Clamp the loaded memory size to a safe value.
        if memory.index == 0 {
            self.asm.load_from_instance(
                mem_size.gp(),
                self.load_instance_into_register(pinned, mem_size.gp()),
                WasmTrustedInstanceData::MEMORY0_SIZE_OR_ADDRESS_OFFSET as i32,
                assert_field_size::<8>::SIZE,
            );
        } else {
            const {
                assert!(
                    WasmTrustedInstanceData::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET_END as i32 + 1
                        - WasmTrustedInstanceData::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32
                        == TAGGED_SIZE,
                    "field in WasmTrustedInstanceData does not have the expected size"
                )
            };
            self.asm.load_protected_pointer(
                mem_size.gp(),
                self.load_instance_into_register(pinned, mem_size.gp()),
                WasmTrustedInstanceData::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32,
            );
            let buffer_offset = ByteArray::offset_of_data_start()
                .wrapping_sub(HEAP_OBJECT_TAG)
                .wrapping_add(SYSTEM_POINTER_SIZE.wrapping_mul((memory.index as i32).wrapping_mul(2).wrapping_add(1)));
            self.asm.load_full_pointer(mem_size.gp(), mem_size.gp(), buffer_offset);
        }
        if *memory.is_shared.to_ref() {
            // mem_size holds the address of the atomic byte_length; dereference it.
            self.asm.load_full_pointer(mem_size.gp(), mem_size.gp(), 0);
        }
        // {for_debugging} needs spill slots in out of line code.
        let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapMemOutOfBounds);
        self.asm.load_constant(end_offset_reg, WasmValue::for_uint_ptr(end_offset));
        // If the end offset is larger than the smallest memory, dynamically check
        // the end offset against the actual memory size, which is not known at
        // compile time. Otherwise, only one check is required (see below).
        if end_offset > memory.min_memory_size {
            self.asm.emit_cond_jump(
                Condition::UNSIGNED_GREATER_THAN_EQUAL,
                trap.label(),
                INT_PTR_KIND,
                end_offset_reg.gp(),
                mem_size.gp(),
                *trap.frozen(),
            );
        }
        // Just reuse the end_offset register for computing the effective size
        // (which is >= 0 because of the check above).
        let effective_size_reg = end_offset_reg;
        self.asm.emit_ptrsize_sub(effective_size_reg.gp(), mem_size.gp(), end_offset_reg.gp());
        self.asm.emit_cond_jump(
            Condition::UNSIGNED_GREATER_THAN_EQUAL,
            trap.label(),
            INT_PTR_KIND,
            index_ptrsize,
            effective_size_reg.gp(),
            *trap.frozen(),
        );
        index_ptrsize
    }

    #[inline]
    pub unsafe fn alignment_check_mem(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        access_size: u32,
        offset: usize,
        index: Register,
        pinned: LiftoffRegList,
    ) {
        rt::dcheck!(0 != access_size);
        // For access_size 1 there is no minimum alignment.
        if access_size == 1 {
            return;
        }
        let address = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned).gp();
        let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapUnalignedAccess);
        let align_mask = access_size.wrapping_sub(1);
        if (offset & align_mask as usize) == 0 {
            // If {offset} is aligned, we can produce faster code.

            // TODO(ahaas): On Intel, the "test" instruction implicitly computes the
            // AND of two operands. We could introduce a new variant of
            // {emit_cond_jump} to use the "test" instruction without the "and" here.
            // Then we can also avoid using the temp register here.
            self.asm.emit_i32_andi(address, index, align_mask as i32);
            self.asm.emit_cond_jump(
                Condition::NOT_EQUAL,
                trap.label(),
                ValueKind::I32,
                address,
                NO_REG,
                *trap.frozen(),
            );
        } else {
            // For alignment checks we only look at the lower 32-bits in {offset}.
            self.asm.emit_i32_addi(address, index, offset as i32);
            self.asm.emit_i32_andi(address, address, align_mask as i32);
            self.asm.emit_cond_jump(
                Condition::NOT_EQUAL,
                trap.label(),
                ValueKind::I32,
                address,
                NO_REG,
                *trap.frozen(),
            );
        }
    }

    #[inline]
    pub unsafe fn trace_global_operation(&self, global_index: u32, is_store: bool, position: i32) {
        self.asm.spill_all_registers();
        let pinned = LiftoffRegList::new();
        let info = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.asm.allocate_stack_slot(info.gp(), size_of::<GlobalTracingInfo>() as u32);
        let data = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.asm.load_constant(data, {
            rt::local!(v = WasmValue::construct_from_u32(global_index));
            *v
        });
        self.asm.store(
            info.gp(),
            NO_REG,
            offset_of!(GlobalTracingInfo, global_index),
            data,
            StoreType::new(StoreTypeValue::I32Store),
            pinned,
            Ptr::null(),
            false,
            false,
        );
        self.asm.load_constant(data, {
            rt::local!(v = WasmValue::construct_from_i32(if is_store { 1 } else { 0 }));
            *v
        });
        self.asm.store(
            info.gp(),
            NO_REG,
            offset_of!(GlobalTracingInfo, is_store),
            data,
            StoreType::new(StoreTypeValue::I32Store8),
            pinned,
            Ptr::null(),
            false,
            false,
        );
        // DCHECK_EQ(0, descriptor.get_stack_parameter_count());
        // DCHECK_EQ(1, descriptor.get_register_parameter_count());
        let param_reg = StaticCallInterfaceDescriptor::<WasmTraceGlobalDescriptor>::get_register_parameter(0);
        if info.gp().ne(param_reg.base) {
            self.asm.move_(param_reg, info.gp(), INT_PTR_KIND);
        }
        self.source_position_table_builder.add_position(
            self.asm.pc_offset() as usize,
            SourcePosition::new(position, SourcePosition::NOT_INLINED),
            false,
            true,
        );
        self.asm.call_builtin(builtin::WasmTraceGlobal);
        self.define_safepoint(0);
        self.asm.deallocate_stack_slot(size_of::<GlobalTracingInfo>() as u32);
    }

    #[inline]
    pub unsafe fn trace_memory_operation(
        &self,
        is_store: bool,
        mem_index: u32,
        rep: MachineRepresentation,
        index: Register,
        offset: usize,
        position: i32,
    ) {
        // DCHECK(v8_flags.trace_wasm_memory);
        // Before making the runtime call, spill all cache registers.
        self.asm.spill_all_registers();
        let pinned = LiftoffRegList::new();
        if index.ne(NO_REG.base) {
            pinned.set(index);
        }
        // Get one register for computing the effective offset (offset + index).
        let effective_offset =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        let memory = self.env.module.memories.index(mem_index as usize);
        if memory.is_memory64() && !NEED_I64_REG_PAIR {
            self.asm.load_constant(effective_offset, {
                rt::local!(v = WasmValue::construct_from_usize(offset));
                *v
            });
            if index.ne(NO_REG.base) {
                self.asm.emit_i64_add(effective_offset, effective_offset, LiftoffRegister::new(index));
            }
        } else {
            // The offset is actually a 32-bits number when 'kNeedI64RegPair'
            // is true, so we just do 32-bits operations on it under memory64.
            rt::dcheck!(MAX_UINT32 as usize >= offset);
            self.asm.load_constant(effective_offset, {
                rt::local!(v = WasmValue::construct_from_u32(offset as u32));
                *v
            });
            if index.ne(NO_REG.base) {
                self.asm.emit_i32_add(effective_offset.gp(), effective_offset.gp(), index);
            }
        }
        // Get a register to hold the stack slot for MemoryTracingInfo.
        let info = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        // Allocate stack slot for MemoryTracingInfo.
        self.asm.allocate_stack_slot(info.gp(), size_of::<MemoryTracingInfo>() as u32);
        // Reuse the {effective_offset} register for all information to be stored in
        // the MemoryTracingInfo struct.
        let data = effective_offset;
        // Now store all information into the MemoryTracingInfo struct.
        if SYSTEM_POINTER_SIZE == 8 && !memory.is_memory64() {
            // Zero-extend the effective offset to u64.
            check!(
                self.asm.emit_type_conversion(EXPR_I64_U_CONVERT_I32, data, effective_offset, Ptr::null()),
                c"__ emit_type_conversion(kExprI64UConvertI32, data, effective_offset, nullptr)"
            );
        }
        self.asm.store(
            info.gp(),
            NO_REG,
            offset_of!(MemoryTracingInfo, offset),
            data,
            StoreType::new(if SYSTEM_POINTER_SIZE == 8 { StoreTypeValue::I64Store } else { StoreTypeValue::I32Store }),
            pinned,
            Ptr::null(),
            false,
            false,
        );
        self.asm.load_constant(data, {
            rt::local!(v = WasmValue::construct_from_u32(mem_index));
            *v
        });
        self.asm.store(
            info.gp(),
            NO_REG,
            offset_of!(MemoryTracingInfo, mem_index),
            data,
            StoreType::new(StoreTypeValue::I32Store),
            pinned,
            Ptr::null(),
            false,
            false,
        );
        self.asm.load_constant(data, {
            rt::local!(v = WasmValue::construct_from_i32(if is_store { 1 } else { 0 }));
            *v
        });
        self.asm.store(
            info.gp(),
            NO_REG,
            offset_of!(MemoryTracingInfo, is_store),
            data,
            StoreType::new(StoreTypeValue::I32Store8),
            pinned,
            Ptr::null(),
            false,
            false,
        );
        self.asm.load_constant(data, {
            rt::local!(v = WasmValue::construct_from_i32(rep as i32));
            *v
        });
        self.asm.store(
            info.gp(),
            NO_REG,
            offset_of!(MemoryTracingInfo, mem_rep),
            data,
            StoreType::new(StoreTypeValue::I32Store8),
            pinned,
            Ptr::null(),
            false,
            false,
        );
        // DCHECK_EQ(0, descriptor.get_stack_parameter_count());
        // DCHECK_EQ(1, descriptor.get_register_parameter_count());
        let param_reg = StaticCallInterfaceDescriptor::<WasmTraceMemoryDescriptor>::get_register_parameter(0);
        if info.gp().ne(param_reg.base) {
            self.asm.move_(param_reg, info.gp(), INT_PTR_KIND);
        }
        self.source_position_table_builder.add_position(
            self.asm.pc_offset() as usize,
            SourcePosition::new(position, SourcePosition::NOT_INLINED),
            false,
            true,
        );
        self.asm.call_builtin(builtin::WasmTraceMemory);
        self.define_safepoint(0);
        self.asm.deallocate_stack_slot(size_of::<MemoryTracingInfo>() as u32);
    }

    #[inline]
    pub unsafe fn index_statically_in_bounds(
        &self,
        memory: Ptr<WasmMemory>,
        index_slot: LiftoffVarState,
        access_size: i32,
        offset: Ptr<usize>,
    ) -> bool {
        if !index_slot.is_const() {
            return false;
        }
        // memory64: Sign-extend to restore the original index value.
        // memory32: Zero-extend the 32 bit value.
        let index: usize =
            if memory.is_memory64() { index_slot.i32_const() as usize } else { index_slot.i32_const() as u32 as usize };
        let effective_offset = index.wrapping_add(*offset);
        // overflow
        if effective_offset < index
            || !is_in_bounds_usize(effective_offset, access_size as usize, memory.min_memory_size)
        {
            return false;
        }
        *offset.m() = effective_offset;
        true
    }

    #[inline]
    pub unsafe fn index_statically_in_bounds_and_aligned(
        &self,
        memory: Ptr<WasmMemory>,
        index_slot: LiftoffVarState,
        access_size: i32,
        offset: Ptr<usize>,
    ) -> bool {
        let mut new_offset = *offset;
        if self.index_statically_in_bounds(memory, index_slot, access_size, new_offset.p())
            && is_aligned_usize_i32(new_offset, access_size)
        {
            *offset.m() = new_offset;
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn get_memory_start(&self, memory_index: i32, pinned: LiftoffRegList) -> Register {
        if memory_index == self.asm.cache_state_mut().cached_mem_index {
            let memory_start = self.asm.cache_state_mut().cached_mem_start;
            // DCHECK_NE(no_reg, memory_start);
            return memory_start;
        }
        self.get_memory_start_slow(memory_index, pinned)
    }

    #[inline(never)]
    pub unsafe fn get_memory_start_slow(&self, memory_index: i32, pinned: LiftoffRegList) -> Register {
        // This method should only be called if we cannot use the cached memory
        // start.
        rt::dcheck!(memory_index != self.asm.cache_state_mut().cached_mem_index);
        self.asm.cache_state_mut().clear_cached_mem_start_register();
        let memory_start = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned).gp();
        let instance_data = self.load_instance_into_register(pinned, memory_start);
        self.asm.load_memory_start(memory_start, instance_data, memory_index);
        self.asm.cache_state_mut().set_mem_start_cache_register(memory_start, memory_index);
        memory_start
    }

    #[inline]
    pub unsafe fn load_mem(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        mut type_: LoadType,
        imm: Ptr<MemoryAccessImmediate>,
        index_val: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        rt::dcheck!(type_.value_type().base.kind() == result.type_.base.kind());
        let mut needs_f16_to_f32_conv = false;
        if matches!(type_.value(), LoadTypeValue::F32LoadF16) && !self.asm.supports_f16_mem_access() {
            needs_f16_to_f32_conv = true;
            type_ = LoadType::new(LoadTypeValue::I32Load16U);
        }
        let kind = type_.value_type().kind();
        if !self.check_supported_type(decoder, kind, c"load".p()) {
            return;
        }
        let mut offset = imm.offset;
        let mut index = NO_REG;
        let rc = reg_class_for(kind);
        // Only look at the slot, do not pop it yet (will happen in pop_to_register
        // below, if this is not a statically-in-bounds index).
        let index_slot = self.asm.cache_state_mut().stack_state.back_mut();
        rt::dcheck!(index_val.type_.base.kind() == index_slot.kind());
        let i64_offset = imm.memory.is_memory64();
        rt::dcheck!(if i64_offset { ValueKind::I64 } else { ValueKind::I32 } == index_slot.kind());
        if self.index_statically_in_bounds(imm.memory, *index_slot, type_.size() as i32, offset.p()) {
            self.asm.cache_state_mut().stack_state.pop_back(1);
            let pinned = LiftoffRegList::new();
            let mem = pinned.set(self.get_memory_start(imm.mem_index as i32, pinned));
            let value = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(rc, pinned));
            self.asm.load(value, mem, NO_REG, offset, type_, Ptr::null(), true, i64_offset, false);
            if needs_f16_to_f32_conv {
                let mut dst = self.asm.get_unused_register_reg_class(RegClass::FpReg, LiftoffRegList::new());
                let conv_ref = ExternalReference::wasm_float16_to_float32();
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::F32,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I16, value, 0)]),
                    conv_ref,
                );
                self.asm.push_register(ValueKind::F32, dst);
            } else {
                self.asm.push_register(kind, value);
            }
        } else {
            let full_index = self.asm.pop_to_register(LiftoffRegList::new());
            index = self.bounds_check_mem(
                decoder,
                imm.memory,
                type_.size() as u32,
                offset,
                full_index,
                LiftoffRegList::new(),
                ForceCheck::DontForceCheck,
                LiftoffCompilerAlignmentCheck::DontCheckAlignment,
            );
            let pinned = LiftoffRegList::with_regs(index);
            // Load the memory start address only now to reduce register pressure
            // (important on ia32).
            let mem = pinned.set(self.get_memory_start(imm.mem_index as i32, pinned));
            let value = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(rc, pinned));
            let mut trapping_load_pc: u32 = 0;
            self.asm.load(value, mem, index, offset, type_, trapping_load_pc.p(), true, i64_offset, false);
            if matches!(imm.memory.bounds_checks, BoundsCheckStrategy::TrapHandler) {
                self.register_trapping_instruction(decoder, trapping_load_pc);
            }
            if needs_f16_to_f32_conv {
                let mut dst = self.asm.get_unused_register_reg_class(RegClass::FpReg, LiftoffRegList::new());
                let conv_ref = ExternalReference::wasm_float16_to_float32();
                self.generate_c_call_with_stack_buffer(
                    dst.p(),
                    ValueKind::Void,
                    ValueKind::F32,
                    initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I16, value, 0)]),
                    conv_ref,
                );
                self.asm.push_register(ValueKind::F32, dst);
            } else {
                self.asm.push_register(kind, value);
            }
        }
        if V8_FLAGS.trace_wasm_memory.to_value() {
            self.trace_memory_operation(
                false,
                imm.mem_index,
                type_.mem_type().representation(),
                index,
                offset,
                decoder.position(),
            );
        }
    }

    #[inline]
    pub unsafe fn load_transform(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        type_: LoadType,
        transform: LoadTransformationKind,
        imm: Ptr<MemoryAccessImmediate>,
        index_val: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        check!(
            self.check_supported_type(decoder, ValueKind::S128, c"LoadTransform".p()),
            c"CheckSupportedType(decoder, kS128, \"LoadTransform\")"
        );
        let full_index = self.asm.pop_to_register(LiftoffRegList::new());
        // For load splats and load zero, LoadType is the size of the load, and for
        // load extends, LoadType is the size of the lane, and it always loads 8
        // bytes.
        let access_size =
            if matches!(transform, LoadTransformationKind::Extend) { 8i32 } else { type_.size() as i32 } as u32;
        let index = self.bounds_check_mem(
            decoder,
            imm.memory,
            access_size,
            imm.offset,
            full_index,
            LiftoffRegList::new(),
            ForceCheck::DontForceCheck,
            LiftoffCompilerAlignmentCheck::DontCheckAlignment,
        );
        let offset = imm.offset;
        let pinned = LiftoffRegList::with_regs(index);
        let addr = self.get_memory_start(imm.mem_index as i32, pinned);
        let value = self.asm.get_unused_register_reg_class(reg_class_for(ValueKind::S128), LiftoffRegList::new());
        let mut trapping_load_pc: u32 = 0;
        let i64_offset = imm.memory.is_memory64();
        self.asm.load_transform(value, addr, index, offset, type_, transform, trapping_load_pc.p(), i64_offset);
        if matches!(imm.memory.bounds_checks, BoundsCheckStrategy::TrapHandler) {
            self.register_trapping_instruction(decoder, trapping_load_pc);
        }
        self.asm.push_register(ValueKind::S128, value);
        if V8_FLAGS.trace_wasm_memory.to_value() {
            // Again load extend is different.
            let mem_rep: MachineRepresentation = if matches!(transform, LoadTransformationKind::Extend) {
                MachineRepresentation::Word64
            } else {
                type_.mem_type().representation()
            };
            self.trace_memory_operation(false, imm.mem_index, mem_rep, index, offset, decoder.position());
        }
    }

    #[inline]
    pub unsafe fn load_lane(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        type_: LoadType,
        _value: Ptr<ValueBaseNoValidationTag>,
        _index: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<MemoryAccessImmediate>,
        laneidx: u8,
        _result: Ptr<ValueBaseNoValidationTag>,
    ) {
        if !self.check_supported_type(decoder, ValueKind::S128, c"LoadLane".p()) {
            return;
        }
        let pinned = LiftoffRegList::new();
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(LiftoffRegList::new()));
        let full_index = self.asm.pop_to_register(LiftoffRegList::new());
        let index = self.bounds_check_mem(
            decoder,
            imm.memory,
            type_.size() as u32,
            imm.offset,
            full_index,
            pinned,
            ForceCheck::DontForceCheck,
            LiftoffCompilerAlignmentCheck::DontCheckAlignment,
        );
        let i64_offset = imm.memory.is_memory64();
        rt::dcheck!(if i64_offset { ValueKind::I64 } else { ValueKind::I32 } == _index.type_.base.kind());
        let offset = imm.offset;
        pinned.set(index);
        let addr = self.get_memory_start(imm.mem_index as i32, pinned);
        let result = self.asm.get_unused_register_reg_class(reg_class_for(ValueKind::S128), LiftoffRegList::new());
        let mut trapping_load_pc: u32 = 0;
        self.asm.load_lane(result, value, addr, index, offset, type_, laneidx, trapping_load_pc.p(), i64_offset);
        if matches!(imm.memory.bounds_checks, BoundsCheckStrategy::TrapHandler) {
            self.register_trapping_instruction(decoder, trapping_load_pc);
        }
        self.asm.push_register(ValueKind::S128, result);
        if V8_FLAGS.trace_wasm_memory.to_value() {
            self.trace_memory_operation(
                false,
                imm.mem_index,
                type_.mem_type().representation(),
                index,
                offset,
                decoder.position(),
            );
        }
    }

    #[inline]
    pub unsafe fn store_mem(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        mut type_: StoreType,
        imm: Ptr<MemoryAccessImmediate>,
        index_val: Ptr<ValueBaseNoValidationTag>,
        value_val: Ptr<ValueBaseNoValidationTag>,
    ) {
        let kind = type_.value_type().kind();
        rt::dcheck!(kind == value_val.type_.base.kind());
        if !self.check_supported_type(decoder, kind, c"store".p()) {
            return;
        }
        let pinned = LiftoffRegList::new();
        // Where the architecture has an immediate store form, store an integer or
        // float constant directly instead of materializing it in a register first.
        // Liftoff keeps 64-bit constants as sign-extended 32-bit values.
        let value = self.asm.pop_var_state();
        if !value.is_const() || !LiftoffAssembler::can_store_const(type_, value.i32_const()) {
            let reg = pinned.set_liftoff_register(self.asm.load_to_register(value, pinned));
            value.make_register(reg);
        }
        if matches!(type_.value(), StoreTypeValue::F32StoreF16) && !self.asm.supports_f16_mem_access() {
            type_ = StoreType::new(StoreTypeValue::I32Store16);
            // {value} was loaded into an FP register above, so it cannot alias with
            // {i16}.
            rt::dcheck!(matches!(kind, ValueKind::F32));
            rt::dcheck!(value.is_reg());
            let mut i16_ = pinned
                .set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::new()));
            let conv_ref = ExternalReference::wasm_float32_to_float16();
            self.generate_c_call_with_stack_buffer(
                i16_.p(),
                ValueKind::Void,
                ValueKind::I16,
                initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F32, value.reg(), 0)]),
                conv_ref,
            );
            value.make_register(i16_);
        }
        let mut offset = imm.offset;
        let mut index = NO_REG;
        let index_slot = self.asm.cache_state_mut().stack_state.back_mut();
        rt::dcheck!(index_val.type_.base.kind() == index_slot.kind());
        let i64_offset = imm.memory.is_memory64();
        rt::dcheck!(if i64_offset { ValueKind::I64 } else { ValueKind::I32 } == index_val.type_.base.kind());
        if self.index_statically_in_bounds(imm.memory, *index_slot, type_.size() as i32, offset.p()) {
            self.asm.cache_state_mut().stack_state.pop_back(1);
            let mem = pinned.set(self.get_memory_start(imm.mem_index as i32, pinned));
            if value.is_const() {
                self.asm.store_const(mem, NO_REG, offset, value.i32_const(), type_, Ptr::null(), i64_offset);
            } else {
                self.asm.store(mem, NO_REG, offset, value.reg(), type_, pinned, Ptr::null(), true, i64_offset);
            }
        } else {
            let full_index = self.asm.pop_to_register(pinned);
            let force_check: ForceCheck = if V8_FLAGS.wasm_partial_oob_writes_are_noops.to_value() || type_.size() == 1
            {
                ForceCheck::DontForceCheck
            } else {
                ForceCheck::DoForceCheck
            };
            index = self.bounds_check_mem(
                decoder,
                imm.memory,
                type_.size(),
                imm.offset,
                full_index,
                pinned,
                force_check,
                LiftoffCompilerAlignmentCheck::DontCheckAlignment,
            );
            pinned.set(index);
            let mut trapping_store_pc: u32 = 0;
            // Load the memory start address only now to reduce register pressure
            // (important on ia32).
            let mem = pinned.set(self.get_memory_start(imm.mem_index as i32, pinned));
            let outer_pinned = LiftoffRegList::new();
            if V8_FLAGS.trace_wasm_memory.to_value() {
                outer_pinned.set(index);
            }
            if value.is_const() {
                self.asm.store_const(mem, index, offset, value.i32_const(), type_, trapping_store_pc.p(), i64_offset);
            } else {
                self.asm.store(
                    mem,
                    index,
                    offset,
                    value.reg(),
                    type_,
                    outer_pinned,
                    trapping_store_pc.p(),
                    true,
                    i64_offset,
                );
            }
            if matches!(imm.memory.bounds_checks, BoundsCheckStrategy::TrapHandler) {
                self.register_trapping_instruction(decoder, trapping_store_pc);
            }
        }
        if V8_FLAGS.trace_wasm_memory.to_value() {
            self.trace_memory_operation(true, imm.mem_index, type_.mem_rep(), index, offset, decoder.position());
        }
    }

    #[inline]
    pub unsafe fn store_lane(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        type_: StoreType,
        imm: Ptr<MemoryAccessImmediate>,
        _index: Ptr<ValueBaseNoValidationTag>,
        _value: Ptr<ValueBaseNoValidationTag>,
        lane: u8,
    ) {
        if !self.check_supported_type(decoder, ValueKind::S128, c"StoreLane".p()) {
            return;
        }
        let pinned = LiftoffRegList::new();
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(LiftoffRegList::new()));
        let full_index = self.asm.pop_to_register(pinned);
        let force_check: ForceCheck = if V8_FLAGS.wasm_partial_oob_writes_are_noops.to_value() || type_.size() == 1 {
            ForceCheck::DontForceCheck
        } else {
            ForceCheck::DoForceCheck
        };
        let index = self.bounds_check_mem(
            decoder,
            imm.memory,
            type_.size(),
            imm.offset,
            full_index,
            pinned,
            force_check,
            LiftoffCompilerAlignmentCheck::DontCheckAlignment,
        );
        let i64_offset = imm.memory.is_memory64();
        rt::dcheck!(if i64_offset { ValueKind::I64 } else { ValueKind::I32 } == _index.type_.base.kind());
        let offset = imm.offset;
        pinned.set(index);
        let addr = pinned.set(self.get_memory_start(imm.mem_index as i32, pinned));
        let mut trapping_store_pc: u32 = 0;
        self.asm.store_lane(addr, index, offset, value, type_, lane, trapping_store_pc.p(), i64_offset);
        if matches!(imm.memory.bounds_checks, BoundsCheckStrategy::TrapHandler) {
            self.register_trapping_instruction(decoder, trapping_store_pc);
        }
        if V8_FLAGS.trace_wasm_memory.to_value() {
            self.trace_memory_operation(true, imm.mem_index, type_.mem_rep(), index, offset, decoder.position());
        }
    }

    #[inline]
    pub unsafe fn current_memory_pages(
        &self,
        p1: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<MemoryIndexImmediate>,
        p3: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let mut mem_size = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        if imm.index == 0 {
            self.asm.load_from_instance(
                mem_size.gp(),
                self.load_instance_into_register(pinned, mem_size.gp()),
                WasmTrustedInstanceData::MEMORY0_SIZE_OR_ADDRESS_OFFSET as i32,
                assert_field_size::<8>::SIZE,
            );
        } else {
            const {
                assert!(
                    WasmTrustedInstanceData::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET_END as i32 + 1
                        - WasmTrustedInstanceData::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32
                        == TAGGED_SIZE,
                    "field in WasmTrustedInstanceData does not have the expected size"
                )
            };
            self.asm.load_protected_pointer(
                mem_size.gp(),
                self.load_instance_into_register(pinned, mem_size.gp()),
                WasmTrustedInstanceData::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32,
            );
            let buffer_offset = ByteArray::offset_of_data_start()
                .wrapping_sub(HEAP_OBJECT_TAG)
                .wrapping_add(SYSTEM_POINTER_SIZE.wrapping_mul((imm.index as i32).wrapping_mul(2).wrapping_add(1)));
            self.asm.load_full_pointer(mem_size.gp(), mem_size.gp(), buffer_offset);
        }
        if *imm.memory.is_shared.to_ref() {
            // The Wasm spec requires memory.size to be atomic seq_cst for shared
            // memory. mem_size holds the address of BackingStore::byte_length.
            let load_type =
                LoadType::new(if SYSTEM_POINTER_SIZE == 8 { LoadTypeValue::I64Load } else { LoadTypeValue::I32Load });
            self.asm.atomic_load(
                mem_size,
                mem_size.gp(),
                NO_REG,
                0,
                load_type,
                Ptr::null(),
                atomic_memory_order::SEQ_CST,
                pinned,
                false,
            );
        }
        // Convert bytes to pages.
        self.asm.emit_ptrsize_shri(mem_size.gp(), mem_size.gp(), WASM_PAGE_SIZE_LOG2 as i32);
        if imm.memory.is_memory64() && NEED_I64_REG_PAIR {
            let high_word =
                self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::with_regs(mem_size));
            // The high word is always 0 on 32-bit systems.
            self.asm.load_constant(high_word, {
                rt::local!(v = WasmValue::construct_from_u32(0));
                *v
            });
            mem_size = LiftoffRegister::for_pair(mem_size.gp(), high_word.gp());
        }
        self.asm.push_register(if imm.memory.is_memory64() { ValueKind::I64 } else { ValueKind::I32 }, mem_size);
    }

    #[inline]
    pub unsafe fn memory_grow(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<MemoryIndexImmediate>,
        value: Ptr<ValueBaseNoValidationTag>,
        result_val: Ptr<ValueBaseNoValidationTag>,
    ) {
        // Pop the input, then spill all cache registers to make the runtime call.
        let pinned = LiftoffRegList::new();
        let mut num_pages = pinned.set_liftoff_register(self.asm.pop_to_register(LiftoffRegList::new()));
        self.fuzzer_charge_steps_liftoff_register(
            decoder,
            num_pages,
            if imm.memory.is_memory64() { ValueKind::I64 } else { ValueKind::I32 },
            pinned,
        );
        self.asm.spill_all_registers();
        let result = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        let mut done = Label::new();
        if imm.memory.is_memory64() {
            // If the high word is not 0, this will always fail (would grow by
            // >=256TB). The int32_t value will be sign-extended below.
            self.asm.load_constant(result, {
                rt::local!(v = WasmValue::construct_from_i32(-1));
                *v
            });
            if NEED_I64_REG_PAIR {
                let all_spilled_anyway = FreezeCacheState::new(self.asm.p());
                self.asm.emit_cond_jump(
                    Condition::NOT_EQUAL,
                    done.p(),
                    ValueKind::I32,
                    num_pages.high_gp(),
                    NO_REG,
                    all_spilled_anyway,
                );
                num_pages = num_pages.low();
            } else {
                let high_word = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned);
                self.asm.emit_i64_shri(high_word, num_pages, 32);
                let all_spilled_anyway = FreezeCacheState::new(self.asm.p());
                self.asm.emit_cond_jump(
                    Condition::NOT_EQUAL,
                    done.p(),
                    ValueKind::I32,
                    high_word.gp(),
                    NO_REG,
                    all_spilled_anyway,
                );
            }
        }
        // DCHECK_EQ(0, descriptor.get_stack_parameter_count());
        // DCHECK_EQ(2, descriptor.get_register_parameter_count());
        // DCHECK_EQ(machine_type(kI32), descriptor.get_parameter_type(0));
        // DCHECK_EQ(machine_type(kI32), descriptor.get_parameter_type(1));
        let num_pages_param_reg = StaticCallInterfaceDescriptor::<WasmMemoryGrowDescriptor>::get_register_parameter(1);
        if num_pages.gp().ne(num_pages_param_reg.base) {
            self.asm.move_(num_pages_param_reg, num_pages.gp(), ValueKind::I32);
        }
        // Load the constant after potentially moving the {num_pages} register to
        // avoid overwriting it.
        let mem_index_param_reg = StaticCallInterfaceDescriptor::<WasmMemoryGrowDescriptor>::get_register_parameter(0);
        self.asm.load_constant(LiftoffRegister::new(mem_index_param_reg), {
            rt::local!(v = WasmValue::construct_from_u32(imm.index));
            *v
        });
        self.asm.call_builtin(builtin::WasmMemoryGrow);
        self.define_safepoint(0);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.maybe_osr();
        if RETURN_REGISTER0.ne(result.gp().base) {
            self.asm.move_(result.gp(), RETURN_REGISTER0, ValueKind::I32);
        }
        self.asm.bind(done.p());
        // Note: The called runtime function will update the
        // {WasmEngine::had_nondeterminism} flag if growing failed
        // nondeterministically. So we do not have to handle this here by looking at
        // the return value.

        if imm.memory.is_memory64() {
            let mut result64 = result;
            if NEED_I64_REG_PAIR {
                result64 = self.asm.get_unused_register_reg_class(RegClass::GP_REG_PAIR, pinned);
            }
            self.asm.emit_type_conversion(EXPR_I64_S_CONVERT_I32, result64, result, Ptr::null());
            self.asm.push_register(ValueKind::I64, result64);
        } else {
            self.asm.push_register(ValueKind::I32, result);
        }
    }

    #[inline]
    pub unsafe fn get_stack_value_types_for_debugging(
        &self,
        ret: Ptr<UniqueArray<ValueType>>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
    ) {
        rt::dcheck!(!matches!(self.for_debugging, ForDebugging::NotForDebugging));
        UniqueArray::new_for_overwrite_usize(ret, decoder.stack_size() as usize);
        let _stack_value_types = rt::guard(ret);
        let mut depth: i32 = 0;
        let range = reversed(ret);
        let begin = range.begin_2();
        let end = range.end_2();
        while iterator::ne(begin, end) {
            let type_ = begin.deref();
            depth = depth.wrapping_add(1);
            *type_.m() = decoder.stack_value(depth as u32).type_;
            begin.inc();
        }
        core::mem::forget(_stack_value_types);
    }

    #[inline]
    pub unsafe fn get_current_debug_side_table_entries(
        &self,
        ret: Ptr<UniqueArray<EntryValue>>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        assume_spilling: AssumeSpilling,
    ) {
        let stack_state = self.asm.cache_state_mut().stack_state.p();
        UniqueArray::new_for_overwrite_usize(ret, stack_state.size());
        let _values = rt::guard(ret);
        let mut index: i32 = 0;
        let mut stack_value_type_ptr = self.stack_value_types_for_debugging.begin();
        // Iterate the operand stack control block by control block, so that we can
        // handle the implicit exception value for try blocks.
        let mut j = decoder.control_depth().wrapping_sub(1) as i32;
        while j >= 0 {
            let control = decoder.control_at(j as u32);
            let next_control: Ptr<LiftoffCompilerControl> =
                if j > 0 { decoder.control_at((j - 1) as u32) } else { Ptr::null() };
            let end_index = if !next_control.is_null() {
                next_control
                    .stack_depth
                    .wrapping_add(self.asm.num_locals())
                    .wrapping_add(next_control.num_exceptions as u32)
            } else {
                self.asm.cache_state_mut().stack_height()
            } as i32;
            let mut exception_on_stack = control.is_try_catch() || control.is_try_catchall();
            while index < end_index {
                let slot = stack_state.index_mut(index as usize);
                let value = ret.index(index as usize);
                value.m().module = decoder.module;
                value.m().index = index;
                if exception_on_stack {
                    value.m().type_ = WASM_ANY_REF.as_non_null().to_value_type();
                    exception_on_stack = false;
                } else if index < self.asm.num_locals() as i32 {
                    value.m().type_ = WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::local_type(
                        &*decoder,
                        index as u32,
                    );
                } else {
                    // DCHECK_LT(stack_value_type_ptr, stack_value_types_for_debugging.end());
                    value.m().type_ = *stack_value_type_ptr;
                    stack_value_type_ptr = stack_value_type_ptr.add(1);
                }
                // DCHECK(CompatibleStackSlotTypes(slot.kind(), value.type.kind()));
                let on = slot.loc();
                match on {
                    LiftoffVarStateLocation::IntConst => {
                        value.m().storage = EntryStorage::Constant;
                        value.m().i32_const = slot.i32_const();
                    }
                    LiftoffVarStateLocation::Register | LiftoffVarStateLocation::Stack => 'switch: {
                        if on == LiftoffVarStateLocation::Register {
                            rt::dcheck!(!matches!(assume_spilling, AssumeSpilling::DidSpill));
                            if matches!(assume_spilling, AssumeSpilling::AllowRegisters) {
                                value.m().storage = EntryStorage::Register;
                                *value.reg_code().m() = slot.reg().liftoff_code();
                                break 'switch;
                            }
                            rt::dcheck!(matches!(assume_spilling, AssumeSpilling::AssumeSpilling));
                        }
                        value.m().storage = EntryStorage::Stack;
                        *value.stack_offset().m() = (*slot).offset();
                    }
                }
                index += 1;
            }
            j -= 1;
        }
        // DCHECK_EQ(values.size(), index);
        // DCHECK_EQ(stack_value_types_for_debugging.data() + expected_value_stack_size, stack_value_type_ptr);
        core::mem::forget(_values);
    }

    /// Call this after emitting a runtime call that can show up in a stack trace
    /// (e.g. because it can trap).
    #[inline]
    pub unsafe fn register_debug_side_table_entry(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        assume_spilling: AssumeSpilling,
    ) {
        if self.debug_sidetable_builder.is_null() {
            return;
        }
        rt::temp!(t, UniqueArray<EntryValue>);
        self.debug_sidetable_builder.new_entry(
            self.asm.pc_offset_for_safepoint(),
            Vector::from_span(
                ({
                    self.get_current_debug_side_table_entries(t.p(), decoder, assume_spilling);
                    t.live()
                })
                .as_span(),
            ),
        );
    }

    #[inline]
    pub unsafe fn register_ool_debug_side_table_entry(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        spilling: AssumeSpilling,
    ) -> Ptr<DebugSideTableBuilderEntryBuilder> {
        if self.debug_sidetable_builder.is_null() {
            return Ptr::null();
        }
        rt::temp!(t, UniqueArray<EntryValue>);
        self.debug_sidetable_builder.new_ool_entry(Vector::from_span(
            ({
                self.get_current_debug_side_table_entries(t.p(), decoder, spilling);
                t.live()
            })
            .as_span(),
        ))
    }

    #[inline]
    pub unsafe fn call_direct(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<CallFunctionImmediate>,
        args: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.call_direct_with_call_jump_mode(decoder, imm, args, Ptr::null(), CallJumpMode::Call);
        if !self.prototype_setup_end.is_null() {
            rt::dcheck!(self.prototype_setup_end.pc == Decoder::pc(&*decoder));
            // DCHECK_EQ(0, imm.sig->return_count());
            // Emit the end merge of the if/else split we materialized.
            self.asm.merge_full_stack_with(self.prototype_setup_end.state.p());
            self.asm.cache_state_mut().steal(self.prototype_setup_end.state.p());
            self.asm.bind(self.prototype_setup_end.label.get());
            self.m().prototype_setup_end = Ptr::null(); // Done with this sequence.
        }
    }

    #[inline]
    pub unsafe fn call_indirect(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        index_val: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<CallIndirectImmediate>,
        args: Ptr<ValueBaseNoValidationTag>,
        returns: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.call_indirect_impl(decoder, imm, CallJumpMode::Call);
    }

    #[inline]
    pub unsafe fn call_ref(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        func_ref: ValueBaseNoValidationTag,
        sig: Ptr<FunctionSig>,
        args: Ptr<ValueBaseNoValidationTag>,
        returns: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.call_ref_impl(decoder, func_ref.type_, sig, CallJumpMode::Call);
    }

    #[inline]
    pub unsafe fn return_call(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<CallFunctionImmediate>,
        args: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.tierup_check_on_tail_call(decoder);
        self.call_direct_with_call_jump_mode(decoder, imm, args, Ptr::null(), CallJumpMode::TailCall);
    }

    #[inline]
    pub unsafe fn return_call_indirect(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        index_val: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<CallIndirectImmediate>,
        args: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.tierup_check_on_tail_call(decoder);
        self.call_indirect_impl(decoder, imm, CallJumpMode::TailCall);
    }

    #[inline]
    pub unsafe fn return_call_ref(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        func_ref: Ptr<ValueBaseNoValidationTag>,
        sig: Ptr<FunctionSig>,
        args: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.tierup_check_on_tail_call(decoder);
        self.call_ref_impl(decoder, func_ref.type_, sig, CallJumpMode::TailCall);
    }

    #[inline]
    pub unsafe fn br_on_null(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        ref_object: Ptr<ValueBaseNoValidationTag>,
        depth: u32,
        pass_null_along_branch: bool,
        p5: Ptr<ValueBaseNoValidationTag>,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut cont_false = Label::new();
        let pinned = LiftoffRegList::new();
        let ref_ = pinned.set_liftoff_register(if pass_null_along_branch {
            self.asm.peek_to_register(0, pinned)
        } else {
            self.asm.pop_to_register(pinned)
        });
        let null = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        self.load_null_value_for_compare(null, pinned, ref_object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        self.asm.emit_cond_jump(Condition::NOT_EQUAL, cont_false.p(), ref_object.type_.kind(), ref_.gp(), null, frozen);
        self.br_or_ret(decoder, depth);
        self.asm.bind(cont_false.p());
        if !pass_null_along_branch {
            // We popped the value earlier, must push it back now.
            self.asm.push_register(ValueKind::Ref, ref_);
        }
    }

    #[inline]
    pub unsafe fn br_on_non_null(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        ref_object: Ptr<ValueBaseNoValidationTag>,
        p3: Ptr<ValueBaseNoValidationTag>,
        depth: u32,
        drop_null_on_fallthrough: bool,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut cont_false = Label::new();
        let pinned = LiftoffRegList::new();
        let ref_ = pinned.set_liftoff_register(self.asm.peek_to_register(0, pinned));
        let null = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        self.load_null_value_for_compare(null, pinned, ref_object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        self.asm.emit_cond_jump(Condition::EQUAL, cont_false.p(), ref_object.type_.kind(), ref_.gp(), null, frozen);
        self.br_or_ret(decoder, depth);
        // Drop the reference if we are not branching.
        if drop_null_on_fallthrough {
            self.asm.drop_values(1);
        }
        self.asm.bind(cont_false.p());
    }

    #[inline]
    pub unsafe fn emit_ter_op_with_dst_member(
        &self,
        fn_: rt::MemberFn,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) {
        self.call_emit_fn_member_with_4_args(fn_, dst, src1, src2, src3);
        self.asm.push_register(ValueKind::S128, dst);
    }

    #[inline]
    pub unsafe fn emit_ter_op_with_dst_i32(
        &self,
        fn_: rt::MemberFn,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
        extra_args: i32,
    ) {
        self.call_emit_fn_member_liftoff_register(fn_, dst, src1, src2, src3, extra_args);
        self.asm.push_register(ValueKind::S128, dst);
    }

    #[inline]
    pub unsafe fn emit_ter_op(&self, fn_: rt::MemberFn) {
        let src3 = self.asm.pop_to_register(LiftoffRegList::new());
        let src2 = self.asm.pop_to_register(LiftoffRegList::with_regs(src3));
        let src1 = self.asm.pop_to_register(LiftoffRegList::with_regs_3(src3, src2));
        // Reusing src1 and src2 will complicate codegen for select for some
        // backend, so we allow only reusing src3 (the mask), and pin src1 and src2.
        // Additionally, only reuse src3 if it does not alias src1/src2,
        // otherwise dst will also alias it src1/src2.
        let dst: LiftoffRegister = if src2.eq(src3) || src1.eq(src3) {
            self.asm.get_unused_register_reg_class(EMIT_TER_OP_RESULT_RC, LiftoffRegList::with_regs_3(src1, src2))
        } else {
            self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_TER_OP_RESULT_RC,
                initializer_list::of(&[src3]),
                LiftoffRegList::with_regs_3(src1, src2),
            )
        };
        self.emit_ter_op_with_dst_member(fn_, dst, src1, src2, src3);
    }
}

pub const EMIT_TER_OP_RESULT_RC: RegClass = RegClass::FpReg;

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn emit_relaxed_lane_select(&self, lane_width: i32) {
        rt::dcheck!(lane_width == 8 || lane_width == 32 || lane_width == 64);
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            let mask = LiftoffRegister::from_xmm_register(XMM0);
            self.asm.pop_to_fixed_register(mask);
            let src2 = self.asm.pop_to_modifiable_register(LiftoffRegList::with_regs(mask));
            let src1 = self.asm.pop_to_register(LiftoffRegList::with_regs_3(src2, mask));
            self.emit_ter_op_with_dst_i32(
                rt::MemberFn::new(
                    LiftoffAssembler::emit_s128_relaxed_laneselect_plain
                        as unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8, i32),
                ),
                src2,
                src1,
                src2,
                mask,
                lane_width,
            );
            return;
        }
        let pinned = LiftoffRegList::new();
        let mask = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let src2 = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let src1 = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let dst = self.asm.get_unused_register_reg_class_liftoff_register(
            reg_class_for(ValueKind::S128),
            initializer_list::new(),
            pinned,
        );
        self.emit_ter_op_with_dst_i32(
            rt::MemberFn::new(
                LiftoffAssembler::emit_s128_relaxed_laneselect_plain
                    as unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8, i32),
            ),
            dst,
            src1,
            src2,
            mask,
            lane_width,
        );
    }

    #[inline]
    pub unsafe fn emit_simd_shift_op(&self, fn_: rt::MemberFn, fn_imm: rt::MemberFn) {
        let rhs_slot = *self.asm.cache_state_mut().stack_state.back_mut();
        // Check if the RHS is an immediate.
        if rhs_slot.is_const() {
            self.asm.cache_state_mut().stack_state.pop_back(1);
            let imm = rhs_slot.i32_const();
            let operand = self.asm.pop_to_register(LiftoffRegList::new());
            let dst = self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_SIMD_SHIFT_OP_RESULT_RC,
                initializer_list::of(&[operand]),
                LiftoffRegList::new(),
            );
            self.call_emit_fn_member_i32_2(fn_imm, dst, operand, imm);
            self.asm.push_register(ValueKind::S128, dst);
        } else {
            let count = self.asm.pop_to_register(LiftoffRegList::new());
            let operand = self.asm.pop_to_register(LiftoffRegList::new());
            let dst = self.asm.get_unused_register_reg_class_liftoff_register(
                EMIT_SIMD_SHIFT_OP_RESULT_RC,
                initializer_list::of(&[operand]),
                LiftoffRegList::new(),
            );
            self.call_emit_fn_member_with_3_args_3(fn_, dst, operand, count);
            self.asm.push_register(ValueKind::S128, dst);
        }
    }
}

pub const EMIT_SIMD_SHIFT_OP_RESULT_RC: RegClass = RegClass::FpReg;

pub const EMIT_SIMD_FLOAT_ROUNDING_OP_WITH_C_FALLBACK_RC: RegClass = RegClass::FpReg;

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn emit_simd_float_bin_op_with_c_fallback_i16(
        &self,
        emit_fn: rt::MemberFn,
        ext_ref: Option<unsafe fn() -> ExternalReference>,
    ) {
        let mut src2 = self.asm.pop_to_register(LiftoffRegList::new());
        let mut src1 = self.asm.pop_to_register(LiftoffRegList::with_regs(src2));
        let mut dst = self.asm.get_unused_register_reg_class_liftoff_register(
            EMIT_SIMD_FLOAT_BIN_OP_WITH_C_FALLBACK_RC,
            initializer_list::of(&[src1, src2]),
            LiftoffRegList::new(),
        );
        swap_mut(src1.p(), src2.p());
        if !emit_fn.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool, _>(self.asm.p())(
            emit_fn.adjust(self.asm.p()).raw(),
            rt::same_bytes(dst),
            rt::same_bytes(src1),
            rt::same_bytes(src2),
        ) {
            // Return v128 via stack for ARM.
            self.generate_c_call_with_stack_buffer(
                dst.p(),
                ValueKind::Void,
                ValueKind::S128,
                initializer_list::of(&[
                    LiftoffVarState::with_value(ValueKind::S128, src1, 0),
                    LiftoffVarState::with_value(ValueKind::S128, src2, 0),
                ]),
                rt::known(ext_ref)(),
            );
        }
        self.asm.push_register(ValueKind::S128, dst);
    }
}

pub const EMIT_SIMD_FLOAT_BIN_OP_WITH_C_FALLBACK_RC: RegClass = RegClass::FpReg;

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn emit_simd_fma_op_with_c_fallback(
        &self,
        emit_fn: rt::MemberFn,
        ext_ref: Option<unsafe fn() -> ExternalReference>,
    ) {
        let pinned = LiftoffRegList::new();
        let src3 = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let src2 = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let src1 = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let mut dst =
            self.asm.get_unused_register_reg_class(EMIT_SIMD_FMA_OP_WITH_C_FALLBACK_DST_RC, LiftoffRegList::new());
        if !emit_fn.get::<unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8) -> bool, _>(self.asm.p())(
            emit_fn.adjust(self.asm.p()).raw(),
            rt::same_bytes(dst),
            rt::same_bytes(src1),
            rt::same_bytes(src2),
            rt::same_bytes(src3),
        ) {
            // Return v128 via stack for ARM.
            self.generate_c_call_with_stack_buffer(
                dst.p(),
                ValueKind::Void,
                ValueKind::S128,
                initializer_list::of(&[
                    LiftoffVarState::with_value(ValueKind::S128, src1, 0),
                    LiftoffVarState::with_value(ValueKind::S128, src2, 0),
                    LiftoffVarState::with_value(ValueKind::S128, src3, 0),
                ]),
                rt::known(ext_ref)(),
            );
        }
        self.asm.push_register(ValueKind::S128, dst);
    }
}

pub const EMIT_SIMD_FMA_OP_WITH_C_FALLBACK_DST_RC: RegClass = RegClass::FpReg;

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn simd_op(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
        p3: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
    ) {
        check!(CpuFeatures::supports_simd128(), c"CpuFeatures::SupportsSimd128()");
        match opcode {
            EXPR_I8X16_SWIZZLE => {
                self.emit_i8x16_swizzle(false);
            }
            EXPR_I8X16_RELAXED_SWIZZLE => {
                self.emit_i8x16_swizzle(true);
            }
            EXPR_I8X16_POPCNT => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i8x16_popcnt_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I8X16_SPLAT => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::GpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i8x16_splat_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I16X8_SPLAT => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::GpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_splat_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_SPLAT => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::GpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_splat_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I64X2_SPLAT => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::GpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_splat_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F16X8_SPLAT => {
                let emit_with_c_fallback = move |dst: LiftoffRegister, src: LiftoffRegister| {
                    if self.asm.emit_f16x8_splat(dst, src) {
                        return;
                    }
                    let mut value = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::new());
                    let conv_ref = ExternalReference::wasm_float32_to_float16();
                    self.generate_c_call_with_stack_buffer(
                        value.p(),
                        ValueKind::Void,
                        ValueKind::I16,
                        initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F32, src, 0)]),
                        conv_ref,
                    );
                    self.asm.emit_i16x8_splat(dst, value);
                };
                self.emit_un_op_void_closure::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }>(
                    emit_with_c_fallback,
                );
            }
            EXPR_F32X4_SPLAT => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32x4_splat_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F64X2_SPLAT => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64x2_splat_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I8X16_EQ => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_eq_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_NE => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_ne_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_LT_S => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i8x16_gt_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I8X16_LT_U => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i8x16_gt_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I8X16_GT_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_gt_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_GT_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_gt_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_LE_S => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i8x16_ge_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I8X16_LE_U => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i8x16_ge_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I8X16_GE_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_ge_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_GE_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_ge_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_EQ => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_eq_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_NE => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_ne_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_LT_S => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i16x8_gt_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I16X8_LT_U => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i16x8_gt_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I16X8_GT_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_gt_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_GT_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_gt_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_LE_S => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i16x8_ge_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I16X8_LE_U => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i16x8_ge_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I16X8_GE_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_ge_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_GE_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_ge_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_EQ => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_eq_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_NE => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_ne_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_LT_S => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i32x4_gt_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I32X4_LT_U => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i32x4_gt_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I32X4_GT_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_gt_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_GT_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_gt_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_LE_S => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i32x4_ge_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I32X4_LE_U => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i32x4_ge_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I32X4_GE_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_ge_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_GE_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_ge_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64X2_EQ => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64x2_eq_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64X2_NE => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64x2_ne_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64X2_LT_S => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i64x2_gt_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I64X2_GT_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64x2_gt_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64X2_LE_S => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_i64x2_ge_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_I64X2_GE_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64x2_ge_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F16X8_EQ => {
                self.emit_simd_float_bin_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_eq_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_eq),
                );
            }
            EXPR_F16X8_NE => {
                self.emit_simd_float_bin_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_ne_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_ne),
                );
            }
            EXPR_F16X8_LT => {
                self.emit_simd_float_bin_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_lt_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_lt),
                );
            }
            EXPR_F16X8_GT => {
                self.emit_simd_float_bin_op_with_c_fallback_i16(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_lt_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_lt),
                );
            }
            EXPR_F16X8_LE => {
                self.emit_simd_float_bin_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_le_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_le),
                );
            }
            EXPR_F16X8_GE => {
                self.emit_simd_float_bin_op_with_c_fallback_i16(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_le_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_le),
                );
            }
            EXPR_F32X4_EQ => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_eq_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F32X4_NE => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_ne_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F32X4_LT => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_lt_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F32X4_GT => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32x4_lt_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F32X4_LE => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_le_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F32X4_GE => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32x4_le_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F64X2_EQ => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_eq_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_NE => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_ne_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_LT => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_lt_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_GT => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64x2_lt_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_F64X2_LE => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_le_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_GE => {
                self.emit_bin_op_s128(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64x2_le_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                ));
            }
            EXPR_S128_NOT => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_s128_not_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_S128_AND => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_s128_and_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_S128_OR => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_s128_or_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_S128_XOR => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_s128_xor_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_S128_SELECT => {
                self.emit_ter_op(rt::MemberFn::new(
                    LiftoffAssembler::emit_s128_select_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8),
                ));
            }
            EXPR_I8X16_NEG => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i8x16_neg_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_V128_ANY_TRUE => {
                self.emit_un_op::<{ ValueKind::I32 as u8 }, { RegClass::FpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_v128_anytrue_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I8X16_ALL_TRUE => {
                self.emit_un_op::<{ ValueKind::I32 as u8 }, { RegClass::FpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i8x16_alltrue_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I8X16_BIT_MASK => {
                self.emit_un_op::<{ ValueKind::I32 as u8 }, { RegClass::FpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i8x16_bitmask_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I8X16_SHL => {
                self.emit_simd_shift_op(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i8x16_shl_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i8x16_shli_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I8X16_SHR_S => {
                self.emit_simd_shift_op(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i8x16_shr_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i8x16_shri_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I8X16_SHR_U => {
                self.emit_simd_shift_op(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i8x16_shr_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i8x16_shri_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I8X16_ADD => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_add_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_ADD_SAT_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_add_sat_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_ADD_SAT_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_add_sat_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_SUB => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_sub_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_SUB_SAT_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_sub_sat_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_SUB_SAT_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_sub_sat_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_MIN_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_min_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_MIN_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_min_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_MAX_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_max_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_MAX_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_max_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_NEG => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_neg_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I16X8_ALL_TRUE => {
                self.emit_un_op::<{ ValueKind::I32 as u8 }, { RegClass::FpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_alltrue_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I16X8_BIT_MASK => {
                self.emit_un_op::<{ ValueKind::I32 as u8 }, { RegClass::FpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_bitmask_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I16X8_SHL => {
                self.emit_simd_shift_op(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_shl_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_shli_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I16X8_SHR_S => {
                self.emit_simd_shift_op(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_shr_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_shri_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I16X8_SHR_U => {
                self.emit_simd_shift_op(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_shr_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_shri_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I16X8_ADD => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_add_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_ADD_SAT_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_add_sat_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_ADD_SAT_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_add_sat_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_SUB => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_sub_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_SUB_SAT_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_sub_sat_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_SUB_SAT_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_sub_sat_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_MUL => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_mul_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_MIN_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_min_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_MIN_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_min_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_MAX_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_max_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_MAX_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_max_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_S => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_extadd_pairwise_i8x16_s_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I16X8_EXT_ADD_PAIRWISE_I8X16_U => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_extadd_pairwise_i8x16_u_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I16X8_EXT_MUL_LOW_I8X16_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_extmul_low_i8x16_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_EXT_MUL_LOW_I8X16_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_extmul_low_i8x16_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_EXT_MUL_HIGH_I8X16_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_extmul_high_i8x16_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_EXT_MUL_HIGH_I8X16_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_extmul_high_i8x16_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_Q15_MUL_R_SAT_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_q15mulr_sat_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_NEG => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_neg_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_ALL_TRUE => {
                self.emit_un_op::<{ ValueKind::I32 as u8 }, { RegClass::FpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_alltrue_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_BIT_MASK => {
                self.emit_un_op::<{ ValueKind::I32 as u8 }, { RegClass::FpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_bitmask_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_SHL => {
                self.emit_simd_shift_op(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_shl_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_shli_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I32X4_SHR_S => {
                self.emit_simd_shift_op(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_shr_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_shri_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I32X4_SHR_U => {
                self.emit_simd_shift_op(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_shr_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_shri_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I32X4_ADD => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_add_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_SUB => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_sub_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_MUL => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_mul_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_MIN_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_min_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_MIN_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_min_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_MAX_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_max_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_MAX_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_max_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_DOT_I16X8_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_dot_i16x8_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_S => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_extadd_pairwise_i16x8_s_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_EXT_ADD_PAIRWISE_I16X8_U => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_extadd_pairwise_i16x8_u_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_EXT_MUL_LOW_I16X8_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_extmul_low_i16x8_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_EXT_MUL_LOW_I16X8_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_extmul_low_i16x8_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_EXT_MUL_HIGH_I16X8_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_extmul_high_i16x8_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_EXT_MUL_HIGH_I16X8_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i32x4_extmul_high_i16x8_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64X2_NEG => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_neg_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I64X2_ALL_TRUE => {
                self.emit_un_op::<{ ValueKind::I32 as u8 }, { RegClass::FpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_alltrue_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I64X2_SHL => {
                self.emit_simd_shift_op(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_shl_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_shli_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I64X2_SHR_S => {
                self.emit_simd_shift_op(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_shr_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_shri_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I64X2_SHR_U => {
                self.emit_simd_shift_op(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_shr_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8),
                    ),
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_shri_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, i32),
                    ),
                );
            }
            EXPR_I64X2_ADD => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64x2_add_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64X2_SUB => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64x2_sub_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64X2_MUL => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64x2_mul_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64X2_EXT_MUL_LOW_I32X4_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64x2_extmul_low_i32x4_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64X2_EXT_MUL_LOW_I32X4_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64x2_extmul_low_i32x4_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64X2_EXT_MUL_HIGH_I32X4_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64x2_extmul_high_i32x4_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64X2_EXT_MUL_HIGH_I32X4_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i64x2_extmul_high_i32x4_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I64X2_BIT_MASK => {
                self.emit_un_op::<{ ValueKind::I32 as u8 }, { RegClass::FpReg as u8 }, { RegClass::GpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_bitmask_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I64X2_S_CONVERT_I32X4_LOW => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_sconvert_i32x4_low_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I64X2_S_CONVERT_I32X4_HIGH => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_sconvert_i32x4_high_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I64X2_U_CONVERT_I32X4_LOW => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_uconvert_i32x4_low_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I64X2_U_CONVERT_I32X4_HIGH => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_uconvert_i32x4_high_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F16X8_ABS => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_abs_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_abs),
                );
            }
            EXPR_F16X8_NEG => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_neg_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_neg),
                );
            }
            EXPR_F16X8_SQRT => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_sqrt_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_sqrt),
                );
            }
            EXPR_F16X8_CEIL => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_ceil_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_ceil),
                );
            }
            EXPR_F16X8_FLOOR => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_floor_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_floor),
                );
            }
            EXPR_F16X8_TRUNC => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_trunc_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_trunc),
                );
            }
            EXPR_F16X8_NEAREST_INT => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_nearest_int_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_nearest_int),
                );
            }
            EXPR_F16X8_ADD => {
                self.emit_simd_float_bin_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_add_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_add),
                );
            }
            EXPR_F16X8_SUB => {
                self.emit_simd_float_bin_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_sub_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_sub),
                );
            }
            EXPR_F16X8_MUL => {
                self.emit_simd_float_bin_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_mul_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_mul),
                );
            }
            EXPR_F16X8_DIV => {
                self.emit_simd_float_bin_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_div_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_div),
                );
            }
            EXPR_F16X8_MIN => {
                self.emit_simd_float_bin_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_min_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_min),
                );
            }
            EXPR_F16X8_MAX => {
                self.emit_simd_float_bin_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_max_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_max),
                );
            }
            EXPR_F16X8_PMIN => {
                self.emit_simd_float_bin_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_pmin_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_pmin),
                );
            }
            EXPR_F16X8_PMAX => {
                self.emit_simd_float_bin_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_pmax_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_pmax),
                );
            }
            EXPR_F32X4_ABS => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32x4_abs_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F32X4_NEG => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32x4_neg_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F32X4_SQRT => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32x4_sqrt_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F32X4_CEIL => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32x4_ceil_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f32x4_ceil),
                );
            }
            EXPR_F32X4_FLOOR => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32x4_floor_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f32x4_floor),
                );
            }
            EXPR_F32X4_TRUNC => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32x4_trunc_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f32x4_trunc),
                );
            }
            EXPR_F32X4_NEAREST_INT => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32x4_nearest_int_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f32x4_nearest_int),
                );
            }
            EXPR_F32X4_ADD => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_add_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F32X4_SUB => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_sub_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F32X4_MUL => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_mul_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F32X4_DIV => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_div_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F32X4_MIN => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_min_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F32X4_MAX => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_max_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F32X4_PMIN => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_pmin_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F32X4_PMAX => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_pmax_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_ABS => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64x2_abs_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F64X2_NEG => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64x2_neg_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F64X2_SQRT => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64x2_sqrt_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F64X2_CEIL => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64x2_ceil_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f64x2_ceil),
                );
            }
            EXPR_F64X2_FLOOR => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64x2_floor_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f64x2_floor),
                );
            }
            EXPR_F64X2_TRUNC => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64x2_trunc_plain as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f64x2_trunc),
                );
            }
            EXPR_F64X2_NEAREST_INT => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64x2_nearest_int_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f64x2_nearest_int),
                );
            }
            EXPR_F64X2_ADD => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_add_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_SUB => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_sub_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_MUL => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_mul_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_DIV => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_div_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_MIN => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_min_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_MAX => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_max_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_PMIN => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_pmin_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_PMAX => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_pmax_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_S_CONVERT_F32X4 => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_sconvert_f32x4_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_U_CONVERT_F32X4 => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_uconvert_f32x4_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F32X4_S_CONVERT_I32X4 => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32x4_sconvert_i32x4_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F32X4_U_CONVERT_I32X4 => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32x4_uconvert_i32x4_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F32X4_PROMOTE_LOW_F16X8 => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32x4_promote_low_f16x8_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f32x4_promote_low_f16x8),
                );
            }
            EXPR_F16X8_DEMOTE_F32X4_ZERO => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_demote_f32x4_zero_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_demote_f32x4_zero),
                );
            }
            EXPR_F16X8_DEMOTE_F64X2_ZERO => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_demote_f64x2_zero_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_demote_f64x2_zero),
                );
            }
            EXPR_I16X8_S_CONVERT_F16X8 => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_sconvert_f16x8_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_i16x8_sconvert_f16x8),
                );
            }
            EXPR_I16X8_U_CONVERT_F16X8 => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_uconvert_f16x8_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_i16x8_uconvert_f16x8),
                );
            }
            EXPR_F16X8_S_CONVERT_I16X8 => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_sconvert_i16x8_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_sconvert_i16x8),
                );
            }
            EXPR_F16X8_U_CONVERT_I16X8 => {
                self.emit_simd_float_rounding_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_uconvert_i16x8_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_uconvert_i16x8),
                );
            }
            EXPR_I8X16_S_CONVERT_I16X8 => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_sconvert_i16x8_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_U_CONVERT_I16X8 => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_uconvert_i16x8_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_S_CONVERT_I32X4 => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_sconvert_i32x4_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_U_CONVERT_I32X4 => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_uconvert_i32x4_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_S_CONVERT_I8X16_LOW => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_sconvert_i8x16_low_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I16X8_S_CONVERT_I8X16_HIGH => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_sconvert_i8x16_high_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I16X8_U_CONVERT_I8X16_LOW => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_uconvert_i8x16_low_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I16X8_U_CONVERT_I8X16_HIGH => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_uconvert_i8x16_high_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_S_CONVERT_I16X8_LOW => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_sconvert_i16x8_low_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_S_CONVERT_I16X8_HIGH => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_sconvert_i16x8_high_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_U_CONVERT_I16X8_LOW => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_uconvert_i16x8_low_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_U_CONVERT_I16X8_HIGH => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_uconvert_i16x8_high_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_S128_AND_NOT => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_s128_and_not_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_ROUNDING_AVERAGE_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i8x16_rounding_average_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_ROUNDING_AVERAGE_U => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_rounding_average_u_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I8X16_ABS => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i8x16_abs_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I16X8_ABS => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i16x8_abs_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_ABS => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_abs_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I64X2_ABS => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i64x2_abs_plain as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F64X2_CONVERT_LOW_I32X4_S => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64x2_convert_low_i32x4_s_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F64X2_CONVERT_LOW_I32X4_U => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64x2_convert_low_i32x4_u_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F64X2_PROMOTE_LOW_F32X4 => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f64x2_promote_low_f32x4_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F32X4_DEMOTE_F64X2_ZERO => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f32x4_demote_f64x2_zero_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_TRUNC_SAT_F64X2_S_ZERO => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_trunc_sat_f64x2_s_zero_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_TRUNC_SAT_F64X2_U_ZERO => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_trunc_sat_f64x2_u_zero_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_F16X8_QFMA => {
                self.emit_simd_fma_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_qfma_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_qfma),
                );
            }
            EXPR_F16X8_QFMS => {
                self.emit_simd_fma_op_with_c_fallback(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_f16x8_qfms_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8) -> bool,
                    ),
                    Some(ExternalReference::wasm_f16x8_qfms),
                );
            }
            EXPR_F32X4_QFMA => {
                self.emit_simd_fma_op(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32x4_qfma_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8),
                ));
            }
            EXPR_F32X4_QFMS => {
                self.emit_simd_fma_op(rt::MemberFn::new(
                    LiftoffAssembler::emit_f32x4_qfms_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8),
                ));
            }
            EXPR_F64X2_QFMA => {
                self.emit_simd_fma_op(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64x2_qfma_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8),
                ));
            }
            EXPR_F64X2_QFMS => {
                self.emit_simd_fma_op(rt::MemberFn::new(
                    LiftoffAssembler::emit_f64x2_qfms_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8, u8),
                ));
            }
            EXPR_I16X8_RELAXED_LANE_SELECT | EXPR_I8X16_RELAXED_LANE_SELECT => {
                // There is no special hardware instruction for 16-bit wide lanes on
                // any of our platforms, so fall back to bytewise selection for i16x8.
                self.emit_relaxed_lane_select(8);
            }
            EXPR_I32X4_RELAXED_LANE_SELECT => {
                self.emit_relaxed_lane_select(32);
            }
            EXPR_I64X2_RELAXED_LANE_SELECT => {
                self.emit_relaxed_lane_select(64);
            }
            EXPR_F32X4_RELAXED_MIN => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_relaxed_min_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F32X4_RELAXED_MAX => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f32x4_relaxed_max_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_RELAXED_MIN => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_relaxed_min_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_F64X2_RELAXED_MAX => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_f64x2_relaxed_max_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I16X8_RELAXED_Q15_MUL_RS => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_relaxed_q15mulr_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_RELAXED_TRUNC_F32X4_S => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_relaxed_trunc_f32x4_s_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_RELAXED_TRUNC_F32X4_U => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_relaxed_trunc_f32x4_u_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_RELAXED_TRUNC_F64X2_S_ZERO => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_relaxed_trunc_f64x2_s_zero_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I32X4_RELAXED_TRUNC_F64X2_U_ZERO => {
                self.emit_un_op::<{ ValueKind::S128 as u8 }, { RegClass::FpReg as u8 }, { RegClass::FpReg as u8 }>(
                    rt::MemberFn::new(
                        LiftoffAssembler::emit_i32x4_relaxed_trunc_f64x2_u_zero_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8),
                    ),
                );
            }
            EXPR_I16X8_DOT_I8X16_I7X16_S => {
                self.emit_bin_op::<{ ValueKind::S128 as u8 }, { EMIT_BIN_OP_SRC_RC_SWAP_LHS_RHS as u8 }, { EMIT_BIN_OP_RESULT_RC_SWAP_LHS_RHS as u8 }>(rt::MemberFn::new(LiftoffAssembler::emit_i16x8_dot_i8x16_i7x16_s_plain as unsafe fn(*mut LiftoffAssembler, u8, u8, u8)));
            }
            EXPR_I32X4_DOT_I8X16_I7X16_ADD_S => {
                // There is no helper for an instruction with 3 SIMD operands
                // and we do not expect to add any more, so inlining it here.
                let pinned = LiftoffRegList::new();
                let acc = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
                let rhs = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
                let lhs = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
                // x86 platforms save a move when dst == acc, so prefer that.
                let dst: LiftoffRegister = if acc.eq(lhs) || acc.eq(rhs) {
                    self.asm.get_unused_register_reg_class(RES_RC, pinned)
                } else {
                    self.asm.get_unused_register_reg_class_liftoff_register(
                        RES_RC,
                        initializer_list::of(&[acc]),
                        pinned,
                    )
                };
                self.asm.emit_i32x4_dot_i8x16_i7x16_add_s(dst, lhs, rhs, acc);
                self.asm.push_register(ValueKind::S128, dst);
            }
            _ => {
                unreachable!();
            }
        }
    }
}

/// There is no helper for an instruction with 3 SIMD operands
/// and we do not expect to add any more, so inlining it here.
pub const RES_RC: RegClass = RegClass::FpReg;

pub const EMIT_SIMD_EXTRACT_LANE_OP_SRC_RC: RegClass = RegClass::FpReg;

pub const EMIT_SIMD_EXTRACT_LANE_OP_RESULT_RC_2: RegClass = RegClass::FpReg;

pub const EMIT_SIMD_EXTRACT_LANE_OP_RESULT_RC: RegClass = RegClass::GpReg;

pub const SRC1_RC: RegClass = RegClass::FpReg;

pub const SRC2_RC_2: RegClass = RegClass::FpReg;

pub const SRC2_RC: RegClass = RegClass::GpReg;

pub const EMIT_SIMD_REPLACE_LANE_OP_RESULT_RC: RegClass = RegClass::FpReg;

/// On backends which need fp pair, src1_rc and result_rc end up being
/// FP_REG_PAIR, which is != FpReg, but we still want to pin src2 when it is
/// FpReg, since it can overlap with those pairs.
pub const PIN_SRC2: bool = false;

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn simd_lane_op(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
        imm: Ptr<SimdLaneImmediate>,
        inputs: Vector<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        check!(CpuFeatures::supports_simd128(), c"CpuFeatures::SupportsSimd128()");
        match opcode {
            EXPR_I8X16_EXTRACT_LANE_S => {
                self.emit_simd_extract_lane_op::<{ ValueKind::I32 as u8 }, { EMIT_SIMD_EXTRACT_LANE_OP_RESULT_RC as u8 }>(move |dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8| {
                    self.asm.emit_i8x16_extract_lane_s(dst, lhs, imm_lane_idx);
                }, imm);
            }
            EXPR_I8X16_EXTRACT_LANE_U => {
                self.emit_simd_extract_lane_op::<{ ValueKind::I32 as u8 }, { EMIT_SIMD_EXTRACT_LANE_OP_RESULT_RC as u8 }>(move |dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8| {
                    self.asm.emit_i8x16_extract_lane_u(dst, lhs, imm_lane_idx);
                }, imm);
            }
            EXPR_I16X8_EXTRACT_LANE_S => {
                self.emit_simd_extract_lane_op::<{ ValueKind::I32 as u8 }, { EMIT_SIMD_EXTRACT_LANE_OP_RESULT_RC as u8 }>(move |dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8| {
                    self.asm.emit_i16x8_extract_lane_s(dst, lhs, imm_lane_idx);
                }, imm);
            }
            EXPR_I16X8_EXTRACT_LANE_U => {
                self.emit_simd_extract_lane_op::<{ ValueKind::I32 as u8 }, { EMIT_SIMD_EXTRACT_LANE_OP_RESULT_RC as u8 }>(move |dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8| {
                    self.asm.emit_i16x8_extract_lane_u(dst, lhs, imm_lane_idx);
                }, imm);
            }
            EXPR_I32X4_EXTRACT_LANE => {
                self.emit_simd_extract_lane_op::<{ ValueKind::I32 as u8 }, { EMIT_SIMD_EXTRACT_LANE_OP_RESULT_RC as u8 }>(move |dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8| {
                    self.asm.emit_i32x4_extract_lane(dst, lhs, imm_lane_idx);
                }, imm);
            }
            EXPR_I64X2_EXTRACT_LANE => {
                self.emit_simd_extract_lane_op::<{ ValueKind::I64 as u8 }, { EMIT_SIMD_EXTRACT_LANE_OP_RESULT_RC as u8 }>(move |dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8| {
                    self.asm.emit_i64x2_extract_lane(dst, lhs, imm_lane_idx);
                }, imm);
            }
            EXPR_F32X4_EXTRACT_LANE => {
                self.emit_simd_extract_lane_op::<{ ValueKind::F32 as u8 }, { EMIT_SIMD_EXTRACT_LANE_OP_RESULT_RC_2 as u8 }>(move |dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8| {
                    self.asm.emit_f32x4_extract_lane(dst, lhs, imm_lane_idx);
                }, imm);
            }
            EXPR_F64X2_EXTRACT_LANE => {
                self.emit_simd_extract_lane_op::<{ ValueKind::F64 as u8 }, { EMIT_SIMD_EXTRACT_LANE_OP_RESULT_RC_2 as u8 }>(move |dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8| {
                    self.asm.emit_f64x2_extract_lane(dst, lhs, imm_lane_idx);
                }, imm);
            }
            EXPR_F16X8_EXTRACT_LANE => {
                self.emit_simd_extract_lane_op::<{ ValueKind::F32 as u8 }, { EMIT_SIMD_EXTRACT_LANE_OP_RESULT_RC_2 as u8 }>(move |mut dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8| {
                    if self.asm.emit_f16x8_extract_lane(dst, lhs, imm_lane_idx) {
                        return;
                    }
                    let mut value = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::new());
                    self.asm.emit_i16x8_extract_lane_u(value, lhs, imm_lane_idx);
                    let conv_ref = ExternalReference::wasm_float16_to_float32();
                    self.generate_c_call_with_stack_buffer(dst.p(), ValueKind::Void, ValueKind::F32, initializer_list::of(&[LiftoffVarState::with_value(ValueKind::I16, value, 0)]), conv_ref);
                }, imm);
            }
            EXPR_I8X16_REPLACE_LANE => {
                self.emit_simd_replace_lane_op::<{ SRC2_RC as u8 }>(
                    move |dst: LiftoffRegister, src1: LiftoffRegister, src2: LiftoffRegister, imm_lane_idx: u8| {
                        self.asm.emit_i8x16_replace_lane(dst, src1, src2, imm_lane_idx);
                    },
                    imm,
                );
            }
            EXPR_I16X8_REPLACE_LANE => {
                self.emit_simd_replace_lane_op::<{ SRC2_RC as u8 }>(
                    move |dst: LiftoffRegister, src1: LiftoffRegister, src2: LiftoffRegister, imm_lane_idx: u8| {
                        self.asm.emit_i16x8_replace_lane(dst, src1, src2, imm_lane_idx);
                    },
                    imm,
                );
            }
            EXPR_I32X4_REPLACE_LANE => {
                self.emit_simd_replace_lane_op::<{ SRC2_RC as u8 }>(
                    move |dst: LiftoffRegister, src1: LiftoffRegister, src2: LiftoffRegister, imm_lane_idx: u8| {
                        self.asm.emit_i32x4_replace_lane(dst, src1, src2, imm_lane_idx);
                    },
                    imm,
                );
            }
            EXPR_I64X2_REPLACE_LANE => {
                self.emit_simd_replace_lane_op::<{ SRC2_RC as u8 }>(
                    move |dst: LiftoffRegister, src1: LiftoffRegister, src2: LiftoffRegister, imm_lane_idx: u8| {
                        self.asm.emit_i64x2_replace_lane(dst, src1, src2, imm_lane_idx);
                    },
                    imm,
                );
            }
            EXPR_F32X4_REPLACE_LANE => {
                self.emit_simd_replace_lane_op::<{ SRC2_RC_2 as u8 }>(
                    move |dst: LiftoffRegister, src1: LiftoffRegister, src2: LiftoffRegister, imm_lane_idx: u8| {
                        self.asm.emit_f32x4_replace_lane(dst, src1, src2, imm_lane_idx);
                    },
                    imm,
                );
            }
            EXPR_F64X2_REPLACE_LANE => {
                self.emit_simd_replace_lane_op::<{ SRC2_RC_2 as u8 }>(
                    move |dst: LiftoffRegister, src1: LiftoffRegister, src2: LiftoffRegister, imm_lane_idx: u8| {
                        self.asm.emit_f64x2_replace_lane(dst, src1, src2, imm_lane_idx);
                    },
                    imm,
                );
            }
            EXPR_F16X8_REPLACE_LANE => {
                self.emit_simd_replace_lane_op::<{ SRC2_RC_2 as u8 }>(
                    move |dst: LiftoffRegister, src1: LiftoffRegister, src2: LiftoffRegister, imm_lane_idx: u8| {
                        if self.asm.emit_f16x8_replace_lane(dst, src1, src2, imm_lane_idx) {
                            return;
                        }
                        self.asm.push_register(ValueKind::S128, src1);
                        let mut value = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::new());
                        let conv_ref = ExternalReference::wasm_float32_to_float16();
                        self.generate_c_call_with_stack_buffer(
                            value.p(),
                            ValueKind::Void,
                            ValueKind::I16,
                            initializer_list::of(&[LiftoffVarState::with_value(ValueKind::F32, src2, 0)]),
                            conv_ref,
                        );
                        self.asm.pop_to_fixed_register(src1);
                        self.asm.emit_i16x8_replace_lane(dst, src1, value, imm_lane_idx);
                    },
                    imm,
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn s128_const(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<Simd128Immediate>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        check!(CpuFeatures::supports_simd128(), c"CpuFeatures::SupportsSimd128()");
        let result_rc = RegClass::FpReg;
        let dst = self.asm.get_unused_register_reg_class(result_rc, LiftoffRegList::new());
        let all_zeroes = all_of(begin(imm.value.p()), end(imm.value.p()), |v: u8| v == 0);
        let all_ones = all_of(begin(imm.value.p()), end(imm.value.p()), |v: u8| v == 0xff);
        if all_zeroes {
            self.asm.emit_s128_xor(dst, dst, dst);
        } else if all_ones {
            // Any SIMD eq will work, i32x4 is efficient on all archs.
            self.asm.emit_i32x4_eq(dst, dst, dst);
        } else {
            self.asm.emit_s128_const(dst, imm.value.p().cast());
        }
        self.asm.push_register(ValueKind::S128, dst);
    }

    #[inline]
    pub unsafe fn simd8x16_shuffle_op(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<Simd128Immediate>,
        input0: Ptr<ValueBaseNoValidationTag>,
        input1: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        check!(CpuFeatures::supports_simd128(), c"CpuFeatures::SupportsSimd128()");
        let pinned = LiftoffRegList::new();
        let mut rhs = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let mut lhs = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let dst = self.asm.get_unused_register_reg_class_liftoff_register(
            SIMD8X16_SHUFFLE_OP_RESULT_RC,
            initializer_list::of(&[lhs, rhs]),
            LiftoffRegList::new(),
        );
        rt::local!(shuffle, [u8; SIMD128_SIZE as usize]);
        rt::memcpy_inline(
            shuffle.cast::<rt::c_void>(),
            imm.value.p().cast::<rt::c_void>(),
            size_of::<[u8; SIMD128_SIZE as usize]>(),
        );
        let mut is_swizzle = false;
        let mut needs_swap = false;
        SimdShuffle::canonicalize_shuffle::<16>(lhs.eq(rhs), shuffle.cast(), needs_swap.p(), is_swizzle.p());
        if needs_swap {
            swap_mut(lhs.p(), rhs.p());
        }
        self.asm.emit_i8x16_shuffle(dst, lhs, rhs, shuffle.cast(), is_swizzle);
        self.asm.push_register(ValueKind::S128, dst);
    }
}

pub const SIMD8X16_SHUFFLE_OP_RESULT_RC: RegClass = RegClass::FpReg;

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn to_smi(&self, reg: Register) { self.asm.emit_i32_shli(reg, reg, SMI_SHIFT_SIZE + SMI_TAG_SIZE); }

    #[inline]
    pub unsafe fn store32_bit_exception_value(
        &self,
        values_array: Register,
        index_in_array: Ptr<i32>,
        value: Register,
        pinned: LiftoffRegList,
    ) {
        let tmp_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned).gp();
        // Get the lower half word into tmp_reg and extend to a Smi.
        *index_in_array.m() = (*index_in_array).wrapping_sub(1);
        self.asm.emit_i32_andi(tmp_reg, value, 0xffff);
        self.to_smi(tmp_reg);
        self.asm.store_tagged_pointer(
            values_array,
            NO_REG,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*index_in_array).wrapping_sub(HEAP_OBJECT_TAG),
            tmp_reg,
            pinned,
            Ptr::null(),
            WriteBarrierKind::NoWriteBarrier,
        );
        // Get the upper half word into tmp_reg and extend to a Smi.
        *index_in_array.m() = (*index_in_array).wrapping_sub(1);
        self.asm.emit_i32_shri(tmp_reg, value, 16);
        self.to_smi(tmp_reg);
        self.asm.store_tagged_pointer(
            values_array,
            NO_REG,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*index_in_array).wrapping_sub(HEAP_OBJECT_TAG),
            tmp_reg,
            pinned,
            Ptr::null(),
            WriteBarrierKind::NoWriteBarrier,
        );
    }

    #[inline]
    pub unsafe fn store64_bit_exception_value(
        &self,
        values_array: Register,
        index_in_array: Ptr<i32>,
        value: LiftoffRegister,
        pinned: LiftoffRegList,
    ) {
        if NEED_I64_REG_PAIR {
            self.store32_bit_exception_value(values_array, index_in_array, value.low_gp(), pinned);
            self.store32_bit_exception_value(values_array, index_in_array, value.high_gp(), pinned);
        } else {
            self.store32_bit_exception_value(values_array, index_in_array, value.gp(), pinned);
            self.asm.emit_i64_shri(value, value, 32);
            self.store32_bit_exception_value(values_array, index_in_array, value.gp(), pinned);
        }
    }

    #[inline]
    pub unsafe fn load16_bit_exception_value(
        &self,
        dst: LiftoffRegister,
        values_array: LiftoffRegister,
        index: Ptr<u32>,
        pinned: LiftoffRegList,
    ) {
        self.asm.load_smi_as_int32(
            dst,
            values_array.gp(),
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*index as i32).wrapping_sub(HEAP_OBJECT_TAG),
        );
        *index.m() = (*index).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn load32_bit_exception_value(
        &self,
        dst: Register,
        values_array: LiftoffRegister,
        index: Ptr<u32>,
        pinned: LiftoffRegList,
    ) {
        let upper = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.load16_bit_exception_value(upper, values_array, index, pinned);
        self.asm.emit_i32_shli(upper.gp(), upper.gp(), 16);
        self.load16_bit_exception_value(LiftoffRegister::new(dst), values_array, index, pinned);
        self.asm.emit_i32_or(dst, upper.gp(), dst);
    }

    #[inline]
    pub unsafe fn load64_bit_exception_value(
        &self,
        dst: LiftoffRegister,
        values_array: LiftoffRegister,
        index: Ptr<u32>,
        pinned: LiftoffRegList,
    ) {
        if NEED_I64_REG_PAIR {
            self.load32_bit_exception_value(dst.high_gp(), values_array, index, pinned);
            self.load32_bit_exception_value(dst.low_gp(), values_array, index, pinned);
        } else {
            self.load16_bit_exception_value(dst, values_array, index, pinned);
            self.asm.emit_i64_shli(dst, dst, 48);
            let tmp_reg = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
            self.load16_bit_exception_value(tmp_reg, values_array, index, pinned);
            self.asm.emit_i64_shli(tmp_reg, tmp_reg, 32);
            self.asm.emit_i64_or(dst, tmp_reg, dst);
            self.load16_bit_exception_value(tmp_reg, values_array, index, pinned);
            self.asm.emit_i64_shli(tmp_reg, tmp_reg, 16);
            self.asm.emit_i64_or(dst, tmp_reg, dst);
            self.load16_bit_exception_value(tmp_reg, values_array, index, pinned);
            self.asm.emit_i64_or(dst, tmp_reg, dst);
        }
    }

    #[inline]
    pub unsafe fn store_exception_value(
        &self,
        type_: ValueType,
        values_array: Register,
        index_in_array: Ptr<i32>,
        pinned: LiftoffRegList,
    ) {
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        match type_.kind() {
            ValueKind::I32 => {
                self.store32_bit_exception_value(values_array, index_in_array, value.gp(), pinned);
            }
            ValueKind::F32 => {
                let gp_reg =
                    pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
                self.asm.emit_type_conversion(EXPR_I32_REINTERPRET_F32, gp_reg, value, Ptr::null());
                self.store32_bit_exception_value(values_array, index_in_array, gp_reg.gp(), pinned);
            }
            ValueKind::I64 => {
                self.store64_bit_exception_value(values_array, index_in_array, value, pinned);
            }
            ValueKind::F64 => {
                let tmp_reg = pinned.set_liftoff_register(
                    self.asm.get_unused_register_reg_class(reg_class_for(ValueKind::I64), pinned),
                );
                self.asm.emit_type_conversion(EXPR_I64_REINTERPRET_F64, tmp_reg, value, Ptr::null());
                self.store64_bit_exception_value(values_array, index_in_array, tmp_reg, pinned);
            }
            ValueKind::S128 => {
                let tmp_reg =
                    pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
                let mut t = rt::room!([i32; 4]);
                *t.p().cast::<i32>().m() = 3;
                *t.p().cast::<i32>().add(1).m() = 2;
                *t.p().cast::<i32>().add(2).m() = 1;
                *t.p().cast::<i32>().add(3).m() = 0;
                let range = initializer_list::<i32>::of(t.p().raw());
                for i in rt::values(range.begin(), range.end()) {
                    self.asm.emit_i32x4_extract_lane(tmp_reg, value, i as u8);
                    self.store32_bit_exception_value(values_array, index_in_array, tmp_reg.gp(), pinned);
                }
            }
            ValueKind::Ref | ValueKind::RefNull => {
                *index_in_array.m() = (*index_in_array).wrapping_sub(1);
                self.asm.store_tagged_pointer(
                    values_array,
                    NO_REG,
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*index_in_array)
                        .wrapping_sub(HEAP_OBJECT_TAG),
                    value.gp(),
                    pinned,
                    Ptr::null(),
                    WriteBarrierKind::FullWriteBarrier,
                );
            }
            ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn load_exception_value(
        &self,
        kind: ValueKind,
        values_array: LiftoffRegister,
        index: Ptr<u32>,
        pinned: LiftoffRegList,
    ) {
        let rc = reg_class_for(kind);
        let value = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(rc, pinned));
        match kind {
            ValueKind::I32 => {
                self.load32_bit_exception_value(value.gp(), values_array, index, pinned);
            }
            ValueKind::F32 => {
                let tmp_reg =
                    pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
                self.load32_bit_exception_value(tmp_reg.gp(), values_array, index, pinned);
                self.asm.emit_type_conversion(EXPR_F32_REINTERPRET_I32, value, tmp_reg, Ptr::null());
            }
            ValueKind::I64 => {
                self.load64_bit_exception_value(value, values_array, index, pinned);
            }
            ValueKind::F64 => {
                let rc_i64 = reg_class_for(ValueKind::I64);
                let tmp_reg = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(rc_i64, pinned));
                self.load64_bit_exception_value(tmp_reg, values_array, index, pinned);
                self.asm.emit_type_conversion(EXPR_F64_REINTERPRET_I64, value, tmp_reg, Ptr::null());
            }
            ValueKind::S128 => {
                let tmp_reg =
                    pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
                self.load32_bit_exception_value(tmp_reg.gp(), values_array, index, pinned);
                self.asm.emit_i32x4_splat(value, tmp_reg);
                let mut t = rt::room!([i32; 3]);
                *t.p().cast::<i32>().m() = 1;
                *t.p().cast::<i32>().add(1).m() = 2;
                *t.p().cast::<i32>().add(2).m() = 3;
                let range = initializer_list::<i32>::of(t.p().raw());
                for lane in rt::values(range.begin(), range.end()) {
                    self.load32_bit_exception_value(tmp_reg.gp(), values_array, index, pinned);
                    self.asm.emit_i32x4_replace_lane(value, value, tmp_reg, lane as u8);
                }
            }
            ValueKind::Ref | ValueKind::RefNull => {
                self.asm.load_tagged_pointer(
                    value.gp(),
                    values_array.gp(),
                    NO_REG,
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(*index as i32)
                        .wrapping_sub(HEAP_OBJECT_TAG),
                    Ptr::null(),
                    false,
                );
                *index.m() = (*index).wrapping_add(1);
            }
            ValueKind::I8 | ValueKind::I16 | ValueKind::F16 | ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                unreachable!();
            }
        }
        self.asm.push_register(kind, value);
    }

    #[inline]
    pub unsafe fn get_exception_values(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        exception_var: Ptr<LiftoffVarState>,
        tag: Ptr<WasmTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let values_array = self.get_exception_property(exception_var, RootIndex::KwasmExceptionValuesSymbol);
        pinned.set_liftoff_register(values_array);
        let mut index: u32 = 0;
        let sig = tag.sig;
        let range = sig.parameters();
        for param in rt::values(range.begin(), range.end()) {
            self.load_exception_value(param.kind(), values_array, index.p(), pinned);
        }
        rt::dcheck!(index == WasmExceptionPackage::get_encoded_size_wasm_module(decoder.module, tag));
    }

    #[inline]
    pub unsafe fn emit_landing_pad(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, handler_offset: i32) {
        if decoder.current_catch() == -1 {
            return;
        }
        let handler = MovableLabel::new(self.zone);
        // If we return from the throwing code normally, just skip over the handler.
        let mut skip_handler = Label::new();
        self.asm.emit_jump(skip_handler.p());
        // Handler: merge into the catch state, and jump to the catch body.
        self.asm.bind(handler.get());
        self.asm.p().cast::<MacroAssembler>().exception_handler();
        if !matches!(self.for_debugging, ForDebugging::NotForDebugging) {
            // Any pending OSR target was computed for the call's return continuation
            // and is stale on the exception path; clear it so we keep executing the
            // catch body in this code object.
            // We might miss breakpoint updates by staying in the old code.
            // TODO(thibaudm): Get the exception handler address in the new code and
            // jump to it. Maybe by using a second OSR slot on top of OSR_TARGET_SLOT,
            // specifically for exceptional returns.
            self.asm.reset_osr_target();
        }
        self.asm.push_exception();
        self.handlers.push_back(Ptr::to(&mut LiftoffCompilerHandlerInfo { handler, pc_offset: handler_offset }));
        let current_try = decoder.control_at(decoder.control_depth_of_current_catch());
        rt::dcheck!(!current_try.try_info.is_null());
        if current_try.try_info.catch_reached {
            self.asm.merge_stack_with(current_try.try_info.catch_state.p(), 1, JumpDirection::ForwardJump);
        } else {
            {
                rt::local!(
                    CacheState,
                    t = self.asm.merge_into_new_state(
                        self.asm.num_locals(),
                        1,
                        current_try.stack_depth.wrapping_add(current_try.num_exceptions as u32),
                        IgnoreLocals::IncludeLocals
                    )
                );
                current_try.try_info.catch_state.assign_move(t);
            }
            current_try.try_info.m().catch_reached = true;
        }
        self.asm.emit_jump(current_try.try_info.catch_label.p());
        self.asm.bind(skip_handler.p());
        // Drop the exception.
        self.asm.drop_values(1);
    }

    #[inline]
    pub unsafe fn throw(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<TagIndexImmediate>,
        p3: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        // Load the encoded size in a register for the builtin call.
        let encoded_size = WasmExceptionPackage::get_encoded_size_wasm_module(decoder.module, imm.tag) as i32;
        let encoded_size_reg =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.asm.load_constant(encoded_size_reg, WasmValue::for_uint_ptr(encoded_size as usize));
        // Call the WasmAllocateFixedArray builtin to create the values array.
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
            self.call_builtin(
                builtin::WasmAllocateFixedArray,
                ({
                    FixedSizeSignature0::returns(t.p(), INT_PTR_KIND);
                    t.params_with_param_type_2(t_2.p(), INT_PTR_KIND);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[LiftoffVarState::with_value(INT_PTR_KIND, encoded_size_reg, 0)]),
                decoder.position(),
            );
        }
        self.maybe_osr();
        // The FixedArray for the exception values is now in the first gp return
        // register.
        let values_array = LiftoffRegister::new(RETURN_REGISTER0);
        pinned.set_liftoff_register(values_array);
        // Now store the exception values in the FixedArray. Do this from last to
        // first value, such that we can just pop them from the value stack.
        let mut index = encoded_size;
        let sig = imm.tag.sig;
        let mut param_idx = sig.parameter_count();
        while param_idx > 0 {
            let type_ = sig.get_param(param_idx - 1);
            self.store_exception_value(type_, values_array.gp(), index.p(), pinned);
            param_idx -= 1;
        }
        rt::dcheck!(0 == index);
        // Load the exception tag.
        let exception_tag =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        const {
            assert!(
                WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET_END as i32 + 1
                    - WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET as i32
                    == TAGGED_SIZE,
                "field in WasmTrustedInstanceData does not have the expected size"
            )
        };
        self.asm.load_protected_pointer(
            exception_tag.gp(),
            self.load_instance_into_register(pinned, exception_tag.gp()),
            WasmTrustedInstanceData::PROTECTED_TAGS_TABLE_OFFSET as i32,
        );
        self.asm.load_tagged_pointer(
            exception_tag.gp(),
            exception_tag.gp(),
            NO_REG,
            TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::offset_of_element_at(imm.index as i32)
                .wrapping_sub(HEAP_OBJECT_TAG),
            Ptr::null(),
            false,
        );
        // Finally, call WasmThrow.
        let mut instance_data = self.asm.cache_state_mut().cached_instance_data;
        if instance_data.eq(NO_REG.base) {
            instance_data = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned).gp();
            self.asm.load_instance_data_from_frame(instance_data);
        }
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 0, 3, 3>);
            self.call_builtin(
                builtin::WasmThrow,
                ({
                    FixedSizeSignature0::<ValueKind>::params_with_3_param_types(
                        t.p(),
                        INT_PTR_KIND,
                        INT_PTR_KIND,
                        ValueKind::Ref,
                    );
                    t.p()
                })
                .cast(),
                initializer_list::of(&[
                    LiftoffVarState::with_value(INT_PTR_KIND, exception_tag, 0),
                    LiftoffVarState::with_value(INT_PTR_KIND, values_array, 0),
                    LiftoffVarState::with_value(ValueKind::Ref, LiftoffRegister::new(instance_data), 0),
                ]),
                decoder.position(),
            );
        }
        let pc_offset = self.asm.pc_offset_for_safepoint();
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.maybe_osr();
        self.emit_landing_pad(decoder, pc_offset);
    }

    #[inline]
    pub unsafe fn atomic_store_mem(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        type_: StoreType,
        imm: Ptr<MemoryAccessImmediate>,
    ) {
        let pinned = LiftoffRegList::new();
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(LiftoffRegList::new()));
        let i64_offset = imm.memory.is_memory64();
        let index_slot = self.asm.cache_state_mut().stack_state.back_mut();
        rt::dcheck!(if i64_offset { ValueKind::I64 } else { ValueKind::I32 } == index_slot.kind());
        let mut offset = imm.offset;
        let outer_pinned = LiftoffRegList::new();
        let mut index = NO_REG;
        if self.index_statically_in_bounds_and_aligned(imm.memory, *index_slot, type_.size() as i32, offset.p()) {
            self.asm.cache_state_mut().stack_state.pop_back(1); // Pop index.
        } else {
            let full_index = self.asm.pop_to_register(pinned);
            index = self.bounds_check_mem(
                decoder,
                imm.memory,
                type_.size(),
                imm.offset,
                full_index,
                pinned,
                ForceCheck::DoForceCheck,
                LiftoffCompilerAlignmentCheck::CheckAlignment,
            );
            pinned.set(index);
        }
        let addr = pinned.set(self.get_memory_start(imm.mem_index as i32, pinned));
        if V8_FLAGS.trace_wasm_memory.to_value() && index.ne(NO_REG.base) {
            outer_pinned.set(index);
        }
        self.asm.atomic_store(
            addr,
            index,
            offset,
            value,
            type_,
            Ptr::null(),
            imm.memory_order,
            outer_pinned,
            i64_offset,
        );
        if V8_FLAGS.trace_wasm_memory.to_value() {
            self.trace_memory_operation(true, imm.mem_index, type_.mem_rep(), index, offset, decoder.position());
        }
    }

    #[inline]
    pub unsafe fn atomic_load_mem(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        type_: LoadType,
        imm: Ptr<MemoryAccessImmediate>,
    ) {
        let kind = type_.value_type().kind();
        let i64_offset = imm.memory.is_memory64();
        let index_slot = self.asm.cache_state_mut().stack_state.back_mut();
        rt::dcheck!(if i64_offset { ValueKind::I64 } else { ValueKind::I32 } == index_slot.kind());
        let mut offset = imm.offset;
        let mut index = NO_REG;
        let pinned = LiftoffRegList::new();
        if self.index_statically_in_bounds_and_aligned(imm.memory, *index_slot, type_.size() as i32, offset.p()) {
            self.asm.cache_state_mut().stack_state.pop_back(1); // Pop index.
        } else {
            let full_index = self.asm.pop_to_register(LiftoffRegList::new());
            index = self.bounds_check_mem(
                decoder,
                imm.memory,
                type_.size() as u32,
                imm.offset,
                full_index,
                LiftoffRegList::new(),
                ForceCheck::DontForceCheck,
                LiftoffCompilerAlignmentCheck::CheckAlignment,
            );
            pinned.set(index);
        }
        let addr = pinned.set(self.get_memory_start(imm.mem_index as i32, pinned));
        let rc = reg_class_for(kind);
        let value = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(rc, pinned));
        let mut trapping_load_pc: u32 = 0;
        self.asm.atomic_load(
            value,
            addr,
            index,
            offset,
            type_,
            trapping_load_pc.p(),
            imm.memory_order,
            pinned,
            i64_offset,
        );
        if index.ne(NO_REG.base) && matches!(imm.memory.bounds_checks, BoundsCheckStrategy::TrapHandler) {
            rt::dcheck!(trapping_load_pc != 0);
            self.register_trapping_instruction(decoder, trapping_load_pc);
        }
        self.asm.push_register(kind, value);
        if V8_FLAGS.trace_wasm_memory.to_value() {
            self.trace_memory_operation(
                false,
                imm.mem_index,
                type_.mem_type().representation(),
                index,
                offset,
                decoder.position(),
            );
        }
    }

    #[inline]
    pub unsafe fn atomic_binop(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        type_: StoreType,
        imm: Ptr<MemoryAccessImmediate>,
        emit_fn: rt::MemberFn,
    ) {
        let result_kind = type_.value_type().kind();
        let pinned = LiftoffRegList::new();
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(LiftoffRegList::new()));
        let result = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(value.reg_class(), pinned));
        let index_slot = self.asm.cache_state_mut().stack_state.back_mut();
        let mut offset = imm.offset;
        let i64_offset = imm.memory.is_memory64();
        rt::dcheck!(if i64_offset { ValueKind::I64 } else { ValueKind::I32 } == index_slot.kind());
        let mut index = NO_REG;
        if self.index_statically_in_bounds_and_aligned(imm.memory, *index_slot, type_.size() as i32, offset.p()) {
            self.asm.cache_state_mut().stack_state.pop_back(1); // Pop index.
        } else {
            let full_index = self.asm.pop_to_register(pinned);
            index = self.bounds_check_mem(
                decoder,
                imm.memory,
                type_.size(),
                imm.offset,
                full_index,
                pinned,
                ForceCheck::DoForceCheck,
                LiftoffCompilerAlignmentCheck::CheckAlignment,
            );
            pinned.set(index);
        }
        let addr = pinned.set(self.get_memory_start(imm.mem_index as i32, pinned));
        emit_fn
            .get::<unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32), _>(self.asm.p())(
            emit_fn.adjust(self.asm.p()).raw(),
            rt::same_bytes(addr),
            rt::same_bytes(index),
            offset,
            rt::same_bytes(value),
            rt::same_bytes(result),
            rt::same_bytes(type_),
            ptr::null_mut(),
            i64_offset,
            LiftoffAssemblerEndianness::Little as u32,
        );
        self.asm.push_register(result_kind, result);
    }

    #[inline]
    pub unsafe fn atomic_compare_exchange(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        type_: StoreType,
        imm: Ptr<MemoryAccessImmediate>,
    ) {
        let result_kind = type_.value_type().kind();
        let pinned = LiftoffRegList::new();
        let new_value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let expected = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let result =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(reg_class_for(result_kind), pinned));
        let index_slot = self.asm.cache_state_mut().stack_state.back_mut();
        let mut offset = imm.offset;
        let i64_offset = imm.memory.is_memory64();
        rt::dcheck!(if i64_offset { ValueKind::I64 } else { ValueKind::I32 } == index_slot.kind());
        let mut index = NO_REG;
        if self.index_statically_in_bounds_and_aligned(imm.memory, *index_slot, type_.size() as i32, offset.p()) {
            self.asm.cache_state_mut().stack_state.pop_back(1); // Pop index.
        } else {
            let full_index = self.asm.pop_to_register(pinned);
            index = self.bounds_check_mem(
                decoder,
                imm.memory,
                type_.size(),
                imm.offset,
                full_index,
                pinned,
                ForceCheck::DoForceCheck,
                LiftoffCompilerAlignmentCheck::CheckAlignment,
            );
            pinned.set(index);
        }
        let addr = pinned.set(self.get_memory_start(imm.mem_index as i32, pinned));
        self.asm.atomic_compare_exchange(
            addr,
            index,
            offset,
            expected,
            new_value,
            result,
            type_,
            Ptr::null(),
            i64_offset,
        );
        self.asm.push_register(result_kind, result);
    }

    #[inline]
    pub unsafe fn call_builtin(
        &self,
        builtin: Builtin,
        sig: Ptr<Signature<ValueKind>>,
        params: initializer_list<LiftoffVarState>,
        position: i32,
    ) {
        let interface_descriptor = Builtins::CallInterfaceDescriptorFor(builtin);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            /* zone */ self.zone,
            /* descriptor */ interface_descriptor.p(),
            /* stack parameter count */ interface_descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                /* flags */ CallDescriptorFlag::NoFlags,
            ),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            StubCallMode::CallWasmRuntimeStub,
        ); // stub call mode
        self.asm.prepare_builtin_call(sig, call_descriptor, params);
        if position != NO_SOURCE_POSITION {
            self.source_position_table_builder.add_position(
                self.asm.pc_offset() as usize,
                SourcePosition::new(position, SourcePosition::NOT_INLINED),
                true,
                true,
            );
        }
        self.asm.call_builtin(builtin);
        self.define_safepoint(0);
    }

    #[inline]
    pub unsafe fn atomic_wait(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        kind: ValueKind,
        imm: Ptr<MemoryAccessImmediate>,
    ) {
        let pinned = LiftoffRegList::new();
        let full_index = self.asm.peek_to_register(2, pinned);
        // Execute bounds and alignment checks upfront to preserve Wasm traps
        // without modifying the value stack before any BigInt conversion.
        self.bounds_check_mem(
            decoder,
            imm.memory,
            value_kind_size(kind) as u32,
            imm.offset,
            full_index,
            pinned,
            ForceCheck::DoForceCheck,
            LiftoffCompilerAlignmentCheck::CheckAlignment,
        );
        // Convert the top value of the stack (the timeout) from I64 to a BigInt,
        // which we can then pass to the atomic.wait builtin.
        let i64_timeout = *self.asm.cache_state_mut().stack_state.back_mut();
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
            self.call_builtin(
                if NEED_I64_REG_PAIR { builtin::I32PairToBigInt } else { builtin::I64ToBigInt },
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_param_type_2(t_2.p(), ValueKind::I64);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[i64_timeout]),
                decoder.position(),
            );
        }
        self.asm.drop_values(1);
        // We put the result on the value stack so that it gets preserved across
        // a potential GC that may get triggered by the BigInt allocation below.
        self.asm.push_register(ValueKind::Ref, LiftoffRegister::new(RETURN_REGISTER0));
        let expected: Register = if matches!(kind, ValueKind::I32) {
            self.asm.peek_to_register(1, LiftoffRegList::new()).gp()
        } else {
            let i64_expected = *self.asm.cache_state_mut().stack_state.end_mut().offset(-2);
            {
                let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
                let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
                self.call_builtin(
                    if NEED_I64_REG_PAIR { builtin::I32PairToBigInt } else { builtin::I64ToBigInt },
                    ({
                        FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                        t.params_with_param_type_2(t_2.p(), ValueKind::I64);
                        t_2.p()
                    })
                    .cast(),
                    initializer_list::of(&[i64_expected]),
                    decoder.position(),
                );
            }
            RETURN_REGISTER0
        };
        let expected_kind: ValueKind = if matches!(kind, ValueKind::I32) { ValueKind::I32 } else { ValueKind::Ref };
        // Compute index + offset into a fresh pointer-sized register after BigInt
        // conversions. For memory32, zero-extend to uintptr to prevent 64-bit
        // sign-extension of >=2GiB offsets.
        let pinned = LiftoffRegList::with_regs(expected);
        let index = pinned.set_liftoff_register(self.asm.peek_to_register(2, pinned));
        let index_plus_offset: Register;
        if imm.memory.is_memory64() {
            rt::dcheck!(!NEED_I64_REG_PAIR || index.is_gp_pair());
            // On 32-bit platforms, bounds_check_mem already trapped if the high word of
            // the 64-bit index was non-zero. The index fits in pointer size.
            let index_ptrsize: Register = if NEED_I64_REG_PAIR { index.low_gp() } else { index.gp() };
            if imm.offset != 0 {
                index_plus_offset =
                    pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
                self.asm.emit_ptrsize_addi(index_plus_offset, index_ptrsize, imm.offset as isize);
            } else {
                index_plus_offset = index_ptrsize;
            }
        } else {
            index_plus_offset =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
            self.asm.emit_u32_to_uintptr(index_plus_offset, index.gp());
            if imm.offset != 0 {
                self.asm.emit_ptrsize_addi(index_plus_offset, index_plus_offset, imm.offset as isize);
            }
        }
        let timeout = *self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        let target: Builtin =
            if matches!(kind, ValueKind::I32) { builtin::WasmI32AtomicWait } else { builtin::WasmI64AtomicWait };
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 0, 4, 4>);
            self.call_builtin(
                target,
                ({
                    FixedSizeSignature0::params_with_4_param_types(
                        t.p(),
                        ValueKind::I32,
                        INT_PTR_KIND,
                        expected_kind,
                        ValueKind::Ref,
                    );
                    t.p()
                })
                .cast(),
                initializer_list::of(&[
                    LiftoffVarState::with_offset(ValueKind::I32, imm.mem_index as i32, 0),
                    LiftoffVarState::with_value(INT_PTR_KIND, LiftoffRegister::new(index_plus_offset), 0),
                    LiftoffVarState::with_value(expected_kind, LiftoffRegister::new(expected), 0),
                    timeout,
                ]),
                decoder.position(),
            );
        }
        // Pop parameters from the value stack.
        self.asm.drop_values(3);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.asm.push_register(ValueKind::I32, LiftoffRegister::new(RETURN_REGISTER0));
        self.maybe_osr();
    }

    #[inline]
    pub unsafe fn atomic_notify(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, imm: Ptr<MemoryAccessImmediate>) {
        let pinned = LiftoffRegList::new();
        let num_waiters_to_wake = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let full_index = self.asm.pop_to_register(pinned);
        let index_reg = self.bounds_check_mem(
            decoder,
            imm.memory,
            INT32_SIZE as u32,
            imm.offset,
            full_index,
            pinned,
            ForceCheck::DoForceCheck,
            LiftoffCompilerAlignmentCheck::CheckAlignment,
        );
        pinned.set(index_reg);
        let offset = imm.offset;
        let mut addr = index_reg;
        if self.asm.cache_state_mut().is_used(LiftoffRegister::new(index_reg)) {
            addr = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
            self.asm.move_(addr, index_reg, INT_PTR_KIND);
        }
        if offset != 0 {
            self.asm.emit_ptrsize_addi(addr, addr, offset as isize);
        }
        let mem_start = self.get_memory_start(imm.mem_index as i32, pinned);
        self.asm.emit_ptrsize_add(addr, addr, mem_start);
        let result = self.generate_c_call(
            ValueKind::I32,
            initializer_list::of(&[
                LiftoffVarState::with_value(INT_PTR_KIND, LiftoffRegister::new(addr), 0),
                LiftoffVarState::with_value(ValueKind::I32, num_waiters_to_wake, 0),
            ]),
            ExternalReference::wasm_atomic_notify(),
        );
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.asm.push_register(ValueKind::I32, result);
    }

    #[inline]
    pub unsafe fn atomic_op(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
        args: Ptr<ValueBaseNoValidationTag>,
        argc: usize,
        imm: Ptr<MemoryAccessImmediate>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        match opcode {
            EXPR_I32_ATOMIC_STORE => {
                self.atomic_store_mem(decoder, StoreType::new(StoreTypeValue::I32Store), imm);
            }
            EXPR_I64_ATOMIC_STORE => {
                self.atomic_store_mem(decoder, StoreType::new(StoreTypeValue::I64Store), imm);
            }
            EXPR_I32_ATOMIC_STORE8_U => {
                self.atomic_store_mem(decoder, StoreType::new(StoreTypeValue::I32Store8), imm);
            }
            EXPR_I32_ATOMIC_STORE16_U => {
                self.atomic_store_mem(decoder, StoreType::new(StoreTypeValue::I32Store16), imm);
            }
            EXPR_I64_ATOMIC_STORE8_U => {
                self.atomic_store_mem(decoder, StoreType::new(StoreTypeValue::I64Store8), imm);
            }
            EXPR_I64_ATOMIC_STORE16_U => {
                self.atomic_store_mem(decoder, StoreType::new(StoreTypeValue::I64Store16), imm);
            }
            EXPR_I64_ATOMIC_STORE32_U => {
                self.atomic_store_mem(decoder, StoreType::new(StoreTypeValue::I64Store32), imm);
            }
            EXPR_I32_ATOMIC_LOAD => {
                self.atomic_load_mem(decoder, LoadType::new(LoadTypeValue::I32Load), imm);
            }
            EXPR_I64_ATOMIC_LOAD => {
                self.atomic_load_mem(decoder, LoadType::new(LoadTypeValue::I64Load), imm);
            }
            EXPR_I32_ATOMIC_LOAD8_U => {
                self.atomic_load_mem(decoder, LoadType::new(LoadTypeValue::I32Load8U), imm);
            }
            EXPR_I32_ATOMIC_LOAD16_U => {
                self.atomic_load_mem(decoder, LoadType::new(LoadTypeValue::I32Load16U), imm);
            }
            EXPR_I64_ATOMIC_LOAD8_U => {
                self.atomic_load_mem(decoder, LoadType::new(LoadTypeValue::I64Load8U), imm);
            }
            EXPR_I64_ATOMIC_LOAD16_U => {
                self.atomic_load_mem(decoder, LoadType::new(LoadTypeValue::I64Load16U), imm);
            }
            EXPR_I64_ATOMIC_LOAD32_U => {
                self.atomic_load_mem(decoder, LoadType::new(LoadTypeValue::I64Load32U), imm);
            }
            EXPR_I32_ATOMIC_ADD => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_add_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_ADD => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_add_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_ADD8_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store8),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_add_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_ADD16_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store16),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_add_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_ADD8_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store8),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_add_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_ADD16_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store16),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_add_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_ADD32_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store32),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_add_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_SUB => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_sub_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_SUB => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_sub_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_SUB8_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store8),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_sub_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_SUB16_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store16),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_sub_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_SUB8_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store8),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_sub_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_SUB16_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store16),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_sub_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_SUB32_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store32),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_sub_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_AND => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_and_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_AND => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_and_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_AND8_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store8),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_and_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_AND16_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store16),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_and_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_AND8_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store8),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_and_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_AND16_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store16),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_and_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_AND32_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store32),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_and_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_OR => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_or_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_OR => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_or_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_OR8_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store8),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_or_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_OR16_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store16),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_or_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_OR8_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store8),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_or_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_OR16_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store16),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_or_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_OR32_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store32),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_or_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_XOR => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_xor_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_XOR => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_xor_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_XOR8_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store8),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_xor_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_XOR16_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store16),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_xor_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_XOR8_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store8),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_xor_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_XOR16_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store16),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_xor_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_XOR32_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store32),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_xor_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_EXCHANGE => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_exchange_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_EXCHANGE => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_exchange_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_EXCHANGE8_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store8),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_exchange_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_EXCHANGE16_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I32Store16),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_exchange_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_EXCHANGE8_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store8),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_exchange_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_EXCHANGE16_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store16),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_exchange_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I64_ATOMIC_EXCHANGE32_U => {
                self.atomic_binop(
                    decoder,
                    StoreType::new(StoreTypeValue::I64Store32),
                    imm,
                    rt::MemberFn::new(
                        LiftoffAssembler::atomic_exchange_plain
                            as unsafe fn(*mut LiftoffAssembler, u8, u8, usize, u8, u8, u8, *mut u32, bool, u32),
                    ),
                );
            }
            EXPR_I32_ATOMIC_COMPARE_EXCHANGE => {
                self.atomic_compare_exchange(decoder, StoreType::new(StoreTypeValue::I32Store), imm);
            }
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE => {
                self.atomic_compare_exchange(decoder, StoreType::new(StoreTypeValue::I64Store), imm);
            }
            EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U => {
                self.atomic_compare_exchange(decoder, StoreType::new(StoreTypeValue::I32Store8), imm);
            }
            EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U => {
                self.atomic_compare_exchange(decoder, StoreType::new(StoreTypeValue::I32Store16), imm);
            }
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U => {
                self.atomic_compare_exchange(decoder, StoreType::new(StoreTypeValue::I64Store8), imm);
            }
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U => {
                self.atomic_compare_exchange(decoder, StoreType::new(StoreTypeValue::I64Store16), imm);
            }
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U => {
                self.atomic_compare_exchange(decoder, StoreType::new(StoreTypeValue::I64Store32), imm);
            }
            EXPR_I32_ATOMIC_WAIT => {
                self.atomic_wait(decoder, ValueKind::I32, imm);
            }
            EXPR_I64_ATOMIC_WAIT => {
                self.atomic_wait(decoder, ValueKind::I64, imm);
            }
            EXPR_ATOMIC_NOTIFY => {
                self.atomic_notify(decoder, imm);
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn atomic_fence(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, imm: MemoryOrderImmediate) {
        self.asm.atomic_fence(imm.order);
    }

    #[inline]
    pub unsafe fn publish(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, ref_: Ptr<ValueBaseNoValidationTag>) {
        // Overapproximate a release fence with an acquire-release fence.
        self.asm.atomic_fence(atomic_memory_order::ACQ_REL);
    }

    #[inline]
    pub unsafe fn pause(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) { self.asm.pause(); }

    #[inline]
    pub unsafe fn struct_atomic_rmw(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
        struct_object: Ptr<ValueBaseNoValidationTag>,
        field: Ptr<FieldImmediate>,
        field_value: Ptr<ValueBaseNoValidationTag>,
        order: AtomicMemoryOrder,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let struct_type = field.struct_imm.struct_type;
        let field_kind = struct_type.field(field.field_imm.index).kind();
        let offset = self.struct_field_offset(struct_type, field.field_imm.index as i32);
        let pinned = LiftoffRegList::new();
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let obj = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let pair { first: explicit_check, second: implicit_check } =
            self.null_checks_for_struct_op(struct_object.type_, field.field_imm.index as i32);
        if explicit_check {
            self.maybe_emit_null_check(decoder, obj.gp(), pinned, struct_object.type_);
        }
        // Skip the non-atomic implementation special case on ia32 as it is not needed
        // (ia32 doesn't require any alignment for these operation) and there are only
        // painfully few registers available on ia32.

        if !*field.struct_imm.shared.to_ref() && matches!(field_kind, ValueKind::I64) {
            // On some architectures atomic operations require aligned accesses while
            // unshared objects don't have the required alignment for 64 bit
            // operations.
            let result_reg =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(reg_class_for(field_kind), pinned));
            self.load_object_field(
                decoder,
                result_reg,
                obj.gp(),
                NO_REG,
                offset,
                field_kind,
                false,
                implicit_check,
                pinned,
            );
            let new_value: LiftoffRegister = if opcode == EXPR_STRUCT_ATOMIC_EXCHANGE {
                value
            } else {
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(reg_class_for(field_kind), pinned))
            };
            match opcode {
                EXPR_STRUCT_ATOMIC_ADD => {
                    self.asm.emit_i64_add(new_value, result_reg, value);
                }
                EXPR_STRUCT_ATOMIC_SUB => {
                    self.asm.emit_i64_sub(new_value, result_reg, value);
                }
                EXPR_STRUCT_ATOMIC_AND => {
                    self.asm.emit_i64_and(new_value, result_reg, value);
                }
                EXPR_STRUCT_ATOMIC_OR => {
                    self.asm.emit_i64_or(new_value, result_reg, value);
                }
                EXPR_STRUCT_ATOMIC_XOR => {
                    self.asm.emit_i64_xor(new_value, result_reg, value);
                }
                EXPR_STRUCT_ATOMIC_EXCHANGE => {}
                _ => {
                    unreachable!();
                }
            }
            self.asm.push_register(field_kind, result_reg);
            self.store_object_field(
                decoder,
                obj.gp(),
                NO_REG,
                offset,
                new_value,
                false,
                pinned,
                field_kind,
                WriteBarrierKind::FullWriteBarrier,
            );
            return;
        }
        let result_reg =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(reg_class_for(field_kind), pinned));
        let mut trapping_load_pc: u32 = 0;
        match opcode {
            EXPR_STRUCT_ATOMIC_ADD => {
                self.asm.atomic_add(
                    obj.gp(),
                    NO_REG,
                    offset as usize,
                    value,
                    result_reg,
                    StoreType::for_value_kind(field_kind),
                    trapping_load_pc.p(),
                    false,
                );
            }
            EXPR_STRUCT_ATOMIC_SUB => {
                self.asm.atomic_sub(
                    obj.gp(),
                    NO_REG,
                    offset as usize,
                    value,
                    result_reg,
                    StoreType::for_value_kind(field_kind),
                    trapping_load_pc.p(),
                    false,
                );
            }
            EXPR_STRUCT_ATOMIC_AND => {
                self.asm.atomic_and(
                    obj.gp(),
                    NO_REG,
                    offset as usize,
                    value,
                    result_reg,
                    StoreType::for_value_kind(field_kind),
                    trapping_load_pc.p(),
                    false,
                );
            }
            EXPR_STRUCT_ATOMIC_OR => {
                self.asm.atomic_or(
                    obj.gp(),
                    NO_REG,
                    offset as usize,
                    value,
                    result_reg,
                    StoreType::for_value_kind(field_kind),
                    trapping_load_pc.p(),
                    false,
                );
            }
            EXPR_STRUCT_ATOMIC_XOR => {
                self.asm.atomic_xor(
                    obj.gp(),
                    NO_REG,
                    offset as usize,
                    value,
                    result_reg,
                    StoreType::for_value_kind(field_kind),
                    trapping_load_pc.p(),
                    false,
                );
            }
            EXPR_STRUCT_ATOMIC_EXCHANGE => 'switch: {
                if is_reference(field_kind) {
                    self.asm.atomic_exchange_tagged_pointer(
                        obj.gp(),
                        NO_REG,
                        offset as usize,
                        value,
                        result_reg,
                        trapping_load_pc.p(),
                        pinned,
                    );
                    break 'switch;
                }
                self.asm.atomic_exchange(
                    obj.gp(),
                    NO_REG,
                    offset as usize,
                    value,
                    result_reg,
                    StoreType::for_value_kind(field_kind),
                    trapping_load_pc.p(),
                    false,
                );
            }
            _ => {
                unreachable!();
            }
        }
        if implicit_check {
            self.register_trapping_instruction(decoder, trapping_load_pc);
        }
        self.asm.push_register(unpacked(field_kind), result_reg);
    }

    #[inline]
    pub unsafe fn struct_atomic_compare_exchange(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
        struct_object: Ptr<ValueBaseNoValidationTag>,
        field: Ptr<FieldImmediate>,
        expected_val: Ptr<ValueBaseNoValidationTag>,
        new_val: Ptr<ValueBaseNoValidationTag>,
        order: AtomicMemoryOrder,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let struct_type = field.struct_imm.struct_type;
        let field_kind = struct_type.field(field.field_imm.index).kind();
        let offset = self.struct_field_offset(struct_type, field.field_imm.index as i32);
        let pair { first: explicit_check, second: implicit_check } =
            self.null_checks_for_struct_op(struct_object.type_, field.field_imm.index as i32);
        let pinned = LiftoffRegList::new();
        let new_value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let expected_value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let obj = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        if explicit_check {
            self.maybe_emit_null_check(decoder, obj.gp(), pinned, struct_object.type_);
        }
        // Special implementation for unshared objects which don't guarantee aligned
        // i64 values.
        if !*field.struct_imm.shared.to_ref() && matches!(field_kind, ValueKind::I64) {
            let result_reg =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(reg_class_for(field_kind), pinned));
            self.load_object_field(
                decoder,
                result_reg,
                obj.gp(),
                NO_REG,
                offset,
                field_kind,
                false,
                implicit_check,
                pinned,
            );
            let mut end = Label::new();
            let frozen = FreezeCacheState::new(self.asm.p());
            self.asm.emit_cond_jump(
                Condition::NOT_EQUAL,
                end.p(),
                field_kind,
                result_reg.gp(),
                expected_value.gp(),
                frozen,
            );
            self.store_object_field(
                decoder,
                obj.gp(),
                NO_REG,
                offset,
                new_value,
                false,
                pinned,
                field_kind,
                WriteBarrierKind::FullWriteBarrier,
            );
            self.asm.bind(end.p());
            self.asm.push_register(field_kind, result_reg);
            return;
        }
        let result_reg =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(reg_class_for(field_kind), pinned));
        let mut trapping_load_pc: u32 = 0;
        if is_reference(field_kind) {
            self.asm.atomic_compare_exchange_tagged_pointer(
                obj.gp(),
                NO_REG,
                offset as usize,
                expected_value,
                new_value,
                result_reg,
                trapping_load_pc.p(),
                pinned,
            );
        } else {
            self.asm.atomic_compare_exchange(
                obj.gp(),
                NO_REG,
                offset as usize,
                expected_value,
                new_value,
                result_reg,
                StoreType::for_value_kind(field_kind),
                trapping_load_pc.p(),
                false,
            );
        }
        if implicit_check {
            self.register_trapping_instruction(decoder, trapping_load_pc);
        }
        self.asm.push_register(unpacked(field_kind), result_reg);
    }

    #[inline]
    pub unsafe fn struct_wait(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        p2: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<FieldImmediate>,
        p4: Ptr<ValueBaseNoValidationTag>,
        expected_value_arg: ValueBaseNoValidationTag,
        p6: Ptr<ValueBaseNoValidationTag>,
        p7: Ptr<ValueBaseNoValidationTag>,
    ) {
        let kind = expected_value_arg.type_.kind();
        rt::dcheck!(matches!(kind, ValueKind::I32 | ValueKind::I64) || is_reference(kind));
        let timeout_ns_i64 = self.asm.pop_var_state();
        // Convert the timeout from I64 to a BigInt.
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
            self.call_builtin(
                if NEED_I64_REG_PAIR { builtin::I32PairToBigInt } else { builtin::I64ToBigInt },
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_param_type_2(t_2.p(), ValueKind::I64);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[timeout_ns_i64]),
                decoder.position(),
            );
        }
        let mut timeout = LiftoffVarState::with_value(ValueKind::Ref, LiftoffRegister::new(RETURN_REGISTER0), 0);
        let mut expected_value = *self.asm.cache_state_mut().stack_state.back_mut();
        if matches!(kind, ValueKind::I64) {
            // Put the timeout BigInt on the value stack so that it gets preserved
            // across a potential GC triggered by the BigInt allocation below.
            self.asm.push_register(ValueKind::Ref, LiftoffRegister::new(RETURN_REGISTER0));
            {
                let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
                let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
                self.call_builtin(
                    if NEED_I64_REG_PAIR { builtin::I32PairToBigInt } else { builtin::I64ToBigInt },
                    ({
                        FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                        t.params_with_param_type_2(t_2.p(), ValueKind::I64);
                        t_2.p()
                    })
                    .cast(),
                    initializer_list::of(&[expected_value]),
                    decoder.position(),
                );
            }
            timeout = self.asm.pop_var_state();
            // Replace untagged expected_value with allocated BigInt:
            self.asm.drop_values(1);
            expected_value = LiftoffVarState::with_value(ValueKind::Ref, LiftoffRegister::new(RETURN_REGISTER0), 0);
        } else {
            expected_value = self.asm.pop_var_state();
        }
        // We need to pop these values after the previous builtin call(s),
        // because register VarStates will get spilled and registers will be
        // overwritten by them.
        let waitqueue = self.asm.pop_var_state();
        let struct_obj = self.asm.pop_var_state();
        let offset = WasmStruct::field_offset(imm.struct_imm.struct_type, imm.field_imm.index as i32);
        let target: Builtin = if matches!(kind, ValueKind::I32) {
            builtin::WasmManagedObjectWait32
        } else if matches!(kind, ValueKind::I64) {
            builtin::WasmManagedObjectWait64
        } else {
            builtin::WasmManagedObjectWaitRef
        };
        let expected_kind: ValueKind = if matches!(kind, ValueKind::I32) { ValueKind::I32 } else { ValueKind::Ref };
        // Null check happens within the builtin.
        {
            rt::local!(t, FixedSizeSignature<ValueKind, 0, 5, 5>);
            rt::local!(t_2, FixedSizeSignature<ValueKind, 1, 5, 6>);
            self.call_builtin(
                target,
                ({
                    FixedSizeSignature0::<ValueKind>::params_with_5_param_types(
                        t,
                        ValueKind::Ref,
                        ValueKind::I32,
                        expected_kind,
                        ValueKind::Ref,
                        ValueKind::Ref,
                    );
                    t.returns(t_2, ValueKind::I32);
                    t_2
                })
                .cast(),
                initializer_list::of(&[
                    struct_obj,
                    LiftoffVarState::with_offset(ValueKind::I32, offset, 0),
                    expected_value,
                    waitqueue,
                    timeout,
                ]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.asm.push_register(ValueKind::I32, LiftoffRegister::new(RETURN_REGISTER0));
        self.maybe_osr();
    }

    #[inline]
    pub unsafe fn array_wait(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        array_obj: Ptr<ValueBaseNoValidationTag>,
        p3: Ptr<ArrayIndexImmediate>,
        p4: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
        expected_value_arg: ValueBaseNoValidationTag,
        p7: Ptr<ValueBaseNoValidationTag>,
        p8: Ptr<ValueBaseNoValidationTag>,
    ) {
        let kind = expected_value_arg.type_.kind();
        rt::dcheck!(matches!(kind, ValueKind::I32 | ValueKind::I64) || is_reference(kind));
        let timeout_ns_i64 = self.asm.pop_var_state();
        // Convert the timeout from I64 to a BigInt.
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
            self.call_builtin(
                if NEED_I64_REG_PAIR { builtin::I32PairToBigInt } else { builtin::I64ToBigInt },
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_param_type_2(t_2.p(), ValueKind::I64);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[timeout_ns_i64]),
                decoder.position(),
            );
        }
        let mut timeout = LiftoffVarState::with_value(ValueKind::Ref, LiftoffRegister::new(RETURN_REGISTER0), 0);
        let mut expected_value = *self.asm.cache_state_mut().stack_state.back_mut();
        if matches!(kind, ValueKind::I64) {
            // Put the timeout BigInt on the value stack so that it gets preserved
            // across a potential GC triggered by the BigInt allocation below.
            self.asm.push_register(ValueKind::Ref, LiftoffRegister::new(RETURN_REGISTER0));
            {
                let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
                let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
                self.call_builtin(
                    if NEED_I64_REG_PAIR { builtin::I32PairToBigInt } else { builtin::I64ToBigInt },
                    ({
                        FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                        t.params_with_param_type_2(t_2.p(), ValueKind::I64);
                        t_2.p()
                    })
                    .cast(),
                    initializer_list::of(&[expected_value]),
                    decoder.position(),
                );
            }
            timeout = self.asm.pop_var_state();
            // Replace untagged expected_value with allocated BigInt:
            self.asm.drop_values(1);
            expected_value = LiftoffVarState::with_value(ValueKind::Ref, LiftoffRegister::new(RETURN_REGISTER0), 0);
        } else {
            expected_value = self.asm.pop_var_state();
        }
        // We need to pop these values after the previous builtin call(s),
        // because register VarStates will get spilled and registers will be
        // overwritten by them.
        let pinned = LiftoffRegList::with_regs(RETURN_REGISTER0);
        let index = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned));
        let waitqueue = self.asm.pop_var_state();
        if waitqueue.is_reg() {
            pinned.set_liftoff_register(waitqueue.reg());
        }
        let array = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        if matches!(self.null_check_strategy, NullCheckStrategy::Explicit) {
            self.maybe_emit_null_check(decoder, array.gp(), pinned, array_obj.type_);
        }
        let implicit_null_check =
            array_obj.type_.is_nullable() && matches!(self.null_check_strategy, NullCheckStrategy::TrapHandler);
        self.bounds_check_array(decoder, implicit_null_check, array, index, pinned);
        let elem_size_shift = value_kind_size_log2(kind);
        rt::dcheck!(elem_size_shift != 0);
        self.asm.emit_i32_shli(index.gp(), index.gp(), elem_size_shift);
        self.asm.emit_i32_addi(
            index.gp(),
            index.gp(),
            WasmArray::header_size_with_is_shared(array_obj.type_.is_shared()),
        );
        let target: Builtin = if matches!(kind, ValueKind::I32) {
            builtin::WasmManagedObjectWait32
        } else if matches!(kind, ValueKind::I64) {
            builtin::WasmManagedObjectWait64
        } else {
            builtin::WasmManagedObjectWaitRef
        };
        let expected_kind: ValueKind = if matches!(kind, ValueKind::I32) { ValueKind::I32 } else { ValueKind::Ref };
        // Waitqueue null check happens within the builtin.
        {
            rt::local!(t, FixedSizeSignature<ValueKind, 0, 5, 5>);
            rt::local!(t_2, FixedSizeSignature<ValueKind, 1, 5, 6>);
            self.call_builtin(
                target,
                ({
                    FixedSizeSignature0::<ValueKind>::params_with_5_param_types(
                        t,
                        ValueKind::Ref,
                        ValueKind::I32,
                        expected_kind,
                        ValueKind::Ref,
                        ValueKind::Ref,
                    );
                    t.returns(t_2, ValueKind::I32);
                    t_2
                })
                .cast(),
                initializer_list::of(&[
                    LiftoffVarState::with_value(ValueKind::Ref, array, 0),
                    LiftoffVarState::with_value(ValueKind::I32, index, 0),
                    expected_value,
                    waitqueue,
                    timeout,
                ]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.asm.push_register(ValueKind::I32, LiftoffRegister::new(RETURN_REGISTER0));
        self.maybe_osr();
    }

    #[inline]
    pub unsafe fn waitqueue_notify(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        waitqueue: Ptr<ValueBaseNoValidationTag>,
        p3: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let max_waiters = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let waitqueue_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.maybe_emit_null_check(decoder, waitqueue_reg.gp(), pinned, waitqueue.type_);
        let result = self.generate_c_call(
            ValueKind::I32,
            initializer_list::of(&[
                LiftoffVarState::with_value(ValueKind::RefNull, waitqueue_reg, 0),
                LiftoffVarState::with_value(ValueKind::I32, max_waiters, 0),
            ]),
            ExternalReference::wasm_waitqueue_notify(),
        );
        self.asm.push_register(ValueKind::I32, result);
    }

    #[inline]
    pub unsafe fn waitqueue_new(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        p2: Ptr<ValueBaseNoValidationTag>,
    ) {
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            self.call_builtin(
                builtin::WasmWaitqueueNew,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.p()
                })
                .cast(),
                initializer_list::new(),
                decoder.position(),
            );
        }
        self.asm.push_register(ValueKind::Ref, LiftoffRegister::new(RETURN_REGISTER0));
    }

    #[inline]
    pub unsafe fn array_atomic_rmw(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
        array_obj: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<ArrayIndexImmediate>,
        index_val: Ptr<ValueBaseNoValidationTag>,
        value_val: Ptr<ValueBaseNoValidationTag>,
        order: AtomicMemoryOrder,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let index = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned));
        let array = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        if matches!(self.null_check_strategy, NullCheckStrategy::Explicit) {
            self.maybe_emit_null_check(decoder, array.gp(), pinned, array_obj.type_);
        }
        let implicit_null_check =
            array_obj.type_.is_nullable() && matches!(self.null_check_strategy, NullCheckStrategy::TrapHandler);
        self.bounds_check_array(decoder, implicit_null_check, array, index, pinned);
        let elem_kind = imm.array_type.element_type().kind();
        if !self.check_supported_type(decoder, elem_kind, c"array load".p()) {
            return;
        }
        let elem_size_shift = value_kind_size_log2(elem_kind);
        if elem_size_shift != 0 {
            self.asm.emit_i32_shli(index.gp(), index.gp(), elem_size_shift);
        }
        let offset = WasmArray::header_size_with_is_shared(imm.array_type.is_shared()).wrapping_sub(HEAP_OBJECT_TAG);
        // Skip the non-atomic implementation special case on ia32 as it is not
        // needed (ia32 doesn't require any alignment for these operation) and there
        // are only painfully few registers available on ia32.

        if !*array_obj.type_.is_shared().to_ref() && matches!(elem_kind, ValueKind::I64) {
            // On some architectures atomic operations require aligned accesses while
            // unshared objects don't have the required alignment for 64 bit
            // operations.
            let result_reg =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(reg_class_for(elem_kind), pinned));
            self.load_object_field(decoder, result_reg, array.gp(), index.gp(), offset, elem_kind, true, false, pinned);
            let new_value: LiftoffRegister = if opcode == EXPR_ARRAY_ATOMIC_EXCHANGE {
                value
            } else {
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(reg_class_for(elem_kind), pinned))
            };
            match opcode {
                EXPR_ARRAY_ATOMIC_ADD => {
                    self.asm.emit_i64_add(new_value, result_reg, value);
                }
                EXPR_ARRAY_ATOMIC_SUB => {
                    self.asm.emit_i64_sub(new_value, result_reg, value);
                }
                EXPR_ARRAY_ATOMIC_AND => {
                    self.asm.emit_i64_and(new_value, result_reg, value);
                }
                EXPR_ARRAY_ATOMIC_OR => {
                    self.asm.emit_i64_or(new_value, result_reg, value);
                }
                EXPR_ARRAY_ATOMIC_XOR => {
                    self.asm.emit_i64_xor(new_value, result_reg, value);
                }
                EXPR_ARRAY_ATOMIC_EXCHANGE => {}
                _ => {
                    unreachable!();
                }
            }
            self.asm.push_register(elem_kind, result_reg);
            self.store_object_field(
                decoder,
                array.gp(),
                index.gp(),
                offset,
                new_value,
                false,
                pinned,
                elem_kind,
                WriteBarrierKind::FullWriteBarrier,
            );
            return;
        }
        let result_reg =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(reg_class_for(elem_kind), pinned));
        match opcode {
            EXPR_ARRAY_ATOMIC_ADD => {
                self.asm.atomic_add(
                    array.gp(),
                    index.gp(),
                    offset as usize,
                    value,
                    result_reg,
                    StoreType::for_value_kind(elem_kind),
                    Ptr::null(),
                    false,
                );
            }
            EXPR_ARRAY_ATOMIC_SUB => {
                self.asm.atomic_sub(
                    array.gp(),
                    index.gp(),
                    offset as usize,
                    value,
                    result_reg,
                    StoreType::for_value_kind(elem_kind),
                    Ptr::null(),
                    false,
                );
            }
            EXPR_ARRAY_ATOMIC_AND => {
                self.asm.atomic_and(
                    array.gp(),
                    index.gp(),
                    offset as usize,
                    value,
                    result_reg,
                    StoreType::for_value_kind(elem_kind),
                    Ptr::null(),
                    false,
                );
            }
            EXPR_ARRAY_ATOMIC_OR => {
                self.asm.atomic_or(
                    array.gp(),
                    index.gp(),
                    offset as usize,
                    value,
                    result_reg,
                    StoreType::for_value_kind(elem_kind),
                    Ptr::null(),
                    false,
                );
            }
            EXPR_ARRAY_ATOMIC_XOR => {
                self.asm.atomic_xor(
                    array.gp(),
                    index.gp(),
                    offset as usize,
                    value,
                    result_reg,
                    StoreType::for_value_kind(elem_kind),
                    Ptr::null(),
                    false,
                );
            }
            EXPR_ARRAY_ATOMIC_EXCHANGE => 'switch: {
                if is_reference(elem_kind) {
                    self.asm.atomic_exchange_tagged_pointer(
                        array.gp(),
                        index.gp(),
                        offset as usize,
                        value,
                        result_reg,
                        Ptr::null(),
                        pinned,
                    );
                    break 'switch;
                }
                self.asm.atomic_exchange(
                    array.gp(),
                    index.gp(),
                    offset as usize,
                    value,
                    result_reg,
                    StoreType::for_value_kind(elem_kind),
                    Ptr::null(),
                    false,
                );
            }
            _ => {
                unreachable!();
            }
        }
        self.asm.push_register(elem_kind, result_reg);
    }

    #[inline]
    pub unsafe fn array_atomic_compare_exchange(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        opcode: WasmOpcode,
        array_obj: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<ArrayIndexImmediate>,
        index_val: Ptr<ValueBaseNoValidationTag>,
        expected_val: Ptr<ValueBaseNoValidationTag>,
        new_val: Ptr<ValueBaseNoValidationTag>,
        order: AtomicMemoryOrder,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let offset = WasmArray::header_size_with_is_shared(imm.array_type.is_shared()).wrapping_sub(HEAP_OBJECT_TAG);
        let pinned = LiftoffRegList::new();
        let new_value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let expected_value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let index = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned));
        let array = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        if matches!(self.null_check_strategy, NullCheckStrategy::Explicit) {
            self.maybe_emit_null_check(decoder, array.gp(), pinned, array_obj.type_);
        }
        let implicit_null_check =
            array_obj.type_.is_nullable() && matches!(self.null_check_strategy, NullCheckStrategy::TrapHandler);
        self.bounds_check_array(decoder, implicit_null_check, array, index, pinned);
        let elem_kind = imm.array_type.element_type().kind();
        if !self.check_supported_type(decoder, elem_kind, c"array load".p()) {
            return;
        }
        let elem_size_shift = value_kind_size_log2(elem_kind);
        if elem_size_shift != 0 {
            self.asm.emit_i32_shli(index.gp(), index.gp(), elem_size_shift);
        }
        // Special implementation for unshared objects which don't guarantee aligned
        // i64 values.
        if !*array_obj.type_.is_shared().to_ref() && matches!(elem_kind, ValueKind::I64) {
            let result_reg =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(reg_class_for(elem_kind), pinned));
            self.load_object_field(decoder, result_reg, array.gp(), index.gp(), offset, elem_kind, true, false, pinned);
            let mut end = Label::new();
            let frozen = FreezeCacheState::new(self.asm.p());
            self.asm.emit_cond_jump(
                Condition::NOT_EQUAL,
                end.p(),
                elem_kind,
                result_reg.gp(),
                expected_value.gp(),
                frozen,
            );
            self.store_object_field(
                decoder,
                array.gp(),
                index.gp(),
                offset,
                new_value,
                false,
                pinned,
                elem_kind,
                WriteBarrierKind::FullWriteBarrier,
            );
            self.asm.bind(end.p());
            self.asm.push_register(elem_kind, result_reg);
            return;
        }
        let result_reg =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(reg_class_for(elem_kind), pinned));
        let offset_reg = index.gp();
        if is_reference(elem_kind) {
            self.asm.atomic_compare_exchange_tagged_pointer(
                array.gp(),
                offset_reg,
                offset as usize,
                expected_value,
                new_value,
                result_reg,
                Ptr::null(),
                pinned,
            );
        } else {
            self.asm.atomic_compare_exchange(
                array.gp(),
                offset_reg,
                offset as usize,
                expected_value,
                new_value,
                result_reg,
                StoreType::for_value_kind(elem_kind),
                Ptr::null(),
                false,
            );
        }
        self.asm.push_register(elem_kind, result_reg);
    }

    /// Pop a VarState and if needed transform it to an intptr.
    /// When truncating from u64 to u32, the {*high_word} is updated to contain
    /// the ORed combination of all high words.
    #[inline]
    pub unsafe fn pop_index_to_var_state(
        &self,
        high_word: Ptr<Register>,
        pinned: Ptr<LiftoffRegList>,
    ) -> LiftoffVarState {
        let slot = self.asm.pop_var_state();
        let is_64bit_value = matches!(slot.kind(), ValueKind::I64);
        // For memory32 on a 32-bit system or memory64 on a 64-bit system, there is
        // nothing to do.
        if is64() == is_64bit_value {
            if slot.is_reg() {
                pinned.set_liftoff_register(slot.reg());
            }
            return slot;
        }
        // {I64} constants will be stored as 32-bit integers in the {VarState} and
        // will be sign-extended later. Hence we can return constants if they are
        // positive (such that sign-extension and zero-extension are identical).
        if slot.is_const() && (matches!(INT_PTR_KIND, ValueKind::I32) || slot.i32_const() >= 0) {
            return LiftoffVarState::with_offset(INT_PTR_KIND, slot.i32_const(), 0);
        }
        // For memory32 on 64-bit hosts, zero-extend.
        rt::dcheck!(!is_64bit_value); // Handled above.
        let reg = self.asm.load_to_modifiable_register(slot, *pinned);
        self.asm.emit_u32_to_uintptr(reg.gp(), reg.gp());
        pinned.set_liftoff_register(reg);
        LiftoffVarState::with_value(INT_PTR_KIND, reg, 0)
    }

    /// This is a helper function that traps with TableOOB if any bit is set in
    /// `high_word`. It is meant to be used after `pop_index_to_var_state()` to check
    /// if the conversion was valid.
    /// Note that this is suboptimal as we add an OOL code for this special
    /// condition, and there's also another conditional trap in the caller builtin.
    /// However, it only applies for the rare case of 32-bit platforms with
    /// table64.
    #[inline]
    // DCHECK_EQ(no_reg, high_word);
    pub unsafe fn check_high_word_empty_for_table_type(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        high_word: Register,
        pinned: Ptr<LiftoffRegList>,
    ) {
    }

    /// Same as {pop_index_to_var_state}, but can take a VarState in the middle of the
    /// stack without popping it.
    /// For 64-bit values on 32-bit systems, the resulting VarState will contain a
    /// single register whose value will be kMaxUint32 if the high word had any
    /// bits set.
    #[inline]
    pub unsafe fn index_to_var_state_saturating(
        &self,
        stack_index: i32,
        pinned: Ptr<LiftoffRegList>,
    ) -> LiftoffVarState {
        rt::dcheck!(0 <= stack_index);
        rt::dcheck!((stack_index as i128) < self.asm.cache_state_mut().stack_height() as i128);
        let slot = self.asm.cache_state_mut().stack_state.end_mut().offset((-1 - stack_index) as isize);
        let is_mem64 = matches!(slot.kind(), ValueKind::I64);
        // For memory32 on a 32-bit system or memory64 on a 64-bit system, there is
        // nothing to do.
        if (SYSTEM_POINTER_SIZE == INT64_SIZE) == is_mem64 {
            if slot.is_reg() {
                pinned.set_liftoff_register(slot.reg());
            }
            return *slot;
        }
        // {I64} constants will be stored as 32-bit integers in the {VarState} and
        // will be sign-extended later. Hence we can return constants if they are
        // positive (such that sign-extension and zero-extension are identical).
        if slot.is_const() && (matches!(INT_PTR_KIND, ValueKind::I32) || slot.i32_const() >= 0) {
            return LiftoffVarState::with_offset(INT_PTR_KIND, slot.i32_const(), 0);
        }
        let reg = self.asm.load_to_modifiable_register(*slot, *pinned);
        // For memory32 on 64-bit hosts, zero-extend.
        rt::dcheck!(!is_mem64); // Handled above.
        self.asm.emit_u32_to_uintptr(reg.gp(), reg.gp());
        pinned.set_liftoff_register(reg);
        LiftoffVarState::with_value(INT_PTR_KIND, reg, 0)
    }

    /// Same as {pop_index_to_var_state}, but saturates 64-bit values on 32-bit
    /// platforms like {index_to_var_state_saturating}.
    #[inline]
    pub unsafe fn pop_index_to_var_state_saturating(&self, pinned: Ptr<LiftoffRegList>) -> LiftoffVarState {
        let result = self.index_to_var_state_saturating(0, pinned);
        self.asm.drop_values(1);
        result
    }

    #[inline]
    pub unsafe fn memory_init(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<MemoryInitImmediate>,
        p3: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let mut mem_offsets_high_word = NO_REG;
        let mut pinned = LiftoffRegList::new();
        let size = self.asm.pop_var_state();
        if size.is_reg() {
            pinned.set_liftoff_register(size.reg());
        }
        let src = self.asm.pop_var_state();
        if src.is_reg() {
            pinned.set_liftoff_register(src.reg());
        }
        // DCHECK(MatchingMemTypeOnTopOfStack(imm.memory.memory));
        let dst = self.pop_index_to_var_state(mem_offsets_high_word.p(), pinned.p());
        let mut instance_data = self.asm.cache_state_mut().cached_instance_data;
        if instance_data.eq(NO_REG.base) {
            instance_data = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned).gp();
            self.asm.load_instance_data_from_frame(instance_data);
        }
        pinned.set(instance_data);
        // TODO(crbug.com/41480344): The stack state in the OOL code should reflect
        // the state before popping any values (for a better debugging experience).
        if mem_offsets_high_word.ne(NO_REG.base) {
            // If any high word has bits set, jump to the OOB trap.
            let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapMemOutOfBounds);
            self.asm.emit_cond_jump(
                Condition::NOT_ZERO_,
                trap.label(),
                ValueKind::I32,
                mem_offsets_high_word,
                NO_REG,
                *trap.frozen(),
            );
            pinned.clear_register(mem_offsets_high_word);
        }
        let result = self.generate_c_call(
            ValueKind::I32,
            initializer_list::of(&[
                LiftoffVarState::with_value(INT_PTR_KIND, LiftoffRegister::new(instance_data), 0),
                LiftoffVarState::with_offset(ValueKind::I32, imm.memory.index as i32, 0),
                dst,
                src,
                LiftoffVarState::with_offset(ValueKind::I32, imm.data_segment.index as i32, 0),
                size,
            ]),
            ExternalReference::wasm_memory_init(),
        );
        let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapMemOutOfBounds);
        self.asm.emit_cond_jump(Condition::EQUAL, trap.label(), ValueKind::I32, result.gp(), NO_REG, *trap.frozen());
    }

    #[inline]
    pub unsafe fn data_drop(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, imm: Ptr<IndexImmediate>) {
        let pinned = LiftoffRegList::new();
        let mut instance_data = self.asm.cache_state_mut().cached_instance_data;
        if instance_data.eq(NO_REG.base) {
            instance_data =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
            self.asm.load_instance_data_from_frame(instance_data);
        }
        self.generate_c_call(
            ValueKind::Void,
            initializer_list::of(&[
                LiftoffVarState::with_value(INT_PTR_KIND, LiftoffRegister::new(instance_data), 0),
                LiftoffVarState::with_offset(ValueKind::I32, imm.index as i32, 0),
            ]),
            ExternalReference::wasm_data_drop(),
        );
    }

    #[inline]
    pub unsafe fn memory_copy(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<MemoryCopyImmediate>,
        p3: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let mut mem_offsets_high_word = NO_REG;
        let mut pinned = LiftoffRegList::new();
        // The type of {size} is the min of {src} and {dst} (where {kI32 < I64}).
        // DCHECK(MatchingAddressTypeOnTopOfStack(imm.memory_dst.memory->is_memory64() &&
        //     imm.memory_src.memory->is_memory64()));
        let size = self.pop_index_to_var_state(mem_offsets_high_word.p(), pinned.p());
        // DCHECK(MatchingMemTypeOnTopOfStack(imm.memory_src.memory));
        let src = self.pop_index_to_var_state(mem_offsets_high_word.p(), pinned.p());
        // DCHECK(MatchingMemTypeOnTopOfStack(imm.memory_dst.memory));
        let dst = self.pop_index_to_var_state(mem_offsets_high_word.p(), pinned.p());
        let mut instance_data = self.asm.cache_state_mut().cached_instance_data;
        if instance_data.eq(NO_REG.base) {
            instance_data = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned).gp();
            self.asm.load_instance_data_from_frame(instance_data);
        }
        pinned.set(instance_data);
        // TODO(crbug.com/41480344): The stack state in the OOL code should reflect
        // the state before popping any values (for a better debugging experience).
        // DCHECK_IMPLIES(Is64(), mem_offsets_high_word == no_reg);
        if !is64() && mem_offsets_high_word.ne(NO_REG.base) {
            // If any high word has bits set, jump to the OOB trap.
            let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapMemOutOfBounds);
            self.asm.emit_cond_jump(
                Condition::NOT_ZERO_,
                trap.label(),
                ValueKind::I32,
                mem_offsets_high_word,
                NO_REG,
                *trap.frozen(),
            );
        }
        let result = self.generate_c_call(
            ValueKind::I32,
            initializer_list::of(&[
                LiftoffVarState::with_value(INT_PTR_KIND, LiftoffRegister::new(instance_data), 0),
                LiftoffVarState::with_offset(ValueKind::I32, imm.memory_dst.index as i32, 0),
                LiftoffVarState::with_offset(ValueKind::I32, imm.memory_src.index as i32, 0),
                dst,
                src,
                size,
            ]),
            ExternalReference::wasm_memory_copy(),
        );
        let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapMemOutOfBounds);
        self.asm.emit_cond_jump(Condition::EQUAL, trap.label(), ValueKind::I32, result.gp(), NO_REG, *trap.frozen());
    }

    #[inline]
    pub unsafe fn memory_fill(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<MemoryIndexImmediate>,
        p3: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let mut mem_offsets_high_word = NO_REG;
        let mut pinned = LiftoffRegList::new();
        // DCHECK(MatchingMemTypeOnTopOfStack(imm.memory));
        let size = self.pop_index_to_var_state(mem_offsets_high_word.p(), pinned.p());
        let value = self.asm.pop_var_state();
        if value.is_reg() {
            pinned.set_liftoff_register(value.reg());
        }
        // DCHECK(MatchingMemTypeOnTopOfStack(imm.memory));
        let dst = self.pop_index_to_var_state(mem_offsets_high_word.p(), pinned.p());
        let mut instance_data = self.asm.cache_state_mut().cached_instance_data;
        if instance_data.eq(NO_REG.base) {
            instance_data = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned).gp();
            self.asm.load_instance_data_from_frame(instance_data);
        }
        pinned.set(instance_data);
        // TODO(crbug.com/41480344): The stack state in the OOL code should reflect
        // the state before popping any values (for a better debugging experience).
        if mem_offsets_high_word.ne(NO_REG.base) {
            // If any high word has bits set, jump to the OOB trap.
            let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapMemOutOfBounds);
            self.asm.emit_cond_jump(
                Condition::NOT_ZERO_,
                trap.label(),
                ValueKind::I32,
                mem_offsets_high_word,
                NO_REG,
                *trap.frozen(),
            );
        }
        let result = self.generate_c_call(
            ValueKind::I32,
            initializer_list::of(&[
                LiftoffVarState::with_value(INT_PTR_KIND, LiftoffRegister::new(instance_data), 0),
                LiftoffVarState::with_offset(ValueKind::I32, imm.index as i32, 0),
                dst,
                value,
                size,
            ]),
            ExternalReference::wasm_memory_fill(),
        );
        let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapMemOutOfBounds);
        self.asm.emit_cond_jump(Condition::EQUAL, trap.label(), ValueKind::I32, result.gp(), NO_REG, *trap.frozen());
    }

    #[inline]
    pub unsafe fn load_smi(&self, reg: LiftoffRegister, value: i32) {
        let smi_value = Smi::from_int(value).ptr();
        self.asm.load_constant(reg, {
            rt::local!(v = WasmValue::construct_from_i32(smi_value as i32));
            *v
        });
    }

    #[inline]
    pub unsafe fn load_smi_constant(&self, constant: i32, pinned: Ptr<LiftoffRegList>) -> LiftoffVarState {
        let smi_const = Smi::from_int(constant).ptr() as i32;
        LiftoffVarState::with_offset(ValueKind::I32, smi_const, 0)
    }

    #[inline]
    pub unsafe fn table_init(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<TableInitImmediate>,
        p3: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let mut pinned = LiftoffRegList::new();
        let table_index = self.load_smi_constant(imm.table.index as i32, pinned.p());
        let segment_index = self.load_smi_constant(imm.element_segment.index as i32, pinned.p());
        let size = self.asm.pop_var_state();
        if size.is_reg() {
            pinned.set_liftoff_register(size.reg());
        }
        let src = self.asm.pop_var_state();
        if src.is_reg() {
            pinned.set_liftoff_register(src.reg());
        }
        let mut index_high_word = NO_REG;
        let dst = self.pop_index_to_var_state(index_high_word.p(), pinned.p());
        // Trap if any bit in high word was set.
        self.check_high_word_empty_for_table_type(decoder, index_high_word, pinned.p());
        {
            rt::local!(t, FixedSizeSignature<ValueKind, 0, 5, 5>);
            self.call_builtin(
                builtin::WasmTableInit,
                ({
                    FixedSizeSignature0::<ValueKind>::params_with_5_param_types(
                        t,
                        INT_PTR_KIND,
                        ValueKind::I32,
                        ValueKind::I32,
                        SMI_KIND,
                        SMI_KIND,
                    );
                    t
                })
                .cast(),
                initializer_list::of(&[dst, src, size, table_index, segment_index]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
    }

    #[inline]
    pub unsafe fn elem_drop(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>, imm: Ptr<IndexImmediate>) {
        let pinned = LiftoffRegList::new();
        let element_segments =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        const {
            assert!(
                WasmTrustedInstanceData::ELEMENT_SEGMENTS_OFFSET_END as i32 + 1
                    - WasmTrustedInstanceData::ELEMENT_SEGMENTS_OFFSET as i32
                    == TAGGED_SIZE,
                "field in WasmTrustedInstanceData does not have the expected size"
            )
        };
        self.asm.load_tagged_pointer_from_instance(
            element_segments,
            self.load_instance_into_register(pinned, element_segments),
            WasmTrustedInstanceData::ELEMENT_SEGMENTS_OFFSET as i32,
        );
        let seg_index = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.asm.load_constant(seg_index, {
            rt::local!(
                v = WasmValue::construct_from_i32(
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(imm.index as i32)
                        .wrapping_sub(HEAP_OBJECT_TAG)
                )
            );
            *v
        });
        // Mark the segment as dropped by setting it to the empty fixed array.
        let empty_fixed_array =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        self.asm.load_full_pointer(
            empty_fixed_array,
            ROOT_REGISTER,
            IsolateData::root_slot_offset(RootIndex::EmptyFixedArray),
        );
        self.asm.store_tagged_pointer(
            element_segments,
            seg_index.gp(),
            0,
            empty_fixed_array,
            pinned,
            Ptr::null(),
            WriteBarrierKind::FullWriteBarrier,
        );
    }

    #[inline]
    pub unsafe fn table_copy(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<TableCopyImmediate>,
        p3: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let mut index_high_word = NO_REG;
        let mut pinned = LiftoffRegList::new();
        let table_src_index = self.load_smi_constant(imm.table_src.index as i32, pinned.p());
        let table_dst_index = self.load_smi_constant(imm.table_dst.index as i32, pinned.p());
        let size = self.pop_index_to_var_state(index_high_word.p(), pinned.p());
        let src = self.pop_index_to_var_state(index_high_word.p(), pinned.p());
        let dst = self.pop_index_to_var_state(index_high_word.p(), pinned.p());
        // Trap if any bit in the combined high words was set.
        self.check_high_word_empty_for_table_type(decoder, index_high_word, pinned.p());
        {
            rt::local!(t, FixedSizeSignature<ValueKind, 0, 5, 5>);
            self.call_builtin(
                builtin::WasmTableCopy,
                ({
                    FixedSizeSignature0::<ValueKind>::params_with_5_param_types(
                        t,
                        INT_PTR_KIND,
                        INT_PTR_KIND,
                        INT_PTR_KIND,
                        SMI_KIND,
                        SMI_KIND,
                    );
                    t
                })
                .cast(),
                initializer_list::of(&[dst, src, size, table_dst_index, table_src_index]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.maybe_osr();
    }

    #[inline]
    pub unsafe fn table_grow(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<TableIndexImmediate>,
        p3: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let mut pinned = LiftoffRegList::new();
        let table_index_reg =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.load_smi(table_index_reg, imm.index as i32);
        let table_index = LiftoffVarState::with_value(SMI_KIND, table_index_reg, 0);
        // If `delta` is, OOB table.grow should return -1.
        let delta = self.pop_index_to_var_state_saturating(pinned.p());
        let value = self.asm.pop_var_state();
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 3, 4>);
            self.call_builtin(
                builtin::WasmTableGrow,
                ({
                    FixedSizeSignature0::returns(t.p(), SMI_KIND);
                    t.params_with_3_param_types_2(t_2.p(), SMI_KIND, INT_PTR_KIND, ValueKind::RefNull);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[table_index, delta, value]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.maybe_osr();
        self.asm.p().cast::<MacroAssembler>().smi_to_int32(RETURN_REGISTER0);
        if imm.table.is_table64() {
            let mut result64 = LiftoffRegister::new(RETURN_REGISTER0);
            if NEED_I64_REG_PAIR {
                result64 = LiftoffRegister::for_pair(RETURN_REGISTER0, RETURN_REGISTER1);
            }
            self.asm.emit_type_conversion(
                EXPR_I64_S_CONVERT_I32,
                result64,
                LiftoffRegister::new(RETURN_REGISTER0),
                Ptr::null(),
            );
            self.asm.push_register(ValueKind::I64, result64);
        } else {
            self.asm.push_register(ValueKind::I32, LiftoffRegister::new(RETURN_REGISTER0));
        }
    }

    #[inline]
    pub unsafe fn table_size(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<TableIndexImmediate>,
        p3: Ptr<ValueBaseNoValidationTag>,
    ) {
        // We have to look up instance->tables[table_index].length.

        let pinned = LiftoffRegList::new();
        // Get the number of calls array address.
        let tables = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        const {
            assert!(
                WasmTrustedInstanceData::TABLES_OFFSET_END as i32 + 1 - WasmTrustedInstanceData::TABLES_OFFSET as i32
                    == TAGGED_SIZE,
                "field in WasmTrustedInstanceData does not have the expected size"
            )
        };
        self.asm.load_tagged_pointer_from_instance(
            tables,
            self.load_instance_into_register(pinned, tables),
            WasmTrustedInstanceData::TABLES_OFFSET as i32,
        );
        let table = tables;
        self.asm.load_tagged_pointer(
            table,
            tables,
            NO_REG,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(imm.index as i32).wrapping_sub(HEAP_OBJECT_TAG),
            Ptr::null(),
            false,
        );
        let length_field_size = WasmTableObject::CURRENT_LENGTH_OFFSET_END
            .wrapping_sub(offset_of!(WasmTableObject, current_length) as i32)
            .wrapping_add(1);
        let result = table;
        self.asm.load(
            LiftoffRegister::new(result),
            table,
            NO_REG,
            offset_of!(WasmTableObject, current_length) - HEAP_OBJECT_TAG as usize,
            LoadType::new(if length_field_size == 4 { LoadTypeValue::I32Load } else { LoadTypeValue::I64Load }),
            Ptr::null(),
            false,
            false,
            false,
        );
        self.asm.p().cast::<MacroAssembler>().smi_untag(result);
        if imm.table.is_table64() {
            let mut result64 = LiftoffRegister::new(result);
            if NEED_I64_REG_PAIR {
                result64 = LiftoffRegister::for_pair(
                    result,
                    self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned).gp(),
                );
            }
            self.asm.emit_type_conversion(EXPR_I64_S_CONVERT_I32, result64, LiftoffRegister::new(result), Ptr::null());
            self.asm.push_register(ValueKind::I64, result64);
        } else {
            self.asm.push_register(ValueKind::I32, LiftoffRegister::new(result));
        }
    }

    #[inline]
    pub unsafe fn table_fill(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<TableIndexImmediate>,
        p3: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let mut high_words = NO_REG;
        let mut pinned = LiftoffRegList::new();
        let table_index = self.load_smi_constant(imm.index as i32, pinned.p());
        let count = self.pop_index_to_var_state(high_words.p(), pinned.p());
        let value = self.asm.pop_var_state();
        if value.is_reg() {
            pinned.set_liftoff_register(value.reg());
        }
        let start = self.pop_index_to_var_state(high_words.p(), pinned.p());
        // Trap if any bit in the combined high words was set.
        self.check_high_word_empty_for_table_type(decoder, high_words, pinned.p());
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 0, 4, 4>);
            self.call_builtin(
                builtin::WasmTableFill,
                ({
                    FixedSizeSignature0::params_with_4_param_types(
                        t.p(),
                        INT_PTR_KIND,
                        INT_PTR_KIND,
                        SMI_KIND,
                        ValueKind::RefNull,
                    );
                    t.p()
                })
                .cast(),
                initializer_list::of(&[start, count, table_index, value]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
    }

    #[inline]
    pub unsafe fn get_rtt(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        index: ModuleTypeIndex,
        type_: Ptr<TypeDefinition>,
        descriptor_value: Ptr<ValueBaseNoValidationTag>,
    ) -> LiftoffRegister {
        if !type_.has_descriptor() {
            return self.rtt_canon(decoder, index, LiftoffRegList::new());
        }
        self.get_rtt_from_descriptor_on_stack(decoder, descriptor_value)
    }

    #[inline]
    pub unsafe fn get_rtt_from_descriptor_on_stack(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        descriptor_value: Ptr<ValueBaseNoValidationTag>,
    ) -> LiftoffRegister {
        let pinned = LiftoffRegList::new();
        let descriptor = pinned.set_liftoff_register(self.asm.pop_to_register(LiftoffRegList::new()));
        if V8_FLAGS.wasm_merged_descriptors.to_value() {
            // The descriptor is the RTT, but we have to check if it's null, and
            // there's no load that could trigger an implicit check.
            if descriptor_value.type_.is_nullable() {
                self.maybe_emit_null_check(decoder, descriptor.gp(), pinned, descriptor_value.type_);
            }
            return descriptor;
        }
        let pair { first: explicit_check, second: implicit_check } =
            self.null_checks_for_struct_op(descriptor_value.type_, 0);
        if explicit_check {
            self.maybe_emit_null_check(decoder, descriptor.gp(), pinned, descriptor_value.type_);
        }
        let rtt = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned);
        self.load_object_field(
            decoder,
            rtt,
            descriptor.gp(),
            NO_REG,
            WasmStruct::HEADER_SIZE - HEAP_OBJECT_TAG,
            ValueKind::Ref,
            false,
            implicit_check,
            pinned,
        );
        rtt
    }

    #[inline]
    pub unsafe fn get_first_field_if_prototype(
        &self,
        struct_type: Ptr<StructType>,
        initial_values_on_stack: bool,
        pinned: LiftoffRegList,
    ) -> LiftoffVarState {
        // If the first field might be a JS prototype, we must pass it along.
        // Otherwise, to satisfy the parameter count, we pass Smi(0).
        if initial_values_on_stack && struct_type.first_field_can_be_prototype() {
            let slot = struct_type.field_count().wrapping_neg() as i32;
            return *self.asm.cache_state_mut().stack_state.end_mut().offset(slot as isize);
        }
        let reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned);
        self.load_smi(reg, 0);
        LiftoffVarState::with_value(ValueKind::Ref, reg, 0)
    }

    #[inline]
    pub unsafe fn struct_new(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<StructIndexImmediate>,
        descriptor: Ptr<ValueBaseNoValidationTag>,
        initial_values_on_stack: bool,
    ) {
        if !self.max_steps.is_null() && !initial_values_on_stack && imm.struct_type.field_count() > 0 {
            // Charge proportional to the number of fields for `struct.new_default`.
            // The fields are initialized with default values, which were not
            // individually charged for (unlike `struct.new` where each initial value
            // is pushed onto the stack and charged for).
            self.check_max_steps(
                decoder,
                VariantRegister::from_arg_0::<_, i32>(imm.struct_type.field_count() as i32),
                LiftoffRegList::new(),
            );
        }
        let type_ = decoder.module.type_(imm.index);
        let rtt = self.get_rtt(decoder, imm.index, type_, descriptor);
        if type_.is_descriptor() {
            let first_field = self.get_first_field_if_prototype(
                imm.struct_type,
                initial_values_on_stack,
                LiftoffRegList::with_regs(rtt),
            );
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 3, 4>);
            self.call_builtin(
                builtin::WasmAllocateDescriptorStruct,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_3_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::I32, ValueKind::Ref);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[
                    LiftoffVarState::with_value(ValueKind::Ref, rtt, 0),
                    LiftoffVarState::with_offset(ValueKind::I32, imm.index.index as i32, 0),
                    first_field,
                ]),
                decoder.position(),
            );
        } else {
            let is_shared = type_.is_shared;
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                if *is_shared.to_ref() {
                    builtin::WasmAllocateSharedStructWithRtt
                } else {
                    builtin::WasmAllocateStructWithRtt
                },
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[
                    LiftoffVarState::with_value(ValueKind::Ref, rtt, 0),
                    LiftoffVarState::with_offset(ValueKind::I32, WasmStruct::size(imm.struct_type), 0),
                ]),
                decoder.position(),
            );
        }
        let obj = LiftoffRegister::new(RETURN_REGISTER0);
        let pinned = LiftoffRegList::with_regs(obj);
        let in_old_space =
            *type_.is_shared.to_ref() || type_.is_descriptor() || FlagValues::SINGLE_GENERATION.to_value();
        let mut i = imm.struct_type.field_count();
        while i > 0 {
            i -= 1;
            let offset = self.struct_field_offset(imm.struct_type, i as i32);
            let field_type = imm.struct_type.field(i);
            let value = pinned.set_liftoff_register(if initial_values_on_stack {
                self.asm.pop_to_register(pinned)
            } else {
                self.asm.get_unused_register_reg_class(reg_class_for(field_type.kind()), pinned)
            });
            if !initial_values_on_stack {
                if !self.check_supported_type(decoder, field_type.kind(), c"default value".p()) {
                    return;
                }
                self.set_default_value(value, field_type);
            }
            // Skipping the write barrier is safe as long as:
            // {obj} is freshly allocated, and
            // {obj} is in new-space.
            // OR
            // {!initial_values_on_stack}, i.e., only RO-space objects as fields.
            // There currently is no shared new-space, and descriptors are allocated
            // in old-space as an optimization.
            let write_barrier: WriteBarrierKind = if in_old_space && initial_values_on_stack && field_type.is_ref() {
                WriteBarrierKind::FullWriteBarrier
            } else {
                WriteBarrierKind::NoWriteBarrier
            };
            self.store_object_field(
                decoder,
                obj.gp(),
                NO_REG,
                offset,
                value,
                false,
                pinned,
                field_type.kind(),
                write_barrier,
            );
            pinned.clear(value);
        }
        if *type_.is_shared.to_ref() {
            self.asm.atomic_fence(atomic_memory_order::ACQ_REL);
        }
        // If this assert fails then initialization of padding field might be
        // necessary.
        const {
            assert!(
                Heap::MIN_OBJECT_SIZE_IN_TAGGED_WORDS == 2 && WasmStruct::HEADER_SIZE == 2 * TAGGED_SIZE,
                "empty struct might require initialization of padding field"
            )
        };
        self.asm.push_register(ValueKind::Ref, obj);
    }

    #[inline]
    pub unsafe fn struct_new_no_validation_tag(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<StructIndexImmediate>,
        descriptor: Ptr<ValueBaseNoValidationTag>,
        args: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.struct_new(decoder, imm, descriptor, true);
    }

    #[inline]
    pub unsafe fn struct_new_default(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<StructIndexImmediate>,
        descriptor: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.struct_new(decoder, imm, descriptor, false);
    }

    #[inline]
    pub unsafe fn struct_get(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        struct_obj: Ptr<ValueBaseNoValidationTag>,
        field: Ptr<FieldImmediate>,
        is_signed: bool,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let struct_type = field.struct_imm.struct_type;
        let field_kind = struct_type.field(field.field_imm.index).kind();
        if !self.check_supported_type(decoder, field_kind, c"field load".p()) {
            return;
        }
        let offset = self.struct_field_offset(struct_type, field.field_imm.index as i32);
        let pinned = LiftoffRegList::new();
        let obj = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let pair { first: explicit_check, second: implicit_check } =
            self.null_checks_for_struct_op(struct_obj.type_, field.field_imm.index as i32);
        if explicit_check {
            self.maybe_emit_null_check(decoder, obj.gp(), pinned, struct_obj.type_);
        }
        let value = self.asm.get_unused_register_reg_class(reg_class_for(field_kind), pinned);
        self.load_object_field(decoder, value, obj.gp(), NO_REG, offset, field_kind, is_signed, implicit_check, pinned);
        self.asm.push_register(unpacked(field_kind), value);
    }

    #[inline]
    pub unsafe fn struct_atomic_get(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        struct_obj: Ptr<ValueBaseNoValidationTag>,
        field: Ptr<FieldImmediate>,
        is_signed: bool,
        memory_order: AtomicMemoryOrder,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let struct_type = field.struct_imm.struct_type;
        let field_kind = struct_type.field(field.field_imm.index).kind();
        let offset = self.struct_field_offset(struct_type, field.field_imm.index as i32);
        let pinned = LiftoffRegList::new();
        let obj = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let pair { first: explicit_check, second: implicit_check } =
            self.null_checks_for_struct_op(struct_obj.type_, field.field_imm.index as i32);
        if explicit_check {
            self.maybe_emit_null_check(decoder, obj.gp(), pinned, struct_obj.type_);
        }
        let value = self.asm.get_unused_register_reg_class(reg_class_for(field_kind), pinned);
        self.load_atomic_object_field(
            decoder,
            value,
            obj.gp(),
            NO_REG,
            offset,
            field_kind,
            is_signed,
            implicit_check,
            memory_order,
            pinned,
        );
        self.asm.push_register(unpacked(field_kind), value);
    }

    #[inline]
    pub unsafe fn struct_set(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        struct_obj: Ptr<ValueBaseNoValidationTag>,
        field: Ptr<FieldImmediate>,
        field_value: Ptr<ValueBaseNoValidationTag>,
    ) {
        let struct_type = field.struct_imm.struct_type;
        let field_kind = struct_type.field(field.field_imm.index).kind();
        let offset = self.struct_field_offset(struct_type, field.field_imm.index as i32);
        let pinned = LiftoffRegList::new();
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let obj = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let pair { first: explicit_check, second: implicit_check } =
            self.null_checks_for_struct_op(struct_obj.type_, field.field_imm.index as i32);
        if explicit_check {
            self.maybe_emit_null_check(decoder, obj.gp(), pinned, struct_obj.type_);
        }
        self.store_object_field(
            decoder,
            obj.gp(),
            NO_REG,
            offset,
            value,
            implicit_check,
            pinned,
            field_kind,
            WriteBarrierKind::FullWriteBarrier,
        );
    }

    #[inline]
    pub unsafe fn struct_atomic_set(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        struct_obj: Ptr<ValueBaseNoValidationTag>,
        field: Ptr<FieldImmediate>,
        field_value: Ptr<ValueBaseNoValidationTag>,
        memory_order: AtomicMemoryOrder,
    ) {
        // TODO(mliedtke): Merge this with the struct_set (same question for similar
        // atomic operations)?
        let struct_type = field.struct_imm.struct_type;
        let field_kind = struct_type.field(field.field_imm.index).kind();
        let offset = self.struct_field_offset(struct_type, field.field_imm.index as i32);
        let pinned = LiftoffRegList::new();
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let obj = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let pair { first: explicit_check, second: implicit_check } =
            self.null_checks_for_struct_op(struct_obj.type_, field.field_imm.index as i32);
        if explicit_check {
            self.maybe_emit_null_check(decoder, obj.gp(), pinned, struct_obj.type_);
        }
        self.store_atomic_object_field(
            decoder,
            obj.gp(),
            NO_REG,
            offset,
            value,
            implicit_check,
            pinned,
            field_kind,
            memory_order,
        );
    }

    #[inline]
    pub unsafe fn array_new(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<ArrayIndexImmediate>,
        initial_value_on_stack: bool,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        // Max length check.
        let length = self
            .asm
            .load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-1), LiftoffRegList::new());
        let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapArrayTooLarge);
        self.asm.emit_i32_cond_jumpi(
            Condition::UNSIGNED_GREATER_THAN,
            trap.label(),
            length.gp(),
            WasmArray::max_length(imm.array_type),
            *trap.frozen(),
        );
        let elem_type = imm.array_type.element_type();
        let elem_kind = elem_type.kind();
        let elem_size = value_kind_size(elem_kind);
        let is_shared = imm.array_type.is_shared();
        // Allocate the array.
        let rtt = self.rtt_canon(decoder, imm.index, LiftoffRegList::new());
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 3, 4>);
            self.call_builtin(
                if *is_shared.to_ref() {
                    builtin::WasmAllocateSharedArray_Uninitialized
                } else {
                    builtin::WasmAllocateArray_Uninitialized
                },
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_3_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::I32, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[
                    LiftoffVarState::with_value(ValueKind::Ref, rtt, 0),
                    /* length */ *self.asm.cache_state_mut().stack_state.end_mut().offset(-1),
                    LiftoffVarState::with_offset(ValueKind::I32, elem_size, 0),
                ]),
                decoder.position(),
            );
        }
        self.maybe_osr();
        let obj = LiftoffRegister::new(RETURN_REGISTER0);
        let pinned = LiftoffRegList::with_regs(obj);
        let length = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned));
        let value =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(reg_class_for(elem_kind), pinned));
        if initial_value_on_stack {
            self.asm.pop_to_fixed_register(value);
        } else {
            if !self.check_supported_type(decoder, elem_kind, c"default value".p()) {
                return;
            }
            self.set_default_value(value, elem_type);
        }
        let index = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.asm.load_constant(index, {
            rt::local!(v = WasmValue::construct_from_i32(0));
            *v
        });
        // Initialize the array's elements.
        // Skipping the write barrier is safe as long as:
        // {obj} is freshly allocated, and
        // {obj} is in new-space.
        // OR
        // {value} is read-only.
        let in_old_space = *is_shared.to_ref() || FlagValues::SINGLE_GENERATION.to_value();
        self.array_fill_impl(
            decoder,
            pinned,
            obj,
            index,
            value,
            length,
            elem_kind,
            is_shared,
            if in_old_space && imm.array_type.element_type().is_ref() && initial_value_on_stack {
                WriteBarrierKind::FullWriteBarrier
            } else {
                WriteBarrierKind::NoWriteBarrier
            },
        );
        if *is_shared.to_ref() {
            self.asm.atomic_fence(atomic_memory_order::ACQ_REL);
        }
        self.asm.push_register(ValueKind::Ref, obj);
    }

    #[inline]
    pub unsafe fn array_new_no_validation_tag(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<ArrayIndexImmediate>,
        length_value: Ptr<ValueBaseNoValidationTag>,
        initial_value: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.array_new(decoder, imm, true);
    }

    #[inline]
    pub unsafe fn array_new_default(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<ArrayIndexImmediate>,
        length: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.array_new(decoder, imm, false);
    }

    #[inline]
    pub unsafe fn array_fill(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<ArrayIndexImmediate>,
        array: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
        p6: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        // Null check.
        let pinned = LiftoffRegList::new();
        let array_reg = pinned.set_liftoff_register(self.asm.peek_to_register(3, pinned));
        if matches!(self.null_check_strategy, NullCheckStrategy::Explicit) {
            self.maybe_emit_null_check(decoder, array_reg.gp(), pinned, array.type_);
        }
        // Bounds checks.
        let array_length = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        let implicit_null_check =
            array.type_.is_nullable() && matches!(self.null_check_strategy, NullCheckStrategy::TrapHandler);
        self.load_object_field(
            decoder,
            array_length,
            array_reg.gp(),
            NO_REG,
            (offset_of!(WasmArray, length) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            ValueKind::I32,
            false,
            implicit_null_check,
            pinned,
        );
        let index = pinned.set_liftoff_register(self.asm.peek_to_register(2, pinned));
        let length = pinned.set_liftoff_register(self.asm.peek_to_register(0, pinned));
        let index_plus_length =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        rt::dcheck!(!index_plus_length.eq(array_length));
        self.asm.emit_i32_add(index_plus_length.gp(), length.gp(), index.gp());
        let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapArrayOutOfBounds);
        self.asm.emit_cond_jump(
            Condition::UNSIGNED_GREATER_THAN,
            trap.label(),
            ValueKind::I32,
            index_plus_length.gp(),
            array_length.gp(),
            *trap.frozen(),
        );
        // Guard against overflow.
        self.asm.emit_cond_jump(
            Condition::UNSIGNED_GREATER_THAN,
            trap.label(),
            ValueKind::I32,
            index.gp(),
            index_plus_length.gp(),
            *trap.frozen(),
        );
        let pinned = LiftoffRegList::new();
        let length = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned));
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let index = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned));
        let obj = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.array_fill_impl(
            decoder,
            pinned,
            obj,
            index,
            value,
            length,
            imm.array_type.element_type().kind(),
            imm.array_type.is_shared(),
            if imm.array_type.element_type().is_ref() {
                WriteBarrierKind::FullWriteBarrier
            } else {
                WriteBarrierKind::NoWriteBarrier
            },
        );
    }

    #[inline]
    pub unsafe fn array_get(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        array_obj: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<ArrayIndexImmediate>,
        index_val: Ptr<ValueBaseNoValidationTag>,
        is_signed: bool,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let index = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned));
        let array = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        if matches!(self.null_check_strategy, NullCheckStrategy::Explicit) {
            self.maybe_emit_null_check(decoder, array.gp(), pinned, array_obj.type_);
        }
        let implicit_null_check =
            array_obj.type_.is_nullable() && matches!(self.null_check_strategy, NullCheckStrategy::TrapHandler);
        self.bounds_check_array(decoder, implicit_null_check, array, index, pinned);
        let elem_kind = imm.array_type.element_type().kind();
        if !self.check_supported_type(decoder, elem_kind, c"array load".p()) {
            return;
        }
        let elem_size_shift = value_kind_size_log2(elem_kind);
        if elem_size_shift != 0 {
            self.asm.emit_i32_shli(index.gp(), index.gp(), elem_size_shift);
        }
        let value = self.asm.get_unused_register_reg_class(reg_class_for(elem_kind), pinned);
        self.load_object_field(
            decoder,
            value,
            array.gp(),
            index.gp(),
            WasmArray::header_size_with_is_shared(imm.array_type.is_shared()).wrapping_sub(HEAP_OBJECT_TAG),
            elem_kind,
            is_signed,
            false,
            pinned,
        );
        self.asm.push_register(unpacked(elem_kind), value);
    }

    #[inline]
    pub unsafe fn array_atomic_get(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        array_obj: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<ArrayIndexImmediate>,
        index_val: Ptr<ValueBaseNoValidationTag>,
        is_signed: bool,
        memory_order: AtomicMemoryOrder,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let index = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned));
        let array = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        if matches!(self.null_check_strategy, NullCheckStrategy::Explicit) {
            self.maybe_emit_null_check(decoder, array.gp(), pinned, array_obj.type_);
        }
        let implicit_null_check =
            array_obj.type_.is_nullable() && matches!(self.null_check_strategy, NullCheckStrategy::TrapHandler);
        self.bounds_check_array(decoder, implicit_null_check, array, index, pinned);
        let elem_kind = imm.array_type.element_type().kind();
        if !self.check_supported_type(decoder, elem_kind, c"array load".p()) {
            return;
        }
        let elem_size_shift = value_kind_size_log2(elem_kind);
        if elem_size_shift != 0 {
            self.asm.emit_i32_shli(index.gp(), index.gp(), elem_size_shift);
        }
        let value = self.asm.get_unused_register_reg_class(reg_class_for(elem_kind), pinned);
        self.load_atomic_object_field(
            decoder,
            value,
            array.gp(),
            index.gp(),
            WasmArray::header_size_with_is_shared(imm.array_type.is_shared()).wrapping_sub(HEAP_OBJECT_TAG),
            elem_kind,
            is_signed,
            false,
            memory_order,
            pinned,
        );
        self.asm.push_register(unpacked(elem_kind), value);
    }

    #[inline]
    pub unsafe fn array_set(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        array_obj: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<ArrayIndexImmediate>,
        index_val: Ptr<ValueBaseNoValidationTag>,
        value_val: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        rt::dcheck!(reg_class_for(imm.array_type.element_type().base.kind()) == value.reg_class());
        let index = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned));
        let array = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        if matches!(self.null_check_strategy, NullCheckStrategy::Explicit) {
            self.maybe_emit_null_check(decoder, array.gp(), pinned, array_obj.type_);
        }
        let implicit_null_check =
            array_obj.type_.is_nullable() && matches!(self.null_check_strategy, NullCheckStrategy::TrapHandler);
        self.bounds_check_array(decoder, implicit_null_check, array, index, pinned);
        let elem_kind = imm.array_type.element_type().kind();
        let elem_size_shift = value_kind_size_log2(elem_kind);
        if elem_size_shift != 0 {
            self.asm.emit_i32_shli(index.gp(), index.gp(), elem_size_shift);
        }
        self.store_object_field(
            decoder,
            array.gp(),
            index.gp(),
            WasmArray::header_size_with_is_shared(imm.array_type.is_shared()).wrapping_sub(HEAP_OBJECT_TAG),
            value,
            false,
            pinned,
            elem_kind,
            WriteBarrierKind::FullWriteBarrier,
        );
    }

    #[inline]
    pub unsafe fn array_atomic_set(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        array_obj: Ptr<ValueBaseNoValidationTag>,
        imm: Ptr<ArrayIndexImmediate>,
        index_val: Ptr<ValueBaseNoValidationTag>,
        value_val: Ptr<ValueBaseNoValidationTag>,
        order: AtomicMemoryOrder,
    ) {
        // TODO(mliedtke): Share the implementation with array_set?
        let pinned = LiftoffRegList::new();
        let value = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        rt::dcheck!(reg_class_for(imm.array_type.element_type().base.kind()) == value.reg_class());
        let index = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned));
        let array = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        if matches!(self.null_check_strategy, NullCheckStrategy::Explicit) {
            self.maybe_emit_null_check(decoder, array.gp(), pinned, array_obj.type_);
        }
        let implicit_null_check =
            array_obj.type_.is_nullable() && matches!(self.null_check_strategy, NullCheckStrategy::TrapHandler);
        self.bounds_check_array(decoder, implicit_null_check, array, index, pinned);
        let elem_kind = imm.array_type.element_type().kind();
        let elem_size_shift = value_kind_size_log2(elem_kind);
        if elem_size_shift != 0 {
            self.asm.emit_i32_shli(index.gp(), index.gp(), elem_size_shift);
        }
        self.store_atomic_object_field(
            decoder,
            array.gp(),
            index.gp(),
            WasmArray::header_size_with_is_shared(imm.array_type.is_shared()).wrapping_sub(HEAP_OBJECT_TAG),
            value,
            false,
            pinned,
            elem_kind,
            order,
        );
    }

    #[inline]
    pub unsafe fn array_len(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        array_obj: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let obj = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        if matches!(self.null_check_strategy, NullCheckStrategy::Explicit) {
            self.maybe_emit_null_check(decoder, obj.gp(), pinned, array_obj.type_);
        }
        let len = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned);
        let length_offset = (offset_of!(WasmArray, length) as i32).wrapping_sub(HEAP_OBJECT_TAG);
        let implicit_null_check =
            array_obj.type_.is_nullable() && matches!(self.null_check_strategy, NullCheckStrategy::TrapHandler);
        // is_signed
        self.load_object_field(
            decoder,
            len,
            obj.gp(),
            NO_REG,
            length_offset,
            ValueKind::I32,
            false,
            implicit_null_check,
            pinned,
        );
        self.asm.push_register(ValueKind::I32, len);
    }

    #[inline]
    pub unsafe fn array_copy(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        dst: Ptr<ValueBaseNoValidationTag>,
        dst_index: Ptr<ValueBaseNoValidationTag>,
        src: Ptr<ValueBaseNoValidationTag>,
        src_index: Ptr<ValueBaseNoValidationTag>,
        src_imm: Ptr<ArrayIndexImmediate>,
        length: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        // TODO(14034): Unify implementation with TF: Implement this with
        // generate_c_call_with_stack_buffer. Remove runtime function and builtin in
        // wasm.tq.
        // Builtin parameter order:
        // [dst_index, src_index, length, dst, src].
        {
            rt::local!(t, FixedSizeSignature<ValueKind, 0, 5, 5>);
            self.call_builtin(
                builtin::WasmArrayCopy,
                ({
                    FixedSizeSignature0::<ValueKind>::params_with_5_param_types(
                        t,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::RefNull,
                        ValueKind::RefNull,
                    );
                    t
                })
                .cast(),
                initializer_list::of(&[
                    *self.asm.cache_state_mut().stack_state.end_mut().offset(-4),
                    *self.asm.cache_state_mut().stack_state.end_mut().offset(-2),
                    *self.asm.cache_state_mut().stack_state.end_mut().offset(-1),
                    *self.asm.cache_state_mut().stack_state.end_mut().offset(-5),
                    *self.asm.cache_state_mut().stack_state.end_mut().offset(-3),
                ]),
                decoder.position(),
            );
        }
        self.asm.drop_values(5);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
    }

    #[inline]
    pub unsafe fn array_new_fixed(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        array_imm: Ptr<ArrayIndexImmediate>,
        length_imm: Ptr<IndexImmediate>,
        p4: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
    ) {
        let rtt = self.rtt_canon(decoder, array_imm.index, LiftoffRegList::new());
        let elem_kind = array_imm.array_type.element_type().kind();
        let elem_count = length_imm.index as i32;
        // Allocate the array.
        let is_shared = array_imm.array_type.is_shared();
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 3, 4>);
            self.call_builtin(
                if *is_shared.to_ref() {
                    builtin::WasmAllocateSharedArray_Uninitialized
                } else {
                    builtin::WasmAllocateArray_Uninitialized
                },
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_3_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::I32, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[
                    LiftoffVarState::with_value(ValueKind::Ref, rtt, 0),
                    LiftoffVarState::with_offset(ValueKind::I32, elem_count, 0),
                    LiftoffVarState::with_offset(ValueKind::I32, value_kind_size(elem_kind), 0),
                ]),
                decoder.position(),
            );
        }
        self.maybe_osr();
        // Initialize the array with stack arguments.
        let array = LiftoffRegister::new(RETURN_REGISTER0);
        if !self.check_supported_type(decoder, elem_kind, c"array.new_fixed".p()) {
            return;
        }
        let write_barrier: WriteBarrierKind = if (*is_shared.to_ref() || FlagValues::SINGLE_GENERATION.to_value())
            && array_imm.array_type.element_type().is_ref()
        {
            WriteBarrierKind::FullWriteBarrier
        } else {
            WriteBarrierKind::NoWriteBarrier
        };
        let mut i = elem_count.wrapping_sub(1);
        while i >= 0 {
            let pinned = LiftoffRegList::with_regs(array);
            let element = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
            let offset = WasmArray::header_size_with_is_shared(is_shared)
                .wrapping_add(i.wrapping_shl(value_kind_size_log2(elem_kind) as u32));
            // Skipping the write barrier is safe as long as:
            // (1) {array} is freshly allocated, and
            // (2) {array} is in new-space.
            self.store_object_field(
                decoder,
                array.gp(),
                NO_REG,
                offset.wrapping_sub(HEAP_OBJECT_TAG),
                element,
                false,
                pinned,
                elem_kind,
                write_barrier,
            );
            i -= 1;
        }
        if *is_shared.to_ref() {
            self.asm.atomic_fence(atomic_memory_order::ACQ_REL);
        }
        // Push the array onto the stack.
        self.asm.push_register(ValueKind::Ref, array);
    }

    #[inline]
    pub unsafe fn array_new_segment(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        array_imm: Ptr<ArrayIndexImmediate>,
        segment_imm: Ptr<IndexImmediate>,
        p4: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
        p6: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        // We wouldn't need to disable this optimization in code for debugging, but
        // code for debugging (1) doesn't need optimizations, and (2) relies on
        // PC offsets not changing, so it's safer to skip all conditional
        // decision-making for it on general principle.
        if self.prototype_setup_end.is_null()
            && matches!(self.for_debugging, ForDebugging::NotForDebugging)
            && decoder.enabled.has_custom_descriptors()
            && V8_FLAGS.wasm_js_interop.to_value()
        {
            rt::object!(
                matcher = PrototypeSetupSequenceDetector::construct(
                    Decoder::pc(&*decoder),
                    Decoder::end(&*decoder),
                    Decoder::pc_offset(&*decoder),
                    decoder.module
                )
            );
            if matcher.detect_sequence(self.asm.cache_state_mut()) {
                // We will now materialize the following control-flow:
                //
                //   if (instance_data->well_known_imports()->get(call_target) ==
                //       WKI::ConfigureAllPrototypes) {
                //     /* fast-path sequence: call runtime with constant args */
                //   } else {  // [1]
                //     /* regular code we would normally generate */
                //   }         // [2]
                //
                // So right now we'll emit everything up to [1], then resume the
                // usual workflow, until the call instruction at
                // {prototype_setup_end->pc} emits the state merging required
                // for [2].
                let pinned = LiftoffRegList::new();
                let tmp1 = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
                let tmp2 = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
                rt::local!(else_state = ElseState::construct(self.zone));
                self.m().prototype_setup_end = self.zone.make_fast_path_end_state(self.zone);
                self.prototype_setup_end.m().pc = matcher.final_call_pc();
                let actual = tmp1.gp();
                let expected = tmp2;
                const {
                    assert!(
                        WasmTrustedInstanceData::WELL_KNOWN_IMPORTS_OFFSET_END as i32 + 1
                            - WasmTrustedInstanceData::WELL_KNOWN_IMPORTS_OFFSET as i32
                            == TAGGED_SIZE,
                        "field in WasmTrustedInstanceData does not have the expected size"
                    )
                };
                self.asm.load_tagged_pointer_from_instance(
                    actual,
                    self.load_instance_into_register(pinned, actual),
                    WasmTrustedInstanceData::WELL_KNOWN_IMPORTS_OFFSET as i32,
                );
                let field_offset =
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(matcher.function_index())
                        .wrapping_sub(HEAP_OBJECT_TAG);
                // TODO(clemensb): Introduce `LoadTaggedPointerWithoutDecompressing`
                // and use it here and elsewhere where we only compare the loaded
                // value against another reference or Smi.
                self.asm.load_tagged_pointer(actual, actual, NO_REG, field_offset, Ptr::null(), false);
                self.load_smi(expected, WellKnownImport::ConfigureAllPrototypes as i32);
                else_state.state.split(self.asm.cache_state_mut());
                let merges_managed_manually = FreezeCacheState::new(self.asm.p());
                self.asm.emit_cond_jump(
                    Condition::NOT_EQUAL,
                    else_state.label.get(),
                    ValueKind::Ref,
                    actual,
                    expected.gp(),
                    merges_managed_manually,
                );
                // Now we're in the "if"-block for the fast path.
                let buffer = tmp1;
                self.asm.allocate_stack_slot(buffer.gp(), BUFFER_SIZE as u32);
                for i in 0..NUM_INTS {
                    let temp = tmp2;
                    self.asm.load_constant(temp, {
                        rt::local!(v = WasmValue::construct_from_u32(matcher.recorded_constant(i)));
                        *v
                    });
                    self.asm.store(
                        buffer.gp(),
                        NO_REG,
                        (i * INT32_SIZE) as usize,
                        temp,
                        StoreType::new(StoreTypeValue::I32Store),
                        pinned,
                        Ptr::null(),
                        false,
                        false,
                    );
                }
                // Get the "constructors" global.
                let global = tmp2;
                const {
                    assert!(
                        WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET_END as i32 + 1
                            - WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET as i32
                            == TAGGED_SIZE,
                        "field in WasmTrustedInstanceData does not have the expected size"
                    )
                };
                self.asm.load_tagged_pointer_from_instance(
                    tmp2.gp(),
                    self.load_instance_into_register(pinned, tmp2.gp()),
                    WasmTrustedInstanceData::TAGGED_GLOBALS_BUFFER_OFFSET as i32,
                );
                self.asm.load_tagged_pointer(
                    tmp2.gp(),
                    global.gp(),
                    NO_REG,
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(matcher.global_offset())
                        .wrapping_sub(HEAP_OBJECT_TAG),
                    Ptr::null(),
                    false,
                );
                // The {matcher} started at the current position, so the positions
                // it reports are relative to that. Here we translate them to being
                // relative to the start of the function.
                let position = (decoder.position() as u32).wrapping_add(matcher.final_call_position());
                {
                    let mut t = rt::room!(FixedSizeSignature<ValueKind, 0, 2, 2>);
                    self.call_builtin(
                        builtin::WasmConfigureAllPrototypesOpt,
                        ({
                            FixedSizeSignature0::params_with_2_param_types(t.p(), INT_PTR_KIND, ValueKind::Ref);
                            t.p()
                        })
                        .cast(),
                        initializer_list::of(&[
                            LiftoffVarState::with_value(INT_PTR_KIND, buffer, 0),
                            LiftoffVarState::with_value(ValueKind::Ref, global, 0),
                        ]),
                        position as i32,
                    );
                }
                let pc_offset = self.asm.pc_offset_for_safepoint();
                self.asm.deallocate_stack_slot(BUFFER_SIZE as u32);
                self.asm.drop_values(NUM_DROPPED_CONSTANTS);
                self.emit_landing_pad(decoder, pc_offset);
                let num_locals = self.asm.num_locals();
                let stack_depth = self.asm.cache_state_mut().stack_height().wrapping_sub(num_locals);
                // The decoder has already dropped start/length and pushed the array.
                // DCHECK_EQ(decoder->stack_size(), stack_depth + 1 - num_exceptions);
                {
                    rt::local!(
                        CacheState,
                        t = self.asm.merge_into_new_state(num_locals, 0, stack_depth, IgnoreLocals::IncludeLocals)
                    );
                    self.prototype_setup_end.state.assign_move(t);
                }
                self.asm.emit_jump(self.prototype_setup_end.label.get());
                self.asm.bind(else_state.label.get());
                self.asm.cache_state_mut().steal(else_state.state.p());
                // Now we're in the "else"-block for the regular path. The {call}
                // instruction at the end of the sequence will emit the final merge.
            }
        }
        let pinned = LiftoffRegList::new();
        let rtt = pinned.set_liftoff_register(self.rtt_canon(decoder, array_imm.index, pinned));
        let is_element_reg =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.load_smi(is_element_reg, array_imm.array_type.element_type().is_ref() as i32);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            rt::local!(t_2, FixedSizeSignature<ValueKind, 1, 5, 6>);
            self.call_builtin(
                builtin::WasmArrayNewSegment,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_1(t_2, ValueKind::I32, ValueKind::I32, ValueKind::I32, SMI_KIND, ValueKind::Ref);
                    t_2
                })
                .cast(),
                initializer_list::of(&[
                    /* segment */ LiftoffVarState::with_offset(ValueKind::I32, segment_imm.index as i32, 0),
                    /* offset */ *self.asm.cache_state_mut().stack_state.end_mut().offset(-2),
                    /* length */ *self.asm.cache_state_mut().stack_state.end_mut().offset(-1),
                    /* is_element */ LiftoffVarState::with_value(SMI_KIND, is_element_reg, 0),
                    /* rtt */ LiftoffVarState::with_value(ValueKind::Ref, rtt, 0),
                ]),
                decoder.position(),
            );
        }
        // Pop parameters from the value stack.
        self.asm.drop_values(2);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.maybe_osr();
        let result = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::Ref, result);
    }
}

pub const NUM_INTS: i32 = 9;

pub const BUFFER_SIZE: i32 =
    (9 * INT32_SIZE).wrapping_add(SYSTEM_POINTER_SIZE.wrapping_sub(1)) & -(SYSTEM_POINTER_SIZE as isize) as i32;

pub const NUM_DROPPED_CONSTANTS: i32 = 2;

impl LiftoffCompiler {
    #[inline]
    pub unsafe fn array_init_segment(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        array_imm: Ptr<ArrayIndexImmediate>,
        segment_imm: Ptr<IndexImmediate>,
        p4: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
        p6: Ptr<ValueBaseNoValidationTag>,
        p7: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let pinned = LiftoffRegList::new();
        let segment_index_reg =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.load_smi(segment_index_reg, segment_imm.index as i32);
        let is_element_reg =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.load_smi(is_element_reg, array_imm.array_type.element_type().is_ref() as i32);
        // Builtin parameter order: array_index, segment_offset, length,
        //                          segment_index, array.
        {
            rt::local!(t, FixedSizeSignature<ValueKind, 0, 6, 6>);
            self.call_builtin(
                builtin::WasmArrayInitSegment,
                ({
                    FixedSizeSignature0::<ValueKind>::params_with_6_param_types(
                        t,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                        SMI_KIND,
                        SMI_KIND,
                        ValueKind::RefNull,
                    );
                    t
                })
                .cast(),
                initializer_list::of(&[
                    *self.asm.cache_state_mut().stack_state.end_mut().offset(-3),
                    *self.asm.cache_state_mut().stack_state.end_mut().offset(-2),
                    *self.asm.cache_state_mut().stack_state.end_mut().offset(-1),
                    LiftoffVarState::with_value(SMI_KIND, segment_index_reg, 0),
                    LiftoffVarState::with_value(SMI_KIND, is_element_reg, 0),
                    *self.asm.cache_state_mut().stack_state.end_mut().offset(-4),
                ]),
                decoder.position(),
            );
        }
        self.asm.drop_values(4);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.maybe_osr();
    }

    #[inline]
    pub unsafe fn ref_i31(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        input: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let src = self.asm.pop_to_register(LiftoffRegList::new());
        let dst = self.asm.get_unused_register_reg_class_liftoff_register(
            RegClass::GpReg,
            initializer_list::of(&[src]),
            LiftoffRegList::new(),
        );
        const { assert!(SMI_TAG == 0) };
        self.asm.emit_i32_shli(dst.gp(), src.gp(), SMI_TAG_SIZE);
        self.asm.push_register(ValueKind::Ref, dst);
    }

    #[inline]
    pub unsafe fn i31_get_s(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        input: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let src = pinned.set_liftoff_register(self.asm.pop_to_register(LiftoffRegList::new()));
        self.maybe_emit_null_check(decoder, src.gp(), pinned, input.type_);
        let dst = self.asm.get_unused_register_reg_class_liftoff_register(
            RegClass::GpReg,
            initializer_list::of(&[src]),
            LiftoffRegList::new(),
        );
        self.asm.emit_i32_sari(dst.gp(), src.gp(), SMI_TAG_SIZE);
        self.asm.push_register(ValueKind::I32, dst);
    }

    #[inline]
    pub unsafe fn i31_get_u(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        input: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let src = pinned.set_liftoff_register(self.asm.pop_to_register(LiftoffRegList::new()));
        self.maybe_emit_null_check(decoder, src.gp(), pinned, input.type_);
        let dst = self.asm.get_unused_register_reg_class_liftoff_register(
            RegClass::GpReg,
            initializer_list::of(&[src]),
            LiftoffRegList::new(),
        );
        self.asm.emit_i32_shri(dst.gp(), src.gp(), SMI_TAG_SIZE);
        self.asm.push_register(ValueKind::I32, dst);
    }

    #[inline]
    pub unsafe fn ref_get_desc(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        struct_index: ModuleTypeIndex,
        ref_val: Ptr<ValueBaseNoValidationTag>,
        desc_val: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let ref_ = pinned.set_liftoff_register(self.asm.pop_to_register(LiftoffRegList::new()));
        let pair { first: explicit_check, second: implicit_check } = self.null_checks_for_struct_op(ref_val.type_, 0);
        if explicit_check {
            self.maybe_emit_null_check(decoder, ref_.gp(), pinned, ref_val.type_);
        }
        let value = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned);
        // Can't use {load_object_field} because it's not designed for negative
        // offsets.
        let protected_load_pc = self.asm.pc_offset() as u32;
        self.asm.p().cast::<MacroAssembler>().load_map(value.gp(), ref_.gp());
        if implicit_check {
            self.register_trapping_instruction(decoder, protected_load_pc);
        }
        if !V8_FLAGS.wasm_merged_descriptors.to_value() {
            self.load_object_field(
                decoder,
                value,
                value.gp(),
                NO_REG,
                (offset_of!(Map, instance_descriptors) as i32).wrapping_sub(HEAP_OBJECT_TAG),
                ValueKind::Ref,
                false,
                false,
                pinned,
            );
        }
        self.asm.push_register(ValueKind::Ref, value);
    }

    #[inline]
    pub unsafe fn rtt_canon(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        type_index: ModuleTypeIndex,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        let rtt = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        const {
            assert!(
                WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET_END as i32 + 1
                    - WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as i32
                    == TAGGED_SIZE,
                "field in WasmTrustedInstanceData does not have the expected size"
            )
        };
        self.asm.load_tagged_pointer_from_instance(
            rtt.gp(),
            self.load_instance_into_register(pinned, rtt.gp()),
            WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as i32,
        );
        self.asm.load_tagged_pointer(
            rtt.gp(),
            rtt.gp(),
            NO_REG,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(type_index.index as i32)
                .wrapping_sub(HEAP_OBJECT_TAG),
            Ptr::null(),
            false,
        );
        rtt
    }

    /// Falls through on match (=successful type check).
    /// Returns the register containing the object.
    #[inline]
    pub unsafe fn subtype_check(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        obj_reg: Register,
        obj_type: ValueType,
        rtt_reg: Register,
        target_type: HeapType,
        scratch_null: Register,
        scratch2: Register,
        no_match: Ptr<Label>,
        null_succeeds: NullSucceeds,
        rtt_is_custom_descriptor: bool,
        frozen: Ptr<FreezeCacheState>,
    ) {
        let module = decoder.module;
        let mut match_ = Label::new();
        let is_cast_from_any = obj_type.is_reference_to(generic_kind::ANY);
        if obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                if !matches!(null_succeeds, NullSucceeds::NullFails) { match_.p() } else { no_match },
                obj_type.kind(),
                obj_reg,
                scratch_null,
                *frozen,
            );
        }
        let tmp1 = scratch_null; // Done with null checks.
        // Add Smi check if the source type may store a Smi (i31ref or JS Smi).
        if obj_type.can_be_i31() {
            self.asm.emit_smi_check(obj_reg, no_match, SmiCheckMode::JumpOnSmi, *frozen);
        }
        self.asm.p().cast::<MacroAssembler>().load_map(tmp1, obj_reg);
        // {tmp1} now holds the object's map.

        // We need to do one of three things:
        // (1) Compare only the object's map against the target RTT. That's
        //     appropriate for any of these cases:
        //     - target RTT is a canonical RTT for a final or exact target type
        //       that doesn't have a custom descriptor
        //     - target RTT is a custom descriptor
        // (2) Compare only the last (most specific) type in the object's map's
        //     supertypes list against the target RTT. That's appropriate for:
        //     - target RTT is a canonical RTT for a final or exact target type
        //       that does have a custom descriptor.
        //       The object's map will be that custom descriptor, its immediate
        //       super-RTT will be the same type's canonical RTT.
        // (3) Perform the full flexible subtype check: compare the object's map
        //     against the target RTT, and if they're not equal, load the right
        //     entry from the supertypes list and compare with that. This is for:
        //     - any case not listed above.
        // Cases (2) and (3) can share most of their implementation.
        let type_ = module.type_(target_type.ref_index());
        let compare_map =
            (!type_.has_descriptor() && (type_.is_final || target_type.is_exact())) || rtt_is_custom_descriptor;
        let compare_last_super = type_.has_descriptor() && (type_.is_final || target_type.is_exact());
        if compare_map {
            self.asm.emit_cond_jump(Condition::NOT_EQUAL, no_match, ValueKind::Ref, tmp1, rtt_reg, *frozen);
        } else {
            if !compare_last_super {
                // Check for rtt equality.
                self.asm.emit_cond_jump(Condition::EQUAL, match_.p(), ValueKind::Ref, tmp1, rtt_reg, *frozen);
            }
            if is_cast_from_any {
                // Check for map being a map for a wasm object (struct or array).
                self.asm.load(
                    LiftoffRegister::new(scratch2),
                    tmp1,
                    NO_REG,
                    offset_of!(Map, instance_type) - HEAP_OBJECT_TAG as usize,
                    LoadType::new(LoadTypeValue::I32Load16U),
                    Ptr::null(),
                    false,
                    false,
                    false,
                );
                let mut is_wasm_obj = Label::new();
                self.asm.emit_i32_subi(scratch2, scratch2, instance_types::FIRST_WASM_OBJECT_TYPE as i32);
                self.asm.emit_i32_cond_jumpi(
                    Condition::UNSIGNED_LESS_THAN_EQUAL,
                    is_wasm_obj.p(),
                    scratch2,
                    instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32,
                    *frozen,
                );
                self.asm.emit_i32_cond_jumpi(
                    Condition::NOT_EQUAL,
                    no_match,
                    scratch2,
                    instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32,
                    *frozen,
                );
                self.asm.bind(is_wasm_obj.p());
            }
            // Constant-time subtyping check: load exactly one candidate RTT from the
            // supertypes list.
            if compare_last_super {
                rt::dcheck!(type_.has_descriptor());
                self.asm.load_tagged_pointer(
                    tmp1,
                    tmp1,
                    NO_REG,
                    (offset_of!(Map, dependent_code) as i32).wrapping_sub(HEAP_OBJECT_TAG),
                    Ptr::null(),
                    false,
                );
            } else {
                // Load the WasmTypeInfo into {tmp1}.
                let type_info_offset = (offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32)
                    .wrapping_sub(HEAP_OBJECT_TAG);
                self.asm.load_tagged_pointer(tmp1, tmp1, NO_REG, type_info_offset, Ptr::null(), false);
                let length_offset = (offset_of!(WasmTypeInfo, supertypes_length) as i32).wrapping_sub(HEAP_OBJECT_TAG);
                // Check the list's length if needed.
                let rtt_depth = get_subtyping_depth(module, target_type.ref_index()) as u32;
                if rtt_depth >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                    let list_length = LiftoffRegister::new(scratch2);
                    self.asm.load_smi_as_int32(list_length, tmp1, length_offset);
                    self.asm.emit_i32_cond_jumpi(
                        Condition::UNSIGNED_LESS_THAN_EQUAL,
                        no_match,
                        list_length.gp(),
                        rtt_depth as i32,
                        *frozen,
                    );
                }
                // Load the candidate list slot into {tmp1}.
                self.asm.load_tagged_pointer(
                    tmp1,
                    tmp1,
                    NO_REG,
                    WasmTypeInfo::SUPERTYPES_OFFSET
                        .wrapping_add((rtt_depth as i32).wrapping_mul(TAGGED_SIZE))
                        .wrapping_sub(HEAP_OBJECT_TAG),
                    Ptr::null(),
                    false,
                );
            }
            self.asm.emit_cond_jump(Condition::NOT_EQUAL, no_match, ValueKind::Ref, tmp1, rtt_reg, *frozen);
        }
        // Fall through to {match}.
        self.asm.bind(match_.p());
    }

    #[inline]
    pub unsafe fn ref_test(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        target_type: HeapType,
        obj: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
        null_succeeds: bool,
    ) {
        let mut return_false = Label::new();
        let mut done = Label::new();
        let pinned = LiftoffRegList::new();
        let rtt_reg = pinned.set_liftoff_register(self.rtt_canon(decoder, target_type.ref_index(), pinned));
        let obj_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let scratch_null =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        let result = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        if obj.type_.is_nullable() {
            self.load_null_value_for_compare(scratch_null, pinned, obj.type_);
        }
        let frozen = FreezeCacheState::new(self.asm.p());
        let no_custom_descriptor = false;
        self.subtype_check(
            decoder,
            obj_reg.gp(),
            obj.type_,
            rtt_reg.gp(),
            target_type,
            scratch_null,
            result.gp(),
            return_false.p(),
            if null_succeeds { NullSucceeds::NullSucceeds } else { NullSucceeds::NullFails },
            no_custom_descriptor,
            frozen.p(),
        );
        self.asm.load_constant(result, {
            rt::local!(v = WasmValue::construct_from_i32(1));
            *v
        });
        // TODO(jkummerow): Emit near jumps on platforms that have them.
        self.asm.emit_jump(done.p());
        self.asm.bind(return_false.p());
        self.asm.load_constant(result, {
            rt::local!(v = WasmValue::construct_from_i32(0));
            *v
        });
        self.asm.bind(done.p());
        self.asm.push_register(ValueKind::I32, result);
    }

    #[inline]
    pub unsafe fn call_builtin_unshared_test_from_any(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        builtin: Builtin,
        null_succeeds: bool,
    ) {
        let null_succeeds_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::new());
        self.asm.load_constant(null_succeeds_reg, {
            rt::local!(v = WasmValue::construct_from_i32(null_succeeds as i32));
            *v
        });
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::RefNull, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[
                    *self.asm.cache_state_mut().stack_state.end_mut().offset(-1),
                    LiftoffVarState::with_value(ValueKind::I32, null_succeeds_reg, 0),
                ]),
                decoder.position(),
            );
        }
        self.asm.drop_values(1);
        self.asm.push_register(ValueKind::I32, LiftoffRegister::new(RETURN_REGISTER0));
        self.maybe_osr();
    }

    #[inline]
    pub unsafe fn ref_test_abstract(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        obj: Ptr<ValueBaseNoValidationTag>,
        type_: HeapType,
        result_val: Ptr<ValueBaseNoValidationTag>,
        null_succeeds: bool,
    ) {
        match type_.generic_kind() {
            generic_kind::EQ => {
                if V8_FLAGS.wasm_shared.to_value()
                    && !*type_.is_shared().to_ref()
                    && WASM_ANY_REF.eq(obj.type_.as_nullable(Nullability::Nullable))
                {
                    self.call_builtin_unshared_test_from_any(
                        decoder,
                        builtin::WasmLiftoffIsEqRefUnshared,
                        null_succeeds,
                    );
                    return;
                }
                self.abstract_type_check_eq_check(decoder, *obj, null_succeeds);
            }
            generic_kind::I31 => {
                self.abstract_type_check_i31_check(decoder, *obj, null_succeeds);
            }
            generic_kind::STRUCT => {
                if V8_FLAGS.wasm_shared.to_value()
                    && !*type_.is_shared().to_ref()
                    && WASM_ANY_REF.eq(obj.type_.as_nullable(Nullability::Nullable))
                {
                    self.call_builtin_unshared_test_from_any(
                        decoder,
                        builtin::WasmLiftoffIsStructRefUnshared,
                        null_succeeds,
                    );
                    return;
                }
                self.abstract_type_check_struct_check(decoder, *obj, null_succeeds);
            }
            generic_kind::ARRAY => {
                if V8_FLAGS.wasm_shared.to_value()
                    && !*type_.is_shared().to_ref()
                    && WASM_ANY_REF.eq(obj.type_.as_nullable(Nullability::Nullable))
                {
                    self.call_builtin_unshared_test_from_any(
                        decoder,
                        builtin::WasmLiftoffIsArrayRefUnshared,
                        null_succeeds,
                    );
                    return;
                }
                self.abstract_type_check_array_check(decoder, *obj, null_succeeds);
            }
            generic_kind::STRING => {
                self.abstract_type_check_string_check(decoder, *obj, null_succeeds);
            }
            generic_kind::NONE
            | generic_kind::NO_EXTERN
            | generic_kind::NO_FUNC
            | generic_kind::NO_EXN
            | generic_kind::NO_CONT
            | generic_kind::NO_WAITQUEUE => {
                rt::dcheck!(null_succeeds);
                self.emit_is_null(EXPR_REF_IS_NULL, obj.type_);
            }
            // These may never need a cast as they are either implicitly convertible
            // or never convertible for any given type.
            // Internal-only sentinels.
            generic_kind::ANY
            | generic_kind::FUNC
            | generic_kind::EXTERN
            | generic_kind::EXN
            | generic_kind::WAITQUEUE
            | generic_kind::VOID
            | generic_kind::TOP
            | generic_kind::BOTTOM
            | generic_kind::EXTERN_STRING
            | generic_kind::CONT
            | generic_kind::STRING_VIEW_WTF8
            | generic_kind::STRING_VIEW_WTF16
            | generic_kind::STRING_VIEW_ITER => {
                // Not type testable.
                unreachable!();
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn ref_cast(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        obj: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        if V8_FLAGS.wasm_assume_ref_cast_succeeds.to_value() {
            return;
        }
        let rtt = self.rtt_canon(decoder, result.type_.ref_index(), LiftoffRegList::new());
        self.ref_cast_impl(decoder, result.type_, obj, rtt, false);
    }

    #[inline]
    pub unsafe fn ref_cast_desc_eq(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        obj: Ptr<ValueBaseNoValidationTag>,
        desc: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        if V8_FLAGS.wasm_assume_ref_cast_succeeds.to_value() {
            self.asm.drop_values(1); // Drop the descriptor, pretend it was consumed.
            return;
        }
        let rtt = self.get_rtt_from_descriptor_on_stack(decoder, desc);
        self.ref_cast_impl(decoder, result.type_, obj, rtt, true);
    }

    #[inline]
    pub unsafe fn ref_cast_impl(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        target_type: ValueType,
        obj: Ptr<ValueBaseNoValidationTag>,
        rtt: LiftoffRegister,
        rtt_is_custom_descriptor: bool,
    ) {
        let pinned = LiftoffRegList::with_regs(rtt);
        let obj_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let scratch_null =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        let scratch2 =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        if obj.type_.is_nullable() {
            self.load_null_value_for_compare(scratch_null, pinned, obj.type_);
        }
        let on_null: NullSucceeds =
            if target_type.is_nullable() { NullSucceeds::NullSucceeds } else { NullSucceeds::NullFails };
        let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapIllegalCast);
        self.subtype_check(
            decoder,
            obj_reg.gp(),
            obj.type_,
            rtt.gp(),
            target_type.heap_type(),
            scratch_null,
            scratch2,
            trap.label(),
            on_null,
            rtt_is_custom_descriptor,
            trap.frozen(),
        );
        self.asm.push_register(obj.type_.kind(), obj_reg);
    }

    #[inline]
    pub unsafe fn call_builtin_unshared_cast_from_any(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        builtin: Builtin,
        null_succeeds: bool,
    ) {
        let null_succeeds_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::new());
        self.asm.load_constant(null_succeeds_reg, {
            rt::local!(v = WasmValue::construct_from_i32(null_succeeds as i32));
            *v
        });
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::RefNull, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[
                    *self.asm.cache_state_mut().stack_state.end_mut().offset(-1),
                    LiftoffVarState::with_value(ValueKind::I32, null_succeeds_reg, 0),
                ]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.maybe_osr();
    }

    #[inline]
    pub unsafe fn ref_cast_abstract(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        obj: Ptr<ValueBaseNoValidationTag>,
        type_: HeapType,
        result_val: Ptr<ValueBaseNoValidationTag>,
        null_succeeds: bool,
    ) {
        if V8_FLAGS.wasm_assume_ref_cast_succeeds.to_value() {
            return;
        }
        match type_.generic_kind() {
            generic_kind::EQ => {
                if V8_FLAGS.wasm_shared.to_value()
                    && !*type_.is_shared().to_ref()
                    && WASM_ANY_REF.eq(obj.type_.as_nullable(Nullability::Nullable))
                {
                    self.call_builtin_unshared_cast_from_any(
                        decoder,
                        builtin::WasmLiftoffCastEqRefUnshared,
                        null_succeeds,
                    );
                    return;
                }
                self.abstract_type_cast_eq_check(*obj, decoder, null_succeeds);
            }
            generic_kind::I31 => {
                self.abstract_type_cast_i31_check(*obj, decoder, null_succeeds);
            }
            generic_kind::STRUCT => {
                if V8_FLAGS.wasm_shared.to_value()
                    && !*type_.is_shared().to_ref()
                    && WASM_ANY_REF.eq(obj.type_.as_nullable(Nullability::Nullable))
                {
                    self.call_builtin_unshared_cast_from_any(
                        decoder,
                        builtin::WasmLiftoffCastStructRefUnshared,
                        null_succeeds,
                    );
                    return;
                }
                self.abstract_type_cast_struct_check(*obj, decoder, null_succeeds);
            }
            generic_kind::ARRAY => {
                if V8_FLAGS.wasm_shared.to_value()
                    && !*type_.is_shared().to_ref()
                    && WASM_ANY_REF.eq(obj.type_.as_nullable(Nullability::Nullable))
                {
                    self.call_builtin_unshared_cast_from_any(
                        decoder,
                        builtin::WasmLiftoffCastArrayRefUnshared,
                        null_succeeds,
                    );
                    return;
                }
                self.abstract_type_cast_array_check(*obj, decoder, null_succeeds);
            }
            generic_kind::STRING => {
                self.abstract_type_cast_string_check(*obj, decoder, null_succeeds);
            }
            generic_kind::NONE
            | generic_kind::NO_EXTERN
            | generic_kind::NO_FUNC
            | generic_kind::NO_EXN
            | generic_kind::NO_CONT
            | generic_kind::NO_WAITQUEUE => {
                rt::dcheck!(null_succeeds);
                self.assert_null_typecheck(decoder, obj, result_val);
            }
            // These may never need a cast as they are either implicitly convertible
            // or never convertible for any given type.
            // Internal-only sentinels.
            generic_kind::ANY
            | generic_kind::FUNC
            | generic_kind::EXTERN
            | generic_kind::EXN
            | generic_kind::WAITQUEUE
            | generic_kind::VOID
            | generic_kind::TOP
            | generic_kind::BOTTOM
            | generic_kind::EXTERN_STRING
            | generic_kind::CONT
            | generic_kind::STRING_VIEW_WTF8
            | generic_kind::STRING_VIEW_WTF16
            | generic_kind::STRING_VIEW_ITER => {
                // Not castable.
                unreachable!();
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn br_on_cast(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        target_type: HeapType,
        obj: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
        depth: u32,
        null_succeeds: bool,
    ) {
        let rtt = self.rtt_canon(decoder, target_type.ref_index(), LiftoffRegList::new());
        self.br_on_cast_impl(decoder, target_type, obj, rtt, depth, null_succeeds, false);
    }

    #[inline]
    pub unsafe fn br_on_cast_desc_eq(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        target_type: HeapType,
        obj: Ptr<ValueBaseNoValidationTag>,
        descriptor: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
        depth: u32,
        null_succeeds: bool,
    ) {
        let rtt = self.get_rtt_from_descriptor_on_stack(decoder, descriptor);
        // Pretending that the target type is exact skips the supertype check.
        self.br_on_cast_impl(decoder, target_type.as_exact(Exactness::Exact), obj, rtt, depth, null_succeeds, true);
    }

    #[inline]
    pub unsafe fn br_on_cast_impl(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        target_type: HeapType,
        obj: Ptr<ValueBaseNoValidationTag>,
        rtt: LiftoffRegister,
        depth: u32,
        null_succeeds: bool,
        rtt_is_custom_descriptor: bool,
    ) {
        let pinned = LiftoffRegList::with_regs(rtt);
        // Avoid having sequences of branches do duplicate work.
        if depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(depth).br_merge().arity,
                pinned,
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut cont_false = Label::new();
        let obj_reg = pinned.set_liftoff_register(self.asm.peek_to_register(0, pinned));
        let scratch_null =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        let scratch2 =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        if obj.type_.is_nullable() {
            self.load_null_value(scratch_null, WASM_ANY_REF.to_value_type());
        }
        let frozen = FreezeCacheState::new(self.asm.p());
        let null_handling: NullSucceeds =
            if null_succeeds { NullSucceeds::NullSucceeds } else { NullSucceeds::NullFails };
        self.subtype_check(
            decoder,
            obj_reg.gp(),
            obj.type_,
            rtt.gp(),
            target_type,
            scratch_null,
            scratch2,
            cont_false.p(),
            null_handling,
            rtt_is_custom_descriptor,
            frozen.p(),
        );
        self.br_or_ret(decoder, depth);
        self.asm.bind(cont_false.p());
    }

    #[inline]
    pub unsafe fn br_on_cast_fail(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        target_type: HeapType,
        obj: Ptr<ValueBaseNoValidationTag>,
        p4: Ptr<ValueBaseNoValidationTag>,
        depth: u32,
        null_succeeds: bool,
    ) {
        let rtt = self.rtt_canon(decoder, target_type.ref_index(), LiftoffRegList::new());
        self.br_on_cast_fail_impl(decoder, target_type, obj, rtt, depth, null_succeeds, false);
    }

    #[inline]
    pub unsafe fn br_on_cast_desc_eq_fail(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        target_type: HeapType,
        obj: Ptr<ValueBaseNoValidationTag>,
        descriptor: Ptr<ValueBaseNoValidationTag>,
        p5: Ptr<ValueBaseNoValidationTag>,
        depth: u32,
        null_succeeds: bool,
    ) {
        let rtt = self.get_rtt_from_descriptor_on_stack(decoder, descriptor);
        // Pretending that the target type is exact skips the supertype check.
        self.br_on_cast_fail_impl(
            decoder,
            target_type.as_exact(Exactness::Exact),
            obj,
            rtt,
            depth,
            null_succeeds,
            true,
        );
    }

    #[inline]
    pub unsafe fn br_on_cast_fail_impl(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        target_type: HeapType,
        obj: Ptr<ValueBaseNoValidationTag>,
        rtt: LiftoffRegister,
        depth: u32,
        null_succeeds: bool,
        rtt_is_custom_descriptor: bool,
    ) {
        let pinned = LiftoffRegList::with_regs(rtt);
        // Avoid having sequences of branches do duplicate work.
        if depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(depth).br_merge().arity,
                pinned,
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut cont_branch = Label::new();
        let mut fallthrough = Label::new();
        let obj_reg = pinned.set_liftoff_register(self.asm.peek_to_register(0, pinned));
        let scratch_null =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        let scratch2 =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        if obj.type_.is_nullable() {
            self.load_null_value(scratch_null, WASM_ANY_REF.to_value_type());
        }
        let frozen = FreezeCacheState::new(self.asm.p());
        let null_handling: NullSucceeds =
            if null_succeeds { NullSucceeds::NullSucceeds } else { NullSucceeds::NullFails };
        self.subtype_check(
            decoder,
            obj_reg.gp(),
            obj.type_,
            rtt.gp(),
            target_type,
            scratch_null,
            scratch2,
            cont_branch.p(),
            null_handling,
            rtt_is_custom_descriptor,
            frozen.p(),
        );
        self.asm.emit_jump(fallthrough.p());
        self.asm.bind(cont_branch.p());
        self.br_or_ret(decoder, depth);
        self.asm.bind(fallthrough.p());
    }

    #[inline]
    pub unsafe fn br_on_cast_abstract_from_any_reject_shared(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        depth: u32,
        null_succeeds: bool,
        builtin: Builtin,
        inverted: bool,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let null_succeeds_reg = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::new());
        self.asm.load_constant(null_succeeds_reg, {
            rt::local!(v = WasmValue::construct_from_i32(null_succeeds as i32));
            *v
        });
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::RefNull, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[
                    *self.asm.cache_state_mut().stack_state.end_mut().offset(-1),
                    LiftoffVarState::with_value(ValueKind::I32, null_succeeds_reg, 0),
                ]),
                decoder.position(),
            );
        }
        let frozen = FreezeCacheState::new(self.asm.p());
        let mut no_match = Label::new();
        self.asm.emit_cond_jump(
            if inverted { Condition::NOT_ZERO_ } else { Condition::ZERO_ },
            no_match.p(),
            ValueKind::I32,
            RETURN_REGISTER0,
            NO_REG,
            frozen,
        );
        self.br_or_ret(decoder, depth);
        self.asm.bind(no_match.p());
    }

    #[inline]
    pub unsafe fn br_on_cast_abstract(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        obj: Ptr<ValueBaseNoValidationTag>,
        type_: HeapType,
        result_on_branch: Ptr<ValueBaseNoValidationTag>,
        depth: u32,
        null_succeeds: bool,
    ) {
        match type_.generic_kind() {
            generic_kind::EQ => {
                if V8_FLAGS.wasm_shared.to_value()
                    && !*type_.is_shared().to_ref()
                    && WASM_ANY_REF.eq(obj.type_.as_nullable(Nullability::Nullable))
                {
                    self.br_on_cast_abstract_from_any_reject_shared(
                        decoder,
                        depth,
                        null_succeeds,
                        builtin::WasmLiftoffIsEqRefUnshared,
                        false,
                    );
                    return;
                }
                self.br_on_abstract_type_eq_check(obj, decoder, depth, null_succeeds);
            }
            generic_kind::I31 => {
                self.br_on_abstract_type_i31_check(obj, decoder, depth, null_succeeds);
            }
            generic_kind::STRUCT => {
                if V8_FLAGS.wasm_shared.to_value()
                    && !*type_.is_shared().to_ref()
                    && WASM_ANY_REF.eq(obj.type_.as_nullable(Nullability::Nullable))
                {
                    self.br_on_cast_abstract_from_any_reject_shared(
                        decoder,
                        depth,
                        null_succeeds,
                        builtin::WasmLiftoffIsStructRefUnshared,
                        false,
                    );
                    return;
                }
                self.br_on_abstract_type_struct_check(obj, decoder, depth, null_succeeds);
            }
            generic_kind::ARRAY => {
                if V8_FLAGS.wasm_shared.to_value()
                    && !*type_.is_shared().to_ref()
                    && WASM_ANY_REF.eq(obj.type_.as_nullable(Nullability::Nullable))
                {
                    self.br_on_cast_abstract_from_any_reject_shared(
                        decoder,
                        depth,
                        null_succeeds,
                        builtin::WasmLiftoffIsArrayRefUnshared,
                        false,
                    );
                    return;
                }
                self.br_on_abstract_type_array_check(obj, decoder, depth, null_succeeds);
            }
            generic_kind::STRING => {
                self.br_on_abstract_type_string_check(obj, decoder, depth, null_succeeds);
            }
            generic_kind::NONE
            | generic_kind::NO_EXTERN
            | generic_kind::NO_FUNC
            | generic_kind::NO_EXN
            | generic_kind::NO_CONT
            | generic_kind::NO_WAITQUEUE => {
                rt::dcheck!(null_succeeds);
                self.br_on_null(decoder, obj, depth, /* pass_null_along_branch */ true, Ptr::null());
            }
            // These may never need a cast as they are either implicitly convertible
            // or never convertible for any given type.
            // Internal sentinels.
            generic_kind::ANY
            | generic_kind::FUNC
            | generic_kind::EXTERN
            | generic_kind::EXN
            | generic_kind::WAITQUEUE
            | generic_kind::VOID
            | generic_kind::TOP
            | generic_kind::BOTTOM
            | generic_kind::EXTERN_STRING
            | generic_kind::CONT
            | generic_kind::STRING_VIEW_WTF8
            | generic_kind::STRING_VIEW_WTF16
            | generic_kind::STRING_VIEW_ITER => {
                // Not castable.
                unreachable!();
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn br_on_cast_fail_abstract(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        obj: Ptr<ValueBaseNoValidationTag>,
        type_: HeapType,
        result_on_fallthrough: Ptr<ValueBaseNoValidationTag>,
        depth: u32,
        null_succeeds: bool,
    ) {
        match type_.generic_kind() {
            generic_kind::EQ => {
                if V8_FLAGS.wasm_shared.to_value()
                    && !*type_.is_shared().to_ref()
                    && WASM_ANY_REF.eq(obj.type_.as_nullable(Nullability::Nullable))
                {
                    self.br_on_cast_abstract_from_any_reject_shared(
                        decoder,
                        depth,
                        null_succeeds,
                        builtin::WasmLiftoffIsEqRefUnshared,
                        true,
                    );
                    return;
                }
                self.br_on_non_abstract_type_eq_check(obj, decoder, depth, null_succeeds);
            }
            generic_kind::I31 => {
                self.br_on_non_abstract_type_i31_check(obj, decoder, depth, null_succeeds);
            }
            generic_kind::STRUCT => {
                if V8_FLAGS.wasm_shared.to_value()
                    && !*type_.is_shared().to_ref()
                    && WASM_ANY_REF.eq(obj.type_.as_nullable(Nullability::Nullable))
                {
                    self.br_on_cast_abstract_from_any_reject_shared(
                        decoder,
                        depth,
                        null_succeeds,
                        builtin::WasmLiftoffIsStructRefUnshared,
                        true,
                    );
                    return;
                }
                self.br_on_non_abstract_type_struct_check(obj, decoder, depth, null_succeeds);
            }
            generic_kind::ARRAY => {
                if V8_FLAGS.wasm_shared.to_value()
                    && !*type_.is_shared().to_ref()
                    && WASM_ANY_REF.eq(obj.type_.as_nullable(Nullability::Nullable))
                {
                    self.br_on_cast_abstract_from_any_reject_shared(
                        decoder,
                        depth,
                        null_succeeds,
                        builtin::WasmLiftoffIsArrayRefUnshared,
                        true,
                    );
                    return;
                }
                self.br_on_non_abstract_type_array_check(obj, decoder, depth, null_succeeds);
            }
            generic_kind::STRING => {
                self.br_on_non_abstract_type_string_check(obj, decoder, depth, null_succeeds);
            }
            generic_kind::NONE
            | generic_kind::NO_EXTERN
            | generic_kind::NO_FUNC
            | generic_kind::NO_EXN
            | generic_kind::NO_CONT
            | generic_kind::NO_WAITQUEUE => {
                rt::dcheck!(null_succeeds);
                self.br_on_non_null(decoder, obj, Ptr::null(), depth, /* drop_null_on_fallthrough */ false);
            }
            // These may never need a cast as they are either implicitly convertible
            // or never convertible for any given type.
            // Internal sentinels.
            generic_kind::ANY
            | generic_kind::FUNC
            | generic_kind::EXTERN
            | generic_kind::EXN
            | generic_kind::WAITQUEUE
            | generic_kind::VOID
            | generic_kind::TOP
            | generic_kind::BOTTOM
            | generic_kind::EXTERN_STRING
            | generic_kind::CONT
            | generic_kind::STRING_VIEW_WTF8
            | generic_kind::STRING_VIEW_WTF16
            | generic_kind::STRING_VIEW_ITER => {
                // Not castable.
                unreachable!();
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn initialize(
        &self,
        check: Ptr<TypeCheck>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        pop_or_peek: PopOrPeek,
        type_: ValueType,
    ) {
        let pinned = LiftoffRegList::new();
        if matches!(pop_or_peek, PopOrPeek::Pop) {
            check.m().obj_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned)).gp();
        } else {
            check.m().obj_reg = pinned.set_liftoff_register(self.asm.peek_to_register(0, pinned)).gp();
        }
        check.m().tmp =
            pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        if check.obj_type.is_nullable() {
            self.load_null_value(check.null_reg(), type_);
        }
        if check.no_match.is_null() {
            check
                .trap
                .emplace::<OolTrapLabel, _>(Ptr::to(&mut self.add_out_of_line_trap(decoder, check.no_match_trap)));
            check.m().no_match = check.trap.arrow_mut_2().label();
        }
    }

    #[inline]
    pub unsafe fn load_instance_type(&self, check: Ptr<TypeCheck>, frozen: Ptr<FreezeCacheState>, on_smi: Ptr<Label>) {
        // The check for null_succeeds == true has to be handled by the caller!
        // TODO(mliedtke): Reiterate the null_succeeds case once all generic cast
        // instructions are implemented.
        if !check.null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                check.no_match,
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                *frozen,
            );
        }
        self.asm.emit_smi_check(check.obj_reg, on_smi, SmiCheckMode::JumpOnSmi, *frozen);
        self.asm.p().cast::<MacroAssembler>().load_map(check.instance_type(), check.obj_reg);
        self.asm.load(
            LiftoffRegister::new(check.instance_type()),
            check.instance_type(),
            NO_REG,
            offset_of!(Map, instance_type) - HEAP_OBJECT_TAG as usize,
            LoadType::new(LoadTypeValue::I32Load16U),
            Ptr::null(),
            false,
            false,
            false,
        );
    }

    /// Abstract type checkers. They all fall through on match.
    #[inline]
    pub unsafe fn struct_check(&self, check: Ptr<TypeCheck>, frozen: Ptr<FreezeCacheState>) {
        let mut match_ = Label::new();
        self.load_instance_type(check, frozen, check.no_match);
        LiftoffRegister::new(check.instance_type());
        self.asm.emit_i32_cond_jumpi(
            Condition::EQUAL,
            match_.p(),
            check.instance_type(),
            instance_types::WASM_STRUCT_TYPE as i32,
            *frozen,
        );
        self.asm.emit_i32_cond_jumpi(
            Condition::NOT_EQUAL,
            check.no_match,
            check.instance_type(),
            instance_types::WASM_CUSTOM_MAP_TYPE as i32,
            *frozen,
        );
        self.asm.bind(match_.p());
    }

    #[inline]
    pub unsafe fn array_check(&self, check: Ptr<TypeCheck>, frozen: Ptr<FreezeCacheState>) {
        self.load_instance_type(check, frozen, check.no_match);
        LiftoffRegister::new(check.instance_type());
        self.asm.emit_i32_cond_jumpi(
            Condition::NOT_EQUAL,
            check.no_match,
            check.instance_type(),
            instance_types::WASM_ARRAY_TYPE as i32,
            *frozen,
        );
    }

    #[inline]
    pub unsafe fn i31_check(&self, check: Ptr<TypeCheck>, frozen: FreezeCacheState) {
        self.asm.emit_smi_check(check.obj_reg, check.no_match, SmiCheckMode::JumpOnNotSmi, frozen);
    }

    #[inline]
    pub unsafe fn eq_check(&self, check: Ptr<TypeCheck>, frozen: Ptr<FreezeCacheState>) {
        let mut match_ = Label::new();
        self.load_instance_type(check, frozen, match_.p());
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let tmp = check.instance_type();
        self.asm.emit_i32_subi(tmp, tmp, instance_types::FIRST_WASM_OBJECT_TYPE as i32);
        self.asm.emit_i32_cond_jumpi(
            Condition::UNSIGNED_LESS_THAN_EQUAL,
            match_.p(),
            tmp,
            instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32,
            *frozen,
        );
        // This will look weird in disassembly, but we want to prioritize the
        // fast path (non-descriptor object, successful cast).
        self.asm.emit_i32_cond_jumpi(
            Condition::NOT_EQUAL,
            check.no_match,
            tmp,
            instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32,
            *frozen,
        );
        self.asm.bind(match_.p());
    }

    #[inline]
    pub unsafe fn string_check(&self, check: Ptr<TypeCheck>, frozen: Ptr<FreezeCacheState>) {
        self.load_instance_type(check, frozen, check.no_match);
        LiftoffRegister::new(check.instance_type());
        self.asm.emit_i32_cond_jumpi(
            Condition::UNSIGNED_GREATER_THAN_EQUAL,
            check.no_match,
            check.instance_type(),
            instance_types::FIRST_NONSTRING_TYPE as i32,
            *frozen,
        );
    }

    #[inline]
    pub unsafe fn abstract_type_check_array_check(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        object: ValueBaseNoValidationTag,
        null_succeeds: bool,
    ) {
        let mut match_ = Label::new();
        let mut no_match = Label::new();
        let mut done = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Pop, object.type_);
        let result = LiftoffRegister::new(check.tmp);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.array_check(check, frozen.p());
        self.asm.bind(match_.p());
        self.asm.load_constant(result, {
            rt::local!(v = WasmValue::construct_from_i32(1));
            *v
        });
        // TODO(jkummerow): Emit near jumps on platforms that have them.
        self.asm.emit_jump(done.p());
        self.asm.bind(no_match.p());
        self.asm.load_constant(result, {
            rt::local!(v = WasmValue::construct_from_i32(0));
            *v
        });
        self.asm.bind(done.p());
        self.asm.push_register(ValueKind::I32, result);
    }

    #[inline]
    pub unsafe fn abstract_type_check_eq_check(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        object: ValueBaseNoValidationTag,
        null_succeeds: bool,
    ) {
        let mut match_ = Label::new();
        let mut no_match = Label::new();
        let mut done = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Pop, object.type_);
        let result = LiftoffRegister::new(check.tmp);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.eq_check(check, frozen.p());
        self.asm.bind(match_.p());
        self.asm.load_constant(result, {
            rt::local!(v = WasmValue::construct_from_i32(1));
            *v
        });
        // TODO(jkummerow): Emit near jumps on platforms that have them.
        self.asm.emit_jump(done.p());
        self.asm.bind(no_match.p());
        self.asm.load_constant(result, {
            rt::local!(v = WasmValue::construct_from_i32(0));
            *v
        });
        self.asm.bind(done.p());
        self.asm.push_register(ValueKind::I32, result);
    }

    #[inline]
    pub unsafe fn abstract_type_check_i31_check(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        object: ValueBaseNoValidationTag,
        null_succeeds: bool,
    ) {
        let mut match_ = Label::new();
        let mut no_match = Label::new();
        let mut done = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Pop, object.type_);
        let result = LiftoffRegister::new(check.tmp);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.i31_check(check, frozen);
        self.asm.bind(match_.p());
        self.asm.load_constant(result, {
            rt::local!(v = WasmValue::construct_from_i32(1));
            *v
        });
        // TODO(jkummerow): Emit near jumps on platforms that have them.
        self.asm.emit_jump(done.p());
        self.asm.bind(no_match.p());
        self.asm.load_constant(result, {
            rt::local!(v = WasmValue::construct_from_i32(0));
            *v
        });
        self.asm.bind(done.p());
        self.asm.push_register(ValueKind::I32, result);
    }

    #[inline]
    pub unsafe fn abstract_type_check_string_check(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        object: ValueBaseNoValidationTag,
        null_succeeds: bool,
    ) {
        let mut match_ = Label::new();
        let mut no_match = Label::new();
        let mut done = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Pop, object.type_);
        let result = LiftoffRegister::new(check.tmp);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.string_check(check, frozen.p());
        self.asm.bind(match_.p());
        self.asm.load_constant(result, {
            rt::local!(v = WasmValue::construct_from_i32(1));
            *v
        });
        // TODO(jkummerow): Emit near jumps on platforms that have them.
        self.asm.emit_jump(done.p());
        self.asm.bind(no_match.p());
        self.asm.load_constant(result, {
            rt::local!(v = WasmValue::construct_from_i32(0));
            *v
        });
        self.asm.bind(done.p());
        self.asm.push_register(ValueKind::I32, result);
    }

    #[inline]
    pub unsafe fn abstract_type_check_struct_check(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        object: ValueBaseNoValidationTag,
        null_succeeds: bool,
    ) {
        let mut match_ = Label::new();
        let mut no_match = Label::new();
        let mut done = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Pop, object.type_);
        let result = LiftoffRegister::new(check.tmp);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.struct_check(check, frozen.p());
        self.asm.bind(match_.p());
        self.asm.load_constant(result, {
            rt::local!(v = WasmValue::construct_from_i32(1));
            *v
        });
        // TODO(jkummerow): Emit near jumps on platforms that have them.
        self.asm.emit_jump(done.p());
        self.asm.bind(no_match.p());
        self.asm.load_constant(result, {
            rt::local!(v = WasmValue::construct_from_i32(0));
            *v
        });
        self.asm.bind(done.p());
        self.asm.push_register(ValueKind::I32, result);
    }

    #[inline]
    pub unsafe fn abstract_type_cast_array_check(
        &self,
        object: ValueBaseNoValidationTag,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        null_succeeds: bool,
    ) {
        let mut match_ = Label::new();
        rt::local!(
            check = TypeCheck::construct(object.type_, Ptr::null(), null_succeeds, builtin::ThrowWasmTrapIllegalCast)
        );
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.array_check(check, frozen.p());
        self.asm.bind(match_.p());
    }

    #[inline]
    pub unsafe fn abstract_type_cast_eq_check(
        &self,
        object: ValueBaseNoValidationTag,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        null_succeeds: bool,
    ) {
        let mut match_ = Label::new();
        rt::local!(
            check = TypeCheck::construct(object.type_, Ptr::null(), null_succeeds, builtin::ThrowWasmTrapIllegalCast)
        );
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.eq_check(check, frozen.p());
        self.asm.bind(match_.p());
    }

    #[inline]
    pub unsafe fn abstract_type_cast_i31_check(
        &self,
        object: ValueBaseNoValidationTag,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        null_succeeds: bool,
    ) {
        let mut match_ = Label::new();
        rt::local!(
            check = TypeCheck::construct(object.type_, Ptr::null(), null_succeeds, builtin::ThrowWasmTrapIllegalCast)
        );
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.i31_check(check, frozen);
        self.asm.bind(match_.p());
    }

    #[inline]
    pub unsafe fn abstract_type_cast_string_check(
        &self,
        object: ValueBaseNoValidationTag,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        null_succeeds: bool,
    ) {
        let mut match_ = Label::new();
        rt::local!(
            check = TypeCheck::construct(object.type_, Ptr::null(), null_succeeds, builtin::ThrowWasmTrapIllegalCast)
        );
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.string_check(check, frozen.p());
        self.asm.bind(match_.p());
    }

    #[inline]
    pub unsafe fn abstract_type_cast_struct_check(
        &self,
        object: ValueBaseNoValidationTag,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        null_succeeds: bool,
    ) {
        let mut match_ = Label::new();
        rt::local!(
            check = TypeCheck::construct(object.type_, Ptr::null(), null_succeeds, builtin::ThrowWasmTrapIllegalCast)
        );
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.struct_check(check, frozen.p());
        self.asm.bind(match_.p());
    }

    #[inline]
    pub unsafe fn br_on_abstract_type_array_check(
        &self,
        object: Ptr<ValueBaseNoValidationTag>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        br_depth: u32,
        null_succeeds: bool,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if br_depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(br_depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut no_match = Label::new();
        let mut match_ = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.array_check(check, frozen.p());
        self.asm.bind(match_.p());
        self.br_or_ret(decoder, br_depth);
        self.asm.bind(no_match.p());
    }

    #[inline]
    pub unsafe fn br_on_abstract_type_eq_check(
        &self,
        object: Ptr<ValueBaseNoValidationTag>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        br_depth: u32,
        null_succeeds: bool,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if br_depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(br_depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut no_match = Label::new();
        let mut match_ = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.eq_check(check, frozen.p());
        self.asm.bind(match_.p());
        self.br_or_ret(decoder, br_depth);
        self.asm.bind(no_match.p());
    }

    #[inline]
    pub unsafe fn br_on_abstract_type_i31_check(
        &self,
        object: Ptr<ValueBaseNoValidationTag>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        br_depth: u32,
        null_succeeds: bool,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if br_depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(br_depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut no_match = Label::new();
        let mut match_ = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.i31_check(check, frozen);
        self.asm.bind(match_.p());
        self.br_or_ret(decoder, br_depth);
        self.asm.bind(no_match.p());
    }

    #[inline]
    pub unsafe fn br_on_abstract_type_string_check(
        &self,
        object: Ptr<ValueBaseNoValidationTag>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        br_depth: u32,
        null_succeeds: bool,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if br_depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(br_depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut no_match = Label::new();
        let mut match_ = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.string_check(check, frozen.p());
        self.asm.bind(match_.p());
        self.br_or_ret(decoder, br_depth);
        self.asm.bind(no_match.p());
    }

    #[inline]
    pub unsafe fn br_on_abstract_type_struct_check(
        &self,
        object: Ptr<ValueBaseNoValidationTag>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        br_depth: u32,
        null_succeeds: bool,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if br_depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(br_depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut no_match = Label::new();
        let mut match_ = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                match_.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.struct_check(check, frozen.p());
        self.asm.bind(match_.p());
        self.br_or_ret(decoder, br_depth);
        self.asm.bind(no_match.p());
    }

    #[inline]
    pub unsafe fn br_on_non_abstract_type_array_check(
        &self,
        object: Ptr<ValueBaseNoValidationTag>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        br_depth: u32,
        null_succeeds: bool,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if br_depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(br_depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut no_match = Label::new();
        let mut end = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                end.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.array_check(check, frozen.p());
        self.asm.emit_jump(end.p());
        self.asm.bind(no_match.p());
        self.br_or_ret(decoder, br_depth);
        self.asm.bind(end.p());
    }

    #[inline]
    pub unsafe fn br_on_non_abstract_type_eq_check(
        &self,
        object: Ptr<ValueBaseNoValidationTag>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        br_depth: u32,
        null_succeeds: bool,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if br_depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(br_depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut no_match = Label::new();
        let mut end = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                end.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.eq_check(check, frozen.p());
        self.asm.emit_jump(end.p());
        self.asm.bind(no_match.p());
        self.br_or_ret(decoder, br_depth);
        self.asm.bind(end.p());
    }

    #[inline]
    pub unsafe fn br_on_non_abstract_type_i31_check(
        &self,
        object: Ptr<ValueBaseNoValidationTag>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        br_depth: u32,
        null_succeeds: bool,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if br_depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(br_depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut no_match = Label::new();
        let mut end = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                end.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.i31_check(check, frozen);
        self.asm.emit_jump(end.p());
        self.asm.bind(no_match.p());
        self.br_or_ret(decoder, br_depth);
        self.asm.bind(end.p());
    }

    #[inline]
    pub unsafe fn br_on_non_abstract_type_string_check(
        &self,
        object: Ptr<ValueBaseNoValidationTag>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        br_depth: u32,
        null_succeeds: bool,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if br_depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(br_depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut no_match = Label::new();
        let mut end = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                end.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.string_check(check, frozen.p());
        self.asm.emit_jump(end.p());
        self.asm.bind(no_match.p());
        self.br_or_ret(decoder, br_depth);
        self.asm.bind(end.p());
    }

    #[inline]
    pub unsafe fn br_on_non_abstract_type_struct_check(
        &self,
        object: Ptr<ValueBaseNoValidationTag>,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        br_depth: u32,
        null_succeeds: bool,
    ) {
        // Avoid having sequences of branches do duplicate work.
        if br_depth != decoder.control_depth().wrapping_sub(1) {
            self.asm.prepare_for_branch(
                decoder.control_at(br_depth).br_merge().arity,
                LiftoffRegList::new(),
                IgnoreLocals::IncludeLocals,
            );
        }
        let mut no_match = Label::new();
        let mut end = Label::new();
        rt::local!(check = TypeCheck::construct(object.type_, no_match.p(), null_succeeds, builtin::NoBuiltinId));
        self.initialize(check, decoder, PopOrPeek::Peek, object.type_);
        let frozen = FreezeCacheState::new(self.asm.p());
        if null_succeeds && check.obj_type.is_nullable() {
            self.asm.emit_cond_jump(
                Condition::EQUAL,
                end.p(),
                ValueKind::RefNull,
                check.obj_reg,
                check.null_reg(),
                frozen,
            );
        }
        self.struct_check(check, frozen.p());
        self.asm.emit_jump(end.p());
        self.asm.bind(no_match.p());
        self.br_or_ret(decoder, br_depth);
        self.asm.bind(end.p());
    }

    #[inline]
    pub unsafe fn string_new_wtf8(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<MemoryIndexImmediate>,
        variant: Utf8Variant,
        offset: Ptr<ValueBaseNoValidationTag>,
        size: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let mut pinned = LiftoffRegList::new();
        let memory_var = LiftoffVarState::with_offset(ValueKind::I32, imm.index as i32, 0);
        let config_reg = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        let config =
            UnicodeConfig::with_source_shared_and_variant(variant, imm.memory.is_shared, result.type_.is_shared());
        self.load_smi(config_reg, config.raw_as_int());
        let config_var = LiftoffVarState::with_value(SMI_KIND, config_reg, 0);
        let size_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        // DCHECK(MatchingMemType(imm.memory, 1));
        let address = self.index_to_var_state_saturating(1, pinned.p());
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            rt::local!(t_2, FixedSizeSignature<ValueKind, 1, 4, 5>);
            self.call_builtin(
                builtin::WasmStringNewWtf8,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::RefNull);
                    t.params(t_2, INT_PTR_KIND, ValueKind::I32, ValueKind::I32, SMI_KIND);
                    t_2
                })
                .cast(),
                initializer_list::of(&[address, *size_var, memory_var, config_var]),
                decoder.position(),
            );
        }
        self.asm.drop_values(2);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_new_wtf8_array(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        variant: Utf8Variant,
        array: Ptr<ValueBaseNoValidationTag>,
        start: Ptr<ValueBaseNoValidationTag>,
        end: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let pinned = LiftoffRegList::new();
        let array_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-3), pinned),
        );
        self.maybe_emit_null_check(decoder, array_reg.gp(), pinned, array.type_);
        let array_var = LiftoffVarState::with_value(ValueKind::Ref, array_reg, 0);
        let config_reg = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        let config =
            UnicodeConfig::with_source_shared_and_variant(variant, array.type_.is_shared(), result.type_.is_shared());
        self.load_smi(config_reg, config.raw_as_int());
        let config_var = LiftoffVarState::with_value(SMI_KIND, config_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            rt::local!(t_2, FixedSizeSignature<ValueKind, 1, 4, 5>);
            self.call_builtin(
                builtin::WasmStringNewWtf8Array,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::RefNull);
                    t.params(t_2, ValueKind::I32, ValueKind::I32, ValueKind::Ref, SMI_KIND);
                    t_2
                })
                .cast(),
                initializer_list::of(&[
                    /* start */ *self.asm.cache_state_mut().stack_state.end_mut().offset(-2),
                    /* end */ *self.asm.cache_state_mut().stack_state.end_mut().offset(-1),
                    array_var,
                    config_var,
                ]),
                decoder.position(),
            );
        }
        self.asm.cache_state_mut().stack_state.pop_back(3);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_new_wtf16(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<MemoryIndexImmediate>,
        offset: Ptr<ValueBaseNoValidationTag>,
        size: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let mut pinned = LiftoffRegList::new();
        let memory_var = LiftoffVarState::with_offset(ValueKind::I32, imm.index as i32, 0);
        let config_reg = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        let config = UnicodeConfig::with_source_shared(imm.memory.is_shared, result.type_.is_shared());
        self.load_smi(config_reg, config.raw_as_int());
        let config_var = LiftoffVarState::with_value(SMI_KIND, config_reg, 0);
        let size_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        // DCHECK(MatchingMemType(imm.memory, 1));
        let address = self.index_to_var_state_saturating(1, pinned.p());
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            rt::local!(t_2, FixedSizeSignature<ValueKind, 1, 4, 5>);
            self.call_builtin(
                builtin::WasmStringNewWtf16,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params(t_2, ValueKind::I32, INT_PTR_KIND, ValueKind::I32, SMI_KIND);
                    t_2
                })
                .cast(),
                initializer_list::of(&[memory_var, address, *size_var, config_var]),
                decoder.position(),
            );
        }
        self.asm.drop_values(2);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_new_wtf16_array(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        array: Ptr<ValueBaseNoValidationTag>,
        start: Ptr<ValueBaseNoValidationTag>,
        end: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let pinned = LiftoffRegList::new();
        let array_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-3), pinned),
        );
        self.maybe_emit_null_check(decoder, array_reg.gp(), pinned, array.type_);
        let array_var = LiftoffVarState::with_value(ValueKind::Ref, array_reg, 0);
        let config_reg = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        let config = UnicodeConfig::with_source_shared(array.type_.is_shared(), result.type_.is_shared());
        self.load_smi(config_reg, config.raw_as_int());
        let config_var = LiftoffVarState::with_value(SMI_KIND, config_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            rt::local!(t_2, FixedSizeSignature<ValueKind, 1, 4, 5>);
            self.call_builtin(
                builtin::WasmStringNewWtf16Array,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params(t_2, ValueKind::Ref, ValueKind::I32, ValueKind::I32, SMI_KIND);
                    t_2
                })
                .cast(),
                initializer_list::of(&[
                    array_var,
                    /* start */ *self.asm.cache_state_mut().stack_state.end_mut().offset(-2),
                    /* end */ *self.asm.cache_state_mut().stack_state.end_mut().offset(-1),
                    config_var,
                ]),
                decoder.position(),
            );
        }
        self.asm.cache_state_mut().stack_state.pop_back(3);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_const(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: StringConstImmediate,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let index_var = LiftoffVarState::with_offset(ValueKind::I32, imm.index as i32, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
            self.call_builtin(
                builtin::WasmStringConst,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_param_type_2(t_2.p(), ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[index_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_measure_wtf8(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        variant: Utf8Variant,
        str_: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let string_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.maybe_emit_null_check(decoder, string_reg.gp(), pinned, str_.type_);
        self.fuzzer_charge_string_length(decoder, string_reg, pinned);
        let string_var = LiftoffVarState::with_value(ValueKind::Ref, string_reg, 0);
        let builtin: Builtin = match variant {
            Utf8Variant::Utf8 => builtin::WasmStringMeasureUtf8,
            Utf8Variant::LossyUtf8 | Utf8Variant::Wtf8 => builtin::WasmStringMeasureWtf8,
            Utf8Variant::Utf8NoTrap => unreachable!(),
        };
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
            self.call_builtin(
                builtin,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_param_type_2(t_2.p(), ValueKind::Ref);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[string_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_measure_wtf16(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        str_: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let string_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.maybe_emit_null_check(decoder, string_reg.gp(), pinned, str_.type_);
        self.fuzzer_charge_string_length(decoder, string_reg, pinned);
        let value = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned);
        // is_signed
        // trapping
        self.load_object_field(
            decoder,
            value,
            string_reg.gp(),
            NO_REG,
            (offset_of!(String, length) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            ValueKind::I32,
            false,
            false,
            pinned,
        );
        self.asm.push_register(ValueKind::I32, value);
    }

    #[inline]
    pub unsafe fn string_encode_wtf8(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<MemoryIndexImmediate>,
        variant: Utf8Variant,
        str_: Ptr<ValueBaseNoValidationTag>,
        offset: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let mut pinned = LiftoffRegList::new();
        // DCHECK(MatchingMemType(imm.memory, 0));
        let offset_var = self.index_to_var_state_saturating(0, pinned.p());
        let string_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-2), pinned),
        );
        self.maybe_emit_null_check(decoder, string_reg.gp(), pinned, str_.type_);
        self.fuzzer_charge_string_length(decoder, string_reg, pinned);
        let string_var = LiftoffVarState::with_value(ValueKind::Ref, string_reg, 0);
        let memory_var = LiftoffVarState::with_offset(ValueKind::I32, imm.index as i32, 0);
        let variant_var = LiftoffVarState::with_offset(ValueKind::I32, variant as i32, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            rt::local!(t_2, FixedSizeSignature<ValueKind, 1, 4, 5>);
            self.call_builtin(
                builtin::WasmStringEncodeWtf8,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params(t_2, INT_PTR_KIND, ValueKind::I32, ValueKind::I32, ValueKind::Ref);
                    t_2
                })
                .cast(),
                initializer_list::of(&[offset_var, memory_var, variant_var, string_var]),
                decoder.position(),
            );
        }
        self.asm.drop_values(2);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_encode_wtf8_array(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        variant: Utf8Variant,
        str_: Ptr<ValueBaseNoValidationTag>,
        array: Ptr<ValueBaseNoValidationTag>,
        start: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let array_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-2), pinned),
        );
        self.maybe_emit_null_check(decoder, array_reg.gp(), pinned, array.type_);
        let array_var = LiftoffVarState::with_value(ValueKind::Ref, array_reg, 0);
        let string_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-3), pinned),
        );
        self.maybe_emit_null_check(decoder, string_reg.gp(), pinned, str_.type_);
        self.fuzzer_charge_string_length(decoder, string_reg, pinned);
        let string_var = LiftoffVarState::with_value(ValueKind::Ref, string_reg, 0);
        let start_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        let variant_reg = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.load_smi(variant_reg, variant as i32);
        let variant_var = LiftoffVarState::with_value(SMI_KIND, variant_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            rt::local!(t_2, FixedSizeSignature<ValueKind, 1, 4, 5>);
            self.call_builtin(
                builtin::WasmStringEncodeWtf8Array,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params(t_2, ValueKind::Ref, ValueKind::Ref, ValueKind::I32, SMI_KIND);
                    t_2
                })
                .cast(),
                initializer_list::of(&[string_var, array_var, *start_var, variant_var]),
                decoder.position(),
            );
        }
        self.asm.drop_values(3);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_encode_wtf16(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<MemoryIndexImmediate>,
        str_: Ptr<ValueBaseNoValidationTag>,
        offset: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let mut pinned = LiftoffRegList::new();
        // DCHECK(MatchingMemType(imm.memory, 0));
        let offset_var = self.index_to_var_state_saturating(0, pinned.p());
        let string_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-2), pinned),
        );
        self.maybe_emit_null_check(decoder, string_reg.gp(), pinned, str_.type_);
        self.fuzzer_charge_string_length(decoder, string_reg, pinned);
        let string_var = LiftoffVarState::with_value(ValueKind::Ref, string_reg, 0);
        let memory_var = LiftoffVarState::with_offset(ValueKind::I32, imm.index as i32, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 3, 4>);
            self.call_builtin(
                builtin::WasmStringEncodeWtf16,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_3_param_types_2(t_2.p(), ValueKind::Ref, INT_PTR_KIND, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[string_var, offset_var, memory_var]),
                decoder.position(),
            );
        }
        self.asm.drop_values(2);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_encode_wtf16_array(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        str_: Ptr<ValueBaseNoValidationTag>,
        array: Ptr<ValueBaseNoValidationTag>,
        start: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let array_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-2), pinned),
        );
        self.maybe_emit_null_check(decoder, array_reg.gp(), pinned, array.type_);
        let array_var = LiftoffVarState::with_value(ValueKind::Ref, array_reg, 0);
        let string_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-3), pinned),
        );
        self.maybe_emit_null_check(decoder, string_reg.gp(), pinned, str_.type_);
        self.fuzzer_charge_string_length(decoder, string_reg, pinned);
        let string_var = LiftoffVarState::with_value(ValueKind::Ref, string_reg, 0);
        let start_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 3, 4>);
            self.call_builtin(
                builtin::WasmStringEncodeWtf16Array,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_3_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::Ref, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[string_var, array_var, *start_var]),
                decoder.position(),
            );
        }
        self.asm.drop_values(3);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_concat(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        head: Ptr<ValueBaseNoValidationTag>,
        tail: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let tail_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.maybe_emit_null_check(decoder, tail_reg.gp(), pinned, tail.type_);
        let tail_var = LiftoffVarState::with_value(ValueKind::Ref, tail_reg, 0);
        let head_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.maybe_emit_null_check(decoder, head_reg.gp(), pinned, head.type_);
        let head_var = LiftoffVarState::with_value(ValueKind::Ref, head_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin::WasmStringConcat,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::Ref);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[head_var, tail_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_eq(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        a: Ptr<ValueBaseNoValidationTag>,
        b: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        let pinned = LiftoffRegList::with_regs(result_reg);
        let b_reg = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned));
        let a_reg = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned));
        self.asm.spill_all_registers();
        let mut done = Label::new();
        let null = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        let check_for_null = a.type_.is_nullable() || b.type_.is_nullable();
        if check_for_null {
            self.load_null_value_for_compare(null.gp(), pinned, WASM_STRING_REF.to_value_type());
        }
        let frozen = FreezeCacheState::new(self.asm.p());
        // If values pointer-equal, result is 1.
        self.asm.load_constant(result_reg, {
            rt::local!(v = WasmValue::construct_from_i32(1));
            *v
        });
        self.asm.emit_cond_jump(Condition::EQUAL, done.p(), ValueKind::RefNull, a_reg.gp(), b_reg.gp(), frozen);
        // Otherwise if either operand is null, result is 0.
        if check_for_null {
            self.asm.load_constant(result_reg, {
                rt::local!(v = WasmValue::construct_from_i32(0));
                *v
            });
            if a.type_.is_nullable() {
                self.asm.emit_cond_jump(Condition::EQUAL, done.p(), ValueKind::RefNull, a_reg.gp(), null.gp(), frozen);
            }
            if b.type_.is_nullable() {
                self.asm.emit_cond_jump(Condition::EQUAL, done.p(), ValueKind::RefNull, b_reg.gp(), null.gp(), frozen);
            }
        }
        // Ending the frozen state here is fine, because we already spilled the
        // rest of the cache, and the subsequent runtime call will reset the cache
        // state anyway.
        // Operands are pointer-distinct and neither is null; call out to the
        // runtime.

        // Slow path is linear in string length.
        self.fuzzer_charge_string_length(decoder, a_reg, pinned);
        self.fuzzer_charge_string_length(decoder, b_reg, pinned);
        let a_var = LiftoffVarState::with_value(ValueKind::Ref, a_reg, 0);
        let b_var = LiftoffVarState::with_value(ValueKind::Ref, b_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin::WasmStringEqual,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::Ref);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[a_var, b_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        self.asm.bind(done.p());
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_is_usv_sequence(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        str_: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let str_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.maybe_emit_null_check(decoder, str_reg.gp(), pinned, str_.type_);
        self.fuzzer_charge_string_length(decoder, str_reg, pinned);
        let str_var = LiftoffVarState::with_value(ValueKind::Ref, str_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
            self.call_builtin(
                builtin::WasmStringIsUSVSequence,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_param_type_2(t_2.p(), ValueKind::Ref);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[str_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_as_wtf8(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        str_: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let str_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.maybe_emit_null_check(decoder, str_reg.gp(), pinned, str_.type_);
        self.fuzzer_charge_string_length(decoder, str_reg, pinned);
        let str_var = LiftoffVarState::with_value(ValueKind::Ref, str_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
            self.call_builtin(
                builtin::WasmStringAsWtf8,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_param_type_2(t_2.p(), ValueKind::Ref);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[str_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_view_wtf8_advance(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        view: Ptr<ValueBaseNoValidationTag>,
        pos: Ptr<ValueBaseNoValidationTag>,
        bytes: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let bytes_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        let pos_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-2);
        let view_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-3), pinned),
        );
        self.maybe_emit_null_check(decoder, view_reg.gp(), pinned, view.type_);
        self.fuzzer_charge_steps(decoder, 0, pinned);
        let view_var = LiftoffVarState::with_value(ValueKind::Ref, view_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 3, 4>);
            self.call_builtin(
                builtin::WasmStringViewWtf8Advance,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_3_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::I32, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[view_var, *pos_var, *bytes_var]),
                decoder.position(),
            );
        }
        self.asm.drop_values(3);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_view_wtf8_encode(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<MemoryIndexImmediate>,
        variant: Utf8Variant,
        view: Ptr<ValueBaseNoValidationTag>,
        addr: Ptr<ValueBaseNoValidationTag>,
        pos: Ptr<ValueBaseNoValidationTag>,
        bytes: Ptr<ValueBaseNoValidationTag>,
        next_pos: Ptr<ValueBaseNoValidationTag>,
        bytes_written: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let mut pinned = LiftoffRegList::new();
        let bytes_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        let pos_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-2);
        // DCHECK(MatchingMemType(imm.memory, 2));
        let addr_var = self.index_to_var_state_saturating(2, pinned.p());
        let view_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-4), pinned),
        );
        self.maybe_emit_null_check(decoder, view_reg.gp(), pinned, view.type_);
        let view_var = LiftoffVarState::with_value(ValueKind::Ref, view_reg, 0);
        // TODO(jkummerow): Support Smi offsets when constructing {VarState}s
        // directly; avoid requesting a register.
        let memory_reg = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.load_smi(memory_reg, imm.index as i32);
        let memory_var = LiftoffVarState::with_value(SMI_KIND, memory_reg, 0);
        let variant_reg = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.load_smi(variant_reg, variant as i32);
        let variant_var = LiftoffVarState::with_value(SMI_KIND, variant_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 2, 0, 2>);
            rt::local!(t_2, FixedSizeSignature<ValueKind, 2, 6, 8>);
            self.call_builtin(
                builtin::WasmStringViewWtf8Encode,
                ({
                    FixedSizeSignature0::<ValueKind>::returns_value_kind(t.p(), ValueKind::I32, ValueKind::I32);
                    t.params_with_6_param_types(
                        t_2,
                        INT_PTR_KIND,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::Ref,
                        SMI_KIND,
                        SMI_KIND,
                    );
                    t_2
                })
                .cast(),
                initializer_list::of(&[addr_var, *pos_var, *bytes_var, view_var, memory_var, variant_var]),
                decoder.position(),
            );
        }
        self.asm.drop_values(4);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let next_pos_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::I32, next_pos_reg);
        let bytes_written_reg = LiftoffRegister::new(RETURN_REGISTER1);
        self.asm.push_register(ValueKind::I32, bytes_written_reg);
    }

    #[inline]
    pub unsafe fn string_view_wtf8_slice(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        view: Ptr<ValueBaseNoValidationTag>,
        start: Ptr<ValueBaseNoValidationTag>,
        end: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let end_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        let start_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-2);
        let view_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-3), pinned),
        );
        self.maybe_emit_null_check(decoder, view_reg.gp(), pinned, view.type_);
        self.fuzzer_charge_steps(decoder, 0, pinned);
        let view_var = LiftoffVarState::with_value(ValueKind::Ref, view_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 3, 4>);
            self.call_builtin(
                builtin::WasmStringViewWtf8Slice,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_3_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::I32, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[view_var, *start_var, *end_var]),
                decoder.position(),
            );
        }
        self.asm.drop_values(3);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_as_wtf16(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        str_: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let str_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.maybe_emit_null_check(decoder, str_reg.gp(), pinned, str_.type_);
        let str_var = LiftoffVarState::with_value(ValueKind::Ref, str_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
            self.call_builtin(
                builtin::WasmStringAsWtf16,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_param_type_2(t_2.p(), ValueKind::Ref);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[str_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_view_wtf16_get_code_unit(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        view: Ptr<ValueBaseNoValidationTag>,
        pos: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let pos_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let view_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.maybe_emit_null_check(decoder, view_reg.gp(), pinned, view.type_);
        let view_var = LiftoffVarState::with_value(ValueKind::Ref, view_reg, 0);
        let pos_var = LiftoffVarState::with_value(ValueKind::I32, pos_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin::WasmStringViewWtf16GetCodeUnit,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[view_var, pos_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_view_wtf16_encode(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<MemoryIndexImmediate>,
        view: Ptr<ValueBaseNoValidationTag>,
        offset: Ptr<ValueBaseNoValidationTag>,
        pos: Ptr<ValueBaseNoValidationTag>,
        codeunits: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        self.fuzzer_charge_steps(decoder, 0, LiftoffRegList::new());
        let mut pinned = LiftoffRegList::new();
        let codeunits_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        let pos_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-2);
        // DCHECK(MatchingMemType(imm.memory, 2));
        let offset_var = self.index_to_var_state_saturating(2, pinned.p());
        let view_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-4), pinned),
        );
        self.maybe_emit_null_check(decoder, view_reg.gp(), pinned, view.type_);
        let view_var = LiftoffVarState::with_value(ValueKind::Ref, view_reg, 0);
        let memory_reg = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
        self.load_smi(memory_reg, imm.index as i32);
        let memory_var = LiftoffVarState::with_value(SMI_KIND, memory_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            rt::local!(t_2, FixedSizeSignature<ValueKind, 1, 5, 6>);
            self.call_builtin(
                builtin::WasmStringViewWtf16Encode,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_1(t_2, INT_PTR_KIND, ValueKind::I32, ValueKind::I32, ValueKind::Ref, SMI_KIND);
                    t_2
                })
                .cast(),
                initializer_list::of(&[offset_var, *pos_var, *codeunits_var, view_var, memory_var]),
                decoder.position(),
            );
        }
        self.asm.drop_values(4);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_view_wtf16_slice(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        view: Ptr<ValueBaseNoValidationTag>,
        start: Ptr<ValueBaseNoValidationTag>,
        end: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let end_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let start_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        let view_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.maybe_emit_null_check(decoder, view_reg.gp(), pinned, view.type_);
        self.fuzzer_charge_steps_liftoff_register(decoder, end_reg, ValueKind::I32, pinned);
        let view_var = LiftoffVarState::with_value(ValueKind::Ref, view_reg, 0);
        let start_var = LiftoffVarState::with_value(ValueKind::I32, start_reg, 0);
        let end_var = LiftoffVarState::with_value(ValueKind::I32, end_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 3, 4>);
            self.call_builtin(
                builtin::WasmStringViewWtf16Slice,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_3_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::I32, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[view_var, start_var, end_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_as_iter(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        str_: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let str_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.maybe_emit_null_check(decoder, str_reg.gp(), pinned, str_.type_);
        let str_var = LiftoffVarState::with_value(ValueKind::Ref, str_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
            self.call_builtin(
                builtin::WasmStringAsIter,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_param_type_2(t_2.p(), ValueKind::Ref);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[str_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_view_iter_next(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        view: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let view_reg = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
        self.maybe_emit_null_check(decoder, view_reg.gp(), pinned, view.type_);
        let view_var = LiftoffVarState::with_value(ValueKind::Ref, view_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
            self.call_builtin(
                builtin::WasmStringViewIterNext,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_param_type_2(t_2.p(), ValueKind::Ref);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[view_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_view_iter_advance(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        view: Ptr<ValueBaseNoValidationTag>,
        codepoints: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let codepoints_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        let view_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-2), pinned),
        );
        self.maybe_emit_null_check(decoder, view_reg.gp(), pinned, view.type_);
        let view_var = LiftoffVarState::with_value(ValueKind::Ref, view_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin::WasmStringViewIterAdvance,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[view_var, *codepoints_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.drop_values(2);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_view_iter_rewind(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        view: Ptr<ValueBaseNoValidationTag>,
        codepoints: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let codepoints_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        let view_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-2), pinned),
        );
        self.maybe_emit_null_check(decoder, view_reg.gp(), pinned, view.type_);
        let view_var = LiftoffVarState::with_value(ValueKind::Ref, view_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin::WasmStringViewIterRewind,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[view_var, *codepoints_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.drop_values(2);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_view_iter_slice(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        view: Ptr<ValueBaseNoValidationTag>,
        codepoints: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let codepoints_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        let view_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-2), pinned),
        );
        self.maybe_emit_null_check(decoder, view_reg.gp(), pinned, view.type_);
        self.fuzzer_charge_steps(decoder, 0, pinned);
        let view_var = LiftoffVarState::with_value(ValueKind::Ref, view_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin::WasmStringViewIterSlice,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::I32);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[view_var, *codepoints_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.drop_values(2);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_compare(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        lhs: Ptr<ValueBaseNoValidationTag>,
        rhs: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let rhs_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-1), pinned),
        );
        self.maybe_emit_null_check(decoder, rhs_reg.gp(), pinned, rhs.type_);
        self.fuzzer_charge_string_length(decoder, rhs_reg, pinned);
        let rhs_var = LiftoffVarState::with_value(ValueKind::Ref, rhs_reg, 0);
        let lhs_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-2), pinned),
        );
        self.maybe_emit_null_check(decoder, lhs_reg.gp(), pinned, lhs.type_);
        self.fuzzer_charge_string_length(decoder, lhs_reg, pinned);
        let lhs_var = LiftoffVarState::with_value(ValueKind::Ref, lhs_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin::WasmStringCompare,
                ({
                    FixedSizeSignature0::returns(t.p(), SMI_KIND);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::Ref, ValueKind::Ref);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[lhs_var, rhs_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.drop_values(2);
        self.asm.p().cast::<MacroAssembler>().smi_to_int32(RETURN_REGISTER0);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn string_from_code_point(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        code_point: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let codepoint_var = self.asm.cache_state_mut().stack_state.end_mut().offset(-1);
        let shared_var = LiftoffVarState::with_offset(SMI_KIND, 0, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 2, 3>);
            self.call_builtin(
                builtin::WasmStringFromCodePoint,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::Ref);
                    t.params_with_2_param_types_2(t_2.p(), ValueKind::I32, SMI_KIND);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[*codepoint_var, shared_var]),
                decoder.position(),
            );
        }
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.drop_values(1);
        self.asm.push_register(ValueKind::Ref, result_reg);
    }

    #[inline]
    pub unsafe fn string_hash(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        string: Ptr<ValueBaseNoValidationTag>,
        result: Ptr<ValueBaseNoValidationTag>,
    ) {
        let pinned = LiftoffRegList::new();
        let string_reg = pinned.set_liftoff_register(
            self.asm.load_to_register(*self.asm.cache_state_mut().stack_state.end_mut().offset(-1), pinned),
        );
        self.maybe_emit_null_check(decoder, string_reg.gp(), pinned, string.type_);
        self.fuzzer_charge_string_length(decoder, string_reg, pinned);
        let string_var = LiftoffVarState::with_value(ValueKind::Ref, string_reg, 0);
        {
            let mut t = rt::room!(FixedSizeSignature<ValueKind, 1, 0, 1>);
            let mut t_2 = rt::room!(FixedSizeSignature<ValueKind, 1, 1, 2>);
            self.call_builtin(
                builtin::WasmStringHash,
                ({
                    FixedSizeSignature0::returns(t.p(), ValueKind::I32);
                    t.params_with_param_type_2(t_2.p(), ValueKind::Ref);
                    t_2.p()
                })
                .cast(),
                initializer_list::of(&[string_var]),
                decoder.position(),
            );
        }
        let result_reg = LiftoffRegister::new(RETURN_REGISTER0);
        self.asm.drop_values(1);
        self.asm.push_register(ValueKind::I32, result_reg);
    }

    #[inline]
    pub unsafe fn call_direct_with_call_jump_mode(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<CallFunctionImmediate>,
        args: Ptr<ValueBaseNoValidationTag>,
        returns: Ptr<ValueBaseNoValidationTag>,
        call_jump_mode: CallJumpMode,
    ) {
        rt::local!(sig = MostlySmallValueKindSig::construct(self.zone, imm.sig));
        let range = sig.returns();
        for ret_ in rt::values(range.begin(), range.end()) {
            if !self.check_supported_type(decoder, ret_, c"return".p()) {
                return;
            }
        }
        let needs_indirect_call = imm.index < self.env.module.num_imported_functions;
        let mut call_descriptor = get_wasm_call_descriptor(
            self.zone,
            imm.sig,
            if needs_indirect_call { WasmCallKind::WasmIndirectFunction } else { WasmCallKind::WasmFunction },
            false,
        );
        call_descriptor = get_lowered_call_descriptor(self.zone, call_descriptor);
        let vector_slot = self.next_feedback_vector_slot(decoder);
        if V8_FLAGS.wasm_inlining.to_value() {
            self.encountered_call_instructions.push_back_copy(imm.index);
        }
        if needs_indirect_call {
            // A direct call to an imported function.
            let pinned = LiftoffRegList::new();
            let implicit_arg =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
            let mut target =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
            let dispatch_table = target;
            const {
                assert!(
                    WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET_END as i32 + 1
                        - WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET as i32
                        == TAGGED_SIZE,
                    "field in WasmTrustedInstanceData does not have the expected size"
                )
            };
            self.asm.load_protected_pointer(
                dispatch_table,
                self.load_instance_into_register(pinned, dispatch_table),
                WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE_FOR_IMPORTS_OFFSET as i32,
            );
            self.asm.load_protected_pointer(
                implicit_arg,
                dispatch_table,
                WasmDispatchTableForImports::offset_of(imm.index as i32)
                    .wrapping_add(WasmDispatchTableForImports::IMPLICIT_ARG_BIAS as i32),
            );
            self.asm.load_code_pointer(
                target,
                dispatch_table,
                WasmDispatchTableForImports::offset_of(imm.index as i32)
                    .wrapping_add(WasmDispatchTableForImports::TARGET_BIAS as i32),
            );
            self.asm.prepare_call(sig.cast(), call_descriptor, target.p(), implicit_arg);
            if matches!(call_jump_mode, CallJumpMode::TailCall) {
                self.asm.prepare_tail_call(
                    call_descriptor.parameter_slot_count() as i32,
                    call_descriptor.get_stack_parameter_delta(self.descriptor),
                );
                self.asm.tail_call_indirect(call_descriptor, target);
            } else {
                self.source_position_table_builder.add_position(
                    self.asm.pc_offset() as usize,
                    SourcePosition::new(decoder.position(), SourcePosition::NOT_INLINED),
                    true,
                    true,
                );
                self.asm.call_indirect(call_descriptor, target);
                let pc_offset = self.asm.pc_offset_for_safepoint();
                self.finish_call(decoder, sig.cast(), call_descriptor, pc_offset);
            }
        } else {
            // Update call counts for inlining.
            if V8_FLAGS.wasm_inlining.to_value() {
                let vector = self.asm.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::new());
                self.asm.fill(vector, WasmLiftoffFrameConstants::FEEDBACK_VECTOR_OFFSET, INT_PTR_KIND);
                self.asm.increment_smi(
                    vector,
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(vector_slot)
                        .wrapping_sub(HEAP_OBJECT_TAG),
                );
                // Warning: {vector} may be clobbered by {increment_smi}!
            }
            // A direct call within this module just gets the current instance.
            self.asm.prepare_call(sig.cast(), call_descriptor, Ptr::null(), NO_REG);
            // Just encode the function index. This will be patched at instantiation.
            let addr = imm.index as usize;
            if matches!(call_jump_mode, CallJumpMode::TailCall) {
                rt::dcheck!(self.descriptor.can_tail_call(call_descriptor));
                self.asm.prepare_tail_call(
                    call_descriptor.parameter_slot_count() as i32,
                    call_descriptor.get_stack_parameter_delta(self.descriptor),
                );
                self.asm.tail_call_native_wasm_code(addr);
            } else {
                self.source_position_table_builder.add_position(
                    self.asm.pc_offset() as usize,
                    SourcePosition::new(decoder.position(), SourcePosition::NOT_INLINED),
                    true,
                    true,
                );
                self.asm.call_native_wasm_code(addr);
                let pc_offset = self.asm.pc_offset_for_safepoint();
                self.finish_call(decoder, sig.cast(), call_descriptor, pc_offset);
            }
        }
    }

    #[inline]
    pub unsafe fn call_indirect_impl(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        imm: Ptr<CallIndirectImmediate>,
        call_jump_mode: CallJumpMode,
    ) {
        rt::local!(sig = MostlySmallValueKindSig::construct(self.zone, imm.sig));
        let range = sig.returns();
        for ret_ in rt::values(range.begin(), range.end()) {
            if !self.check_supported_type(decoder, ret_, c"return".p()) {
                return;
            }
        }
        let table = imm.table_imm.table;
        if self.deopt_info_bytecode_offset == Decoder::pc_offset(&*decoder)
            && matches!(self.deopt_location_kind, LocationKindForDeopt::EagerDeopt)
        {
            check_3!(V8_FLAGS.wasm_deopt, c"v8_flags.wasm_deopt");
            self.emit_deopt_point(decoder);
        }
        let mut pinned = LiftoffRegList::new();
        let index_slot = self.index_to_var_state_saturating(0, pinned.p());
        let is_static_index = index_slot.is_const();
        let mut index_reg: Register =
            if is_static_index { NO_REG } else { pinned.set(self.asm.load_to_register(index_slot, pinned).gp()) };
        const { assert!(V8_MAX_WASM_TABLE_SIZE <= MAX_UINT32 as usize) };
        let max_table_size = if table.has_maximum_size {
            *min(table.maximum_size.p(), Ptr::to(&mut (wasm_engine::max_table_size() as usize)))
        } else {
            wasm_engine::max_table_size() as usize
        } as u32;
        let statically_oob = is_static_index && index_slot.i32_const() as u32 >= max_table_size;
        let mut temps = TempRegisterScope::new();
        pinned.bitor_assign(temps.add_temp_registers(3, RegClass::GpReg, self.asm.p(), pinned));
        rt::scoped!(ScopedTempRegister, dispatch_table = ScopedTempRegister::new(temps.p(), RegClass::GpReg));
        if imm.table_imm.index == 0 {
            // Load the dispatch table directly.
            const {
                assert!(
                    WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE0_OFFSET_END as i32 + 1
                        - WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE0_OFFSET as i32
                        == TAGGED_SIZE,
                    "field in WasmTrustedInstanceData does not have the expected size"
                )
            };
            self.asm.load_protected_pointer(
                dispatch_table.gp_reg(),
                self.load_instance_into_register(pinned, dispatch_table.gp_reg()),
                WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLE0_OFFSET as i32,
            );
        } else {
            // Load the dispatch table from the ProtectedFixedArray of all dispatch
            // tables.
            let dispatch_tables = dispatch_table.gp_reg();
            const {
                assert!(
                    WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLES_OFFSET_END as i32 + 1
                        - WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLES_OFFSET as i32
                        == TAGGED_SIZE,
                    "field in WasmTrustedInstanceData does not have the expected size"
                )
            };
            self.asm.load_protected_pointer(
                dispatch_tables,
                self.load_instance_into_register(pinned, dispatch_tables),
                WasmTrustedInstanceData::PROTECTED_DISPATCH_TABLES_OFFSET as i32,
            );
            self.asm.load_protected_pointer(
                dispatch_table.gp_reg(),
                dispatch_tables,
                TaggedArrayBaseProtectedFixedArray::offset_of_element_at(imm.table_imm.index as i32),
            );
        }
        {
            // Bounds check against the table size: Compare against the dispatch table
            // size, or a constant if the size is statically known.
            let needs_dynamic_size = !table.has_maximum_size || table.maximum_size != table.initial_size as usize;
            rt::scoped!(ScopedTempRegister, table_size = ScopedTempRegister::new(temps.p(), RegClass::GpReg));
            let out_of_bounds = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapTableOutOfBounds);
            if statically_oob {
                self.asm.emit_jump(out_of_bounds.label());
                // This case is unlikely to happen in production. Thus we just continue
                // generating code afterwards, to make sure that the stack is in a
                // consistent state for following instructions.
            } else if needs_dynamic_size {
                self.asm.load(
                    table_size.reg(),
                    dispatch_table.gp_reg(),
                    NO_REG,
                    WasmDispatchTable::LENGTH_OFFSET - HEAP_OBJECT_TAG as usize,
                    LoadType::new(LoadTypeValue::I32Load),
                    Ptr::null(),
                    false,
                    false,
                    false,
                );
                if is_static_index {
                    self.asm.emit_i32_cond_jumpi(
                        Condition::UNSIGNED_LESS_THAN_EQUAL,
                        out_of_bounds.label(),
                        table_size.gp_reg(),
                        index_slot.i32_const(),
                        *out_of_bounds.frozen(),
                    );
                } else {
                    let mut comparison_type = ValueKind::I32;
                    if is64() && table.is_table64() {
                        // {index_reg} is a uintptr, so do a ptrsize comparison.
                        self.asm.emit_u32_to_uintptr(table_size.gp_reg(), table_size.gp_reg());
                        comparison_type = INT_PTR_KIND;
                    }
                    self.asm.emit_cond_jump(
                        Condition::UNSIGNED_LESS_THAN_EQUAL,
                        out_of_bounds.label(),
                        comparison_type,
                        table_size.gp_reg(),
                        index_reg,
                        *out_of_bounds.frozen(),
                    );
                }
            } else if !is_static_index {
                if is64() && table.is_table64() {
                    // On 32-bit, this is the same as below, so include the `Is64()` test
                    // to statically tell the compiler to skip this branch.
                    // Note: {max_table_size} will be sign-extended, which is fine because
                    // the MSB is known to be 0 (asserted by the static_assert below).
                    const { assert!(V8_MAX_WASM_TABLE_SIZE <= MAX_INT as usize) };
                    self.asm.emit_ptrsize_cond_jumpi(
                        Condition::UNSIGNED_GREATER_THAN_EQUAL,
                        out_of_bounds.label(),
                        index_reg,
                        max_table_size as i32,
                        *out_of_bounds.frozen(),
                    );
                } else {
                    self.asm.emit_i32_cond_jumpi(
                        Condition::UNSIGNED_GREATER_THAN_EQUAL,
                        out_of_bounds.label(),
                        index_reg,
                        max_table_size as i32,
                        *out_of_bounds.frozen(),
                    );
                }
            }
        }
        // If the function index is dynamic, compute a pointer to the dispatch table
        // entry. Otherwise remember the static offset from the dispatch table to
        // add it to later loads from that table.
        rt::scoped!(ScopedTempRegister, dispatch_table_base = ScopedTempRegister::new_move(dispatch_table.p()));
        let dispatch_table_offset: i32 = if is_static_index {
            // Avoid potential integer overflow here by excluding too large
            // (statically OOB) indexes. This code is not reached for statically OOB
            // indexes anyway.
            if statically_oob { HEAP_OBJECT_TAG } else { WasmDispatchTable::offset_of(index_slot.i32_const()) }
        } else {
            // TODO(clemensb): Produce better code for this (via more specialized
            // platform-specific methods?).

            let mut entry_offset = index_reg;
            // After this computation we don't need the index register any more. If
            // there is no other user we can overwrite it.
            let index_reg_still_used = self.asm.cache_state_mut().get_use_count(LiftoffRegister::new(index_reg)) > 1;
            if index_reg_still_used {
                entry_offset = temps.acquire(RegClass::GpReg).gp();
            }
            self.asm.emit_u32_to_uintptr(entry_offset, index_reg);
            index_reg = NO_REG;
            self.asm.emit_ptrsize_muli(entry_offset, entry_offset, WasmDispatchTable::ENTRY_SIZE as i32);
            self.asm.emit_ptrsize_add(dispatch_table_base.gp_reg(), dispatch_table_base.gp_reg(), entry_offset);
            if index_reg_still_used {
                temps.return_register(entry_offset.p());
            }
            WasmDispatchTable::ENTRIES_OFFSET as i32
        };
        let needs_type_check =
            !equivalent_types(table.type_.as_non_null(), ValueType::ref_(imm.sig_imm.heap_type()), decoder.module);
        let needs_null_check = table.type_.is_nullable();
        // We do both the type check and the null check by checking the signature,
        // so this shares most code. For the null check we then only check if the
        // stored signature is != -1.
        if needs_type_check || needs_null_check {
            rt::scoped!(ScopedTempRegister, real_sig_id = ScopedTempRegister::new(temps.p(), RegClass::GpReg));
            // Load the signature from the dispatch table.
            self.asm.load(
                real_sig_id.reg(),
                dispatch_table_base.gp_reg(),
                NO_REG,
                (dispatch_table_offset as usize)
                    .wrapping_add(WasmDispatchTable::SIG_BIAS)
                    .wrapping_sub(HEAP_OBJECT_TAG as usize),
                LoadType::new(LoadTypeValue::I32Load),
                Ptr::null(),
                false,
                false,
                false,
            );
            // Compare against expected signature.
            // Since Liftoff code is never serialized (hence not reused across
            // isolates / processes) the canonical signature ID is a static integer.
            let canonical_sig_id = decoder.module.canonical_sig_id(imm.sig_imm.index);
            let null_func = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapNullFunc);
            let sig_mismatch = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapFuncSigMismatch);
            if !needs_type_check {
                rt::dcheck!(needs_null_check);
                // Only check for -1 (nulled table entry).
                self.asm.emit_i32_cond_jumpi(
                    Condition::EQUAL,
                    null_func.label(),
                    real_sig_id.gp_reg(),
                    -1,
                    *null_func.frozen(),
                );
            } else if !decoder.module.type_(imm.sig_imm.index).is_final {
                let mut success_label = Label::new();
                if needs_null_check {
                    self.asm.emit_i32_cond_jumpi(
                        Condition::EQUAL,
                        null_func.label(),
                        real_sig_id.gp_reg(),
                        -1,
                        *null_func.frozen(),
                    );
                }
                self.asm.emit_i32_cond_jumpi(
                    Condition::EQUAL,
                    success_label.p(),
                    real_sig_id.gp_reg(),
                    canonical_sig_id.index as i32,
                    *sig_mismatch.frozen(),
                );
                rt::scoped!(ScopedTempRegister, real_rtt = ScopedTempRegister::new(temps.p(), RegClass::GpReg));
                self.asm.load_full_pointer(
                    real_rtt.gp_reg(),
                    ROOT_REGISTER,
                    IsolateData::root_slot_offset(RootIndex::WasmCanonicalRtts),
                );
                self.asm.load_tagged_pointer(
                    real_rtt.gp_reg(),
                    real_rtt.gp_reg(),
                    real_sig_id.gp_reg(),
                    WeakFixedArray::offset_of_data_start_weak_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                    Ptr::null(),
                    true,
                );
                // real_sig_id is not used any more.
                real_sig_id.reset();
                // Remove the weak reference tag.
                self.asm.emit_i64_andi(real_rtt.reg(), real_rtt.reg(), !WEAK_HEAP_OBJECT_MASK as i32);
                // Constant-time subtyping check: load exactly one candidate RTT from
                // the supertypes list.
                // Step 1: load the WasmTypeInfo.
                let type_info_offset = (offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32)
                    .wrapping_sub(HEAP_OBJECT_TAG);
                rt::scoped!(ScopedTempRegister, type_info = ScopedTempRegister::new_move(real_rtt.p()));
                self.asm.load_tagged_pointer(
                    type_info.gp_reg(),
                    type_info.gp_reg(),
                    NO_REG,
                    type_info_offset,
                    Ptr::null(),
                    false,
                );
                // Step 2: check the list's length if needed.
                let rtt_depth = get_subtyping_depth(decoder.module, imm.sig_imm.index) as u32;
                if rtt_depth >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                    rt::scoped!(ScopedTempRegister, list_length = ScopedTempRegister::new(temps.p(), RegClass::GpReg));
                    let offset = (offset_of!(WasmTypeInfo, supertypes_length) as i32).wrapping_sub(HEAP_OBJECT_TAG);
                    self.asm.load_smi_as_int32(list_length.reg(), type_info.gp_reg(), offset);
                    self.asm.emit_i32_cond_jumpi(
                        Condition::UNSIGNED_LESS_THAN_EQUAL,
                        sig_mismatch.label(),
                        list_length.gp_reg(),
                        rtt_depth as i32,
                        *sig_mismatch.frozen(),
                    );
                }
                // Step 3: load the candidate list slot, and compare it.
                rt::scoped!(ScopedTempRegister, maybe_match = ScopedTempRegister::new_move(type_info.p()));
                self.asm.load_tagged_pointer(
                    maybe_match.gp_reg(),
                    maybe_match.gp_reg(),
                    NO_REG,
                    WasmTypeInfo::SUPERTYPES_OFFSET
                        .wrapping_add((rtt_depth as i32).wrapping_mul(TAGGED_SIZE))
                        .wrapping_sub(HEAP_OBJECT_TAG),
                    Ptr::null(),
                    false,
                );
                rt::scoped!(ScopedTempRegister, formal_rtt = ScopedTempRegister::new(temps.p(), RegClass::GpReg));
                // Instead of {pinned}, we use {GP_CACHE_REG_LIST} as the list of pinned
                // registers, to prevent any attempt to cache the instance, which would
                // be incompatible with the {FREEZE_STATE} that is in effect here.
                const {
                    assert!(
                        WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET_END as i32 + 1
                            - WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as i32
                            == TAGGED_SIZE,
                        "field in WasmTrustedInstanceData does not have the expected size"
                    )
                };
                self.asm.load_tagged_pointer_from_instance(
                    formal_rtt.gp_reg(),
                    self.load_instance_into_register(GP_CACHE_REG_LIST, formal_rtt.gp_reg()),
                    WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as i32,
                );
                self.asm.load_tagged_pointer(
                    formal_rtt.gp_reg(),
                    formal_rtt.gp_reg(),
                    NO_REG,
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(imm.sig_imm.index.index as i32)
                        .wrapping_sub(HEAP_OBJECT_TAG),
                    Ptr::null(),
                    false,
                );
                self.asm.emit_cond_jump(
                    Condition::NOT_EQUAL,
                    sig_mismatch.label(),
                    ValueKind::Ref,
                    formal_rtt.gp_reg(),
                    maybe_match.gp_reg(),
                    *sig_mismatch.frozen(),
                );
                self.asm.bind(success_label.p());
            } else {
                if needs_null_check {
                    self.asm.emit_i32_cond_jumpi(
                        Condition::EQUAL,
                        null_func.label(),
                        real_sig_id.gp_reg(),
                        -1,
                        *null_func.frozen(),
                    );
                }
                self.asm.emit_i32_cond_jumpi(
                    Condition::NOT_EQUAL,
                    sig_mismatch.label(),
                    real_sig_id.gp_reg(),
                    canonical_sig_id.index as i32,
                    *sig_mismatch.frozen(),
                );
            }
        }
        self.asm.drop_values(1);
        // The first parameter will be either a WasmTrustedInstanceData or a
        // WasmImportData.
        let mut implicit_arg = temps.acquire(RegClass::GpReg).gp();
        let mut target = temps.acquire(RegClass::GpReg).gp();
        self.asm.load_protected_pointer(
            implicit_arg,
            dispatch_table_base.gp_reg(),
            dispatch_table_offset.wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32),
        );
        self.asm.load_code_pointer(
            target,
            dispatch_table_base.gp_reg(),
            dispatch_table_offset.wrapping_add(WasmDispatchTable::TARGET_BIAS as i32),
        );
        if V8_FLAGS.wasm_inlining_call_indirect.to_value() {
            rt::scoped!(ScopedTempRegister, vector = ScopedTempRegister::new_move(dispatch_table_base.p()));
            self.asm.fill(vector.reg(), WasmLiftoffFrameConstants::FEEDBACK_VECTOR_OFFSET, ValueKind::Ref);
            let vector_var = LiftoffVarState::with_value(ValueKind::Ref, vector.reg(), 0);
            let vector_slot = self.next_feedback_vector_slot(decoder);
            self.encountered_call_instructions.push_back_copy(FunctionTypeFeedback::CALL_INDIRECT);
            let index_var = LiftoffVarState::with_offset(ValueKind::I32, vector_slot, 0);
            // Thread the target and ref through the builtin call (i.e., pass them
            // as parameters and return them unchanged) as `CallBuiltin` otherwise
            // clobbers them. (The spilling code in `spill_all_registers` is only
            // aware of registers used on Liftoff's abstract value stack, not the
            // ones manually allocated above.)
            // TODO(335082212): We could avoid this and reduce the code size for
            // each call_indirect by moving the target and ref lookup into the
            // builtin as well.
            // However, then we would either (a) need to replicate the optimizations
            // above for static indices etc., which increases code duplication and
            // maintenance cost, or (b) regress performance even more than the
            // builtin call itself already does.
            // All in all, let's keep it simple at first, i.e., share the maximum
            // amount of code when inlining is enabled vs. not.
            let target_var = LiftoffVarState::with_value(ValueKind::I32, LiftoffRegister::new(target), 0);
            let implicit_arg_var = LiftoffVarState::with_value(ValueKind::Ref, LiftoffRegister::new(implicit_arg), 0);
            // CallIndirectIC(vector: FixedArray, vectorIndex: int32,
            //                target: WasmCodePointer (== uint32),
            //                implicitArg: WasmTrustedInstanceData|WasmImportData)
            //               -> <target, implicit_arg>
            {
                let mut t = rt::room!(FixedSizeSignature<ValueKind, 2, 0, 2>);
                rt::local!(t_2, FixedSizeSignature<ValueKind, 2, 4, 6>);
                self.call_builtin(
                    builtin::CallIndirectIC,
                    ({
                        FixedSizeSignature0::<ValueKind>::returns_value_kind(t.p(), INT_PTR_KIND, INT_PTR_KIND);
                        t.params(t_2, ValueKind::Ref, ValueKind::I32, ValueKind::I32, ValueKind::Ref);
                        t_2
                    })
                    .cast(),
                    initializer_list::of(&[vector_var, index_var, target_var, implicit_arg_var]),
                    decoder.position(),
                );
            }
            target = RETURN_REGISTER0;
            implicit_arg = RETURN_REGISTER1;
        }
        let mut call_descriptor =
            get_wasm_call_descriptor(self.zone, imm.sig, WasmCallKind::WasmIndirectFunction, false);
        call_descriptor = get_lowered_call_descriptor(self.zone, call_descriptor);
        self.asm.prepare_call(sig.cast(), call_descriptor, target.p(), implicit_arg);
        if matches!(call_jump_mode, CallJumpMode::TailCall) {
            self.asm.prepare_tail_call(
                call_descriptor.parameter_slot_count() as i32,
                call_descriptor.get_stack_parameter_delta(self.descriptor),
            );
            self.asm.tail_call_indirect(call_descriptor, target);
        } else {
            self.source_position_table_builder.add_position(
                self.asm.pc_offset() as usize,
                SourcePosition::new(decoder.position(), SourcePosition::NOT_INLINED),
                true,
                true,
            );
            self.asm.call_indirect(call_descriptor, target);
            let pc_offset = self.asm.pc_offset_for_safepoint();
            self.finish_call(decoder, sig.cast(), call_descriptor, pc_offset);
        }
    }

    #[inline]
    pub unsafe fn store_frame_description_for_deopt(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        // DCHECK(v8_flags.wasm_deopt);
        // DCHECK(!frame_description);
        // V8_ENABLE_CET_SHADOW_STACK
        self.frame_description.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<
                _,
                unique_ptr<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>,
            >(LiftoffFrameDescriptionForDeopt::new_move(Ptr::to(
                &mut rt::scoped(LiftoffFrameDescriptionForDeopt {
                    wire_bytes_offset: Decoder::pc_offset(&*decoder),
                    pc_offset: self.asm.pc_offset() as u32,
                    var_state: vector::with_first_first(
                        self.asm.cache_state_mut().stack_state.begin_mut(),
                        self.asm.cache_state_mut().stack_state.end_mut(),
                    ),
                    trusted_instance: self.asm.cache_state_mut().cached_instance_data,
                    total_frame_size: 0,
                })
                .0,
            ))))
            .0,
        ));
    }

    #[inline]
    pub unsafe fn emit_deopt_point(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        rt::local!(initial_state = CacheState::construct(self.zone));
        initial_state.split(self.asm.cache_state_mut());
        // TODO(mliedtke): The deopt point should be in out-of-line-code.
        let mut deopt_point = Label::new();
        let mut callref = Label::new();
        self.asm.emit_jump(callref.p());
        self.asm.bind(deopt_point.p());
        self.store_frame_description_for_deopt(decoder);
        self.call_builtin(
            builtin::WasmLiftoffDeoptFinish,
            Ptr::to(&mut FixedSizeSignature0::<ValueKind>::new().base),
            initializer_list::new(),
            NO_SOURCE_POSITION,
        );
        self.asm.merge_stack_with(initial_state, 0, JumpDirection::ForwardJump);
        self.asm.cache_state_mut().steal(initial_state);
        self.asm.bind(callref.p());
    }

    #[inline]
    pub unsafe fn call_ref_impl(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        func_ref_type: ValueType,
        type_sig: Ptr<FunctionSig>,
        call_jump_mode: CallJumpMode,
    ) {
        rt::local!(sig = MostlySmallValueKindSig::construct(self.zone, type_sig));
        let range = sig.returns();
        for ret_ in rt::values(range.begin(), range.end()) {
            if !self.check_supported_type(decoder, ret_, c"return".p()) {
                return;
            }
        }
        let mut call_descriptor =
            get_wasm_call_descriptor(self.zone, type_sig, WasmCallKind::WasmIndirectFunction, false);
        call_descriptor = get_lowered_call_descriptor(self.zone, call_descriptor);
        let mut target_reg: Register;
        let implicit_arg_reg: Register;
        if V8_FLAGS.wasm_inlining.to_value() {
            if self.deopt_info_bytecode_offset == Decoder::pc_offset(&*decoder)
                && matches!(self.deopt_location_kind, LocationKindForDeopt::EagerDeopt)
            {
                check_3!(V8_FLAGS.wasm_deopt, c"v8_flags.wasm_deopt");
                self.emit_deopt_point(decoder);
            }
            let pinned = LiftoffRegList::new();
            let func_ref = pinned.set_liftoff_register(self.asm.pop_to_register(pinned));
            let vector = pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned));
            self.maybe_emit_null_check(decoder, func_ref.gp(), pinned, func_ref_type);
            let func_ref_var = LiftoffVarState::with_value(ValueKind::Ref, func_ref, 0);
            self.asm.fill(vector, WasmLiftoffFrameConstants::FEEDBACK_VECTOR_OFFSET, ValueKind::Ref);
            let vector_var = LiftoffVarState::with_value(ValueKind::Ref, vector, 0);
            let vector_slot = self.next_feedback_vector_slot(decoder);
            self.encountered_call_instructions.push_back_copy(FunctionTypeFeedback::CALL_REF);
            let index_var = LiftoffVarState::with_offset(ValueKind::I32, vector_slot, 0);
            // CallRefIC(vector: FixedArray, vectorIndex: int32,
            //           funcref: WasmFuncRef) -> <target, implicit_arg>
            {
                let mut t = rt::room!(FixedSizeSignature<ValueKind, 2, 0, 2>);
                rt::local!(t_2, FixedSizeSignature<ValueKind, 2, 3, 5>);
                self.call_builtin(
                    builtin::CallRefIC,
                    ({
                        FixedSizeSignature0::<ValueKind>::returns_value_kind(t.p(), INT_PTR_KIND, INT_PTR_KIND);
                        t.params_with_3_param_types_2(t_2, ValueKind::Ref, ValueKind::I32, ValueKind::Ref);
                        t_2
                    })
                    .cast(),
                    initializer_list::of(&[vector_var, index_var, func_ref_var]),
                    decoder.position(),
                );
            }
            target_reg = LiftoffRegister::new(RETURN_REGISTER0).gp();
            implicit_arg_reg = RETURN_REGISTER1;
        } else {
            // v8_flags.wasm_inlining
            // Non-feedback-collecting version.
            // Executing a write barrier needs temp registers; doing this on a
            // conditional branch confuses the LiftoffAssembler's register management.
            // Spill everything up front to work around that.
            self.asm.spill_all_registers();
            let pinned = LiftoffRegList::new();
            let func_ref = pinned.set_liftoff_register(self.asm.pop_to_modifiable_register(pinned)).gp();
            self.maybe_emit_null_check(decoder, func_ref, pinned, func_ref_type);
            implicit_arg_reg =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
            target_reg =
                pinned.set_liftoff_register(self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
            // Load the WasmInternalFunction from the WasmFuncRef.
            let internal_function = func_ref;
            self.asm.load_trusted_pointer(
                internal_function,
                func_ref,
                (offset_of!(WasmFuncRef, trusted_internal) as i32).wrapping_sub(HEAP_OBJECT_TAG),
                WASM_INTERNAL_FUNCTION_TRUSTED_POINTER_TAG,
            );
            // Load the implicit argument (WasmTrustedInstanceData or WasmImportData)
            // and target.
            self.asm.load_protected_pointer(
                implicit_arg_reg,
                internal_function,
                offset_of!(WasmInternalFunction, protected_implicit_arg) as i32,
            );
            self.asm.load_code_pointer(
                target_reg,
                internal_function,
                offset_of!(WasmInternalFunction, call_target) as i32,
            );
            // Now the call target is in {target_reg} and the first parameter
            // (WasmTrustedInstanceData or WasmImportData) is in
            // {implicit_arg_reg}.
        } // v8_flags.wasm_inlining
        self.asm.prepare_call(sig.cast(), call_descriptor, target_reg.p(), implicit_arg_reg);
        if matches!(call_jump_mode, CallJumpMode::TailCall) {
            self.asm.prepare_tail_call(
                call_descriptor.parameter_slot_count() as i32,
                call_descriptor.get_stack_parameter_delta(self.descriptor),
            );
            self.asm.tail_call_indirect(call_descriptor, target_reg);
        } else {
            self.source_position_table_builder.add_position(
                self.asm.pc_offset() as usize,
                SourcePosition::new(decoder.position(), SourcePosition::NOT_INLINED),
                true,
                true,
            );
            self.asm.call_indirect(call_descriptor, target_reg);
            let pc_offset = self.asm.pc_offset_for_safepoint();
            self.finish_call(decoder, sig.cast(), call_descriptor, pc_offset);
        }
    }

    #[inline]
    pub unsafe fn load_null_value(&self, null: Register, type_: ValueType) {
        self.asm.load_full_pointer(
            null,
            ROOT_REGISTER,
            if type_.use_wasm_null() {
                IsolateData::root_slot_offset(RootIndex::WasmNull)
            } else {
                IsolateData::root_slot_offset(RootIndex::NullValue)
            },
        );
    }

    /// Stores the null value representation in the passed register.
    /// If pointer compression is active, only the compressed tagged pointer
    /// will be stored. Any operations with this register therefore must
    /// not compare this against 64 bits using quadword instructions.
    #[inline]
    pub unsafe fn load_null_value_for_compare(&self, null: Register, pinned: LiftoffRegList, type_: ValueType) {
        let value: u32 =
            if type_.use_wasm_null() { crate::static_roots::WasmNull } else { crate::static_roots::NullValue };
        self.asm.load_constant(LiftoffRegister::new(null), {
            rt::local!(v = WasmValue::construct_from_u32(value));
            *v
        });
    }

    #[inline]
    pub unsafe fn load_exception_symbol(&self, dst: Register, pinned: LiftoffRegList, root_index: RootIndex) {
        self.asm.load_full_pointer(dst, ROOT_REGISTER, IsolateData::root_slot_offset(root_index));
    }

    #[inline]
    pub unsafe fn maybe_emit_null_check(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        object: Register,
        pinned: LiftoffRegList,
        type_: ValueType,
    ) {
        if V8_FLAGS.wasm_skip_null_checks.to_value() || !type_.is_nullable() {
            return;
        }
        let null = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned);
        self.load_null_value_for_compare(null.gp(), pinned, type_);
        let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapNullDereference);
        self.asm.emit_cond_jump(Condition::EQUAL, trap.label(), ValueKind::RefNull, object, null.gp(), *trap.frozen());
    }

    #[inline]
    pub unsafe fn bounds_check_array(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        implicit_null_check: bool,
        array: LiftoffRegister,
        index: LiftoffRegister,
        pinned: LiftoffRegList,
    ) {
        if V8_FLAGS.wasm_skip_bounds_checks.to_value() {
            return;
        }
        let length = self.asm.get_unused_register_reg_class(RegClass::GpReg, pinned);
        let length_offset = (offset_of!(WasmArray, length) as i32).wrapping_sub(HEAP_OBJECT_TAG);
        let mut trapping_instruction_pc: u32 = 0;
        self.asm.load(
            length,
            array.gp(),
            NO_REG,
            length_offset as usize,
            LoadType::new(LoadTypeValue::I32Load),
            if implicit_null_check { trapping_instruction_pc.p() } else { Ptr::null() },
            false,
            false,
            false,
        );
        if implicit_null_check {
            self.register_trapping_instruction(decoder, trapping_instruction_pc);
        }
        let trap = self.add_out_of_line_trap(decoder, builtin::ThrowWasmTrapArrayOutOfBounds);
        self.asm.emit_cond_jump(
            Condition::UNSIGNED_GREATER_THAN_EQUAL,
            trap.label(),
            ValueKind::I32,
            index.gp(),
            length.gp(),
            *trap.frozen(),
        );
    }

    #[inline]
    pub unsafe fn struct_field_offset(&self, struct_type: Ptr<StructType>, field_index: i32) -> i32 {
        WasmStruct::field_offset(struct_type, field_index).wrapping_sub(HEAP_OBJECT_TAG)
    }

    #[inline]
    pub unsafe fn null_checks_for_struct_op(&self, struct_type: ValueType, field_index: i32) -> pair<bool, bool> {
        let explicit_null_check = struct_type.is_nullable()
            && (matches!(self.null_check_strategy, NullCheckStrategy::Explicit)
                || field_index > MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK);
        let implicit_null_check = struct_type.is_nullable() && !explicit_null_check;
        pair::with_u1(explicit_null_check, implicit_null_check)
    }

    #[inline]
    pub unsafe fn load_object_field(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        dst: LiftoffRegister,
        src: Register,
        offset_reg: Register,
        offset: i32,
        kind: ValueKind,
        is_signed: bool,
        trapping: bool,
        pinned: LiftoffRegList,
    ) {
        let mut trapping_load_pc: u32 = 0;
        if is_reference(kind) {
            self.asm.load_tagged_pointer(
                dst.gp(),
                src,
                offset_reg,
                offset,
                if trapping { trapping_load_pc.p() } else { Ptr::null() },
                false,
            );
        } else {
            // Primitive kind.
            let load_type = LoadType::for_value_kind(kind, is_signed);
            self.asm.load(
                dst,
                src,
                offset_reg,
                offset as usize,
                load_type,
                if trapping { trapping_load_pc.p() } else { Ptr::null() },
                false,
                false,
                false,
            );
        }
        if trapping {
            self.register_trapping_instruction(decoder, trapping_load_pc);
        }
    }

    #[inline]
    pub unsafe fn load_atomic_object_field(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        dst: LiftoffRegister,
        src: Register,
        offset_reg: Register,
        offset: i32,
        kind: ValueKind,
        is_signed: bool,
        trapping: bool,
        memory_order: AtomicMemoryOrder,
        pinned: LiftoffRegList,
    ) {
        let mut trapping_load_pc: u32 = 0;
        if is_reference(kind) {
            self.asm.atomic_load_tagged_pointer(
                dst.gp(),
                src,
                offset_reg,
                offset,
                memory_order,
                if trapping { trapping_load_pc.p() } else { Ptr::null() },
                false,
            );
        } else {
            // Primitive kind.
            let load_type = LoadType::for_value_kind(kind, is_signed);
            // TODO(mliedtke): Can we emit something better if the memory order is
            // acqrel?
            self.asm.atomic_load(
                dst,
                src,
                offset_reg,
                offset as usize,
                load_type,
                trapping_load_pc.p(),
                memory_order,
                pinned,
                false,
            );
        }
        if trapping {
            self.register_trapping_instruction(decoder, trapping_load_pc);
        }
    }

    #[inline]
    pub unsafe fn store_object_field(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        obj: Register,
        offset_reg: Register,
        offset: i32,
        value: LiftoffRegister,
        trapping: bool,
        pinned: LiftoffRegList,
        kind: ValueKind,
        write_barrier: WriteBarrierKind,
    ) {
        let mut trapping_load_pc: u32 = 0;
        if is_reference(kind) {
            self.asm.store_tagged_pointer(
                obj,
                offset_reg,
                offset,
                value.gp(),
                pinned,
                if trapping { trapping_load_pc.p() } else { Ptr::null() },
                write_barrier,
            );
        } else {
            // Primitive kind.
            let store_type = StoreType::for_value_kind(kind);
            self.asm.store(
                obj,
                offset_reg,
                offset as usize,
                value,
                store_type,
                pinned,
                if trapping { trapping_load_pc.p() } else { Ptr::null() },
                false,
                false,
            );
        }
        if trapping {
            self.register_trapping_instruction(decoder, trapping_load_pc);
        }
    }

    #[inline]
    pub unsafe fn store_atomic_object_field(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        obj: Register,
        offset_reg: Register,
        offset: i32,
        value: LiftoffRegister,
        trapping: bool,
        pinned: LiftoffRegList,
        kind: ValueKind,
        memory_order: AtomicMemoryOrder,
    ) {
        let mut trapping_load_pc: u32 = 0;
        if is_reference(kind) {
            self.asm.atomic_store_tagged_pointer(
                obj,
                offset_reg,
                offset,
                value.gp(),
                pinned,
                memory_order,
                trapping_load_pc.p(),
            );
        } else {
            // Primitive kind.
            let store_type = StoreType::for_value_kind(kind);
            self.asm.atomic_store(
                obj,
                offset_reg,
                offset as usize,
                value,
                store_type,
                trapping_load_pc.p(),
                memory_order,
                pinned,
                false,
            );
        }
        if trapping {
            self.register_trapping_instruction(decoder, trapping_load_pc);
        }
    }

    #[inline]
    pub unsafe fn set_default_value(&self, reg: LiftoffRegister, type_: ValueType) {
        rt::dcheck!(type_.base.is_defaultable());
        match type_.kind() {
            ValueKind::I8 | ValueKind::I16 | ValueKind::I32 => {
                self.asm.load_constant(reg, {
                    rt::local!(v = WasmValue::construct_from_i32(0));
                    *v
                });
            }
            ValueKind::I64 => {
                self.asm.load_constant(reg, {
                    rt::local!(v = WasmValue::construct_from_isize(0));
                    *v
                });
            }
            ValueKind::F16 | ValueKind::F32 => {
                self.asm.load_constant(reg, {
                    rt::local!(v = WasmValue::construct_from_f32(0.0f64 as f32));
                    *v
                });
            }
            ValueKind::F64 => {
                self.asm.load_constant(reg, {
                    rt::local!(v = WasmValue::construct_from_f64(0.0));
                    *v
                });
            }
            ValueKind::S128 => {
                rt::dcheck!(CpuFeatures::supports_simd128());
                self.asm.emit_s128_xor(reg, reg, reg);
            }
            ValueKind::RefNull => {
                self.load_null_value(reg.gp(), type_);
            }
            ValueKind::Void | ValueKind::Top | ValueKind::Bottom | ValueKind::Ref => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn maybe_osr(&self) {
        if !matches!(self.for_debugging, ForDebugging::NotForDebugging) {
            self.asm.maybe_osr();
        }
    }

    #[inline]
    pub unsafe fn finish_call(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        sig: Ptr<Signature<ValueKind>>,
        call_descriptor: Ptr<CallDescriptor>,
        pc_offset_after_call: i32,
    ) {
        self.define_safepoint(pc_offset_after_call);
        self.register_debug_side_table_entry(decoder, AssumeSpilling::DidSpill);
        if self.deopt_info_bytecode_offset == Decoder::pc_offset(&*decoder)
            && matches!(self.deopt_location_kind, LocationKindForDeopt::InlinedCall)
        {
            check_3!(V8_FLAGS.wasm_deopt, c"v8_flags.wasm_deopt");
            self.store_frame_description_for_deopt(decoder);
        }
        self.maybe_osr();
        self.emit_landing_pad(decoder, pc_offset_after_call);
        self.asm.finish_call(sig, call_descriptor);
    }

    #[inline]
    pub unsafe fn array_fill_impl(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        pinned: LiftoffRegList,
        obj: LiftoffRegister,
        index: LiftoffRegister,
        value: LiftoffRegister,
        length: LiftoffRegister,
        elem_kind: ValueKind,
        is_shared: SharedFlag,
        write_barrier: WriteBarrierKind,
    ) {
        // initial_offset = WasmArray::header_size(is_shared) + index * elem_size.
        let offset = index;
        if value_kind_size_log2(elem_kind) != 0 {
            self.asm.emit_i32_shli(offset.gp(), index.gp(), value_kind_size_log2(elem_kind));
        }
        self.asm.emit_i32_addi(
            offset.gp(),
            offset.gp(),
            WasmArray::header_size_with_is_shared(is_shared).wrapping_sub(HEAP_OBJECT_TAG),
        );
        // end_offset = initial_offset + length * elem_size.
        let end_offset = length;
        if value_kind_size_log2(elem_kind) != 0 {
            self.asm.emit_i32_shli(end_offset.gp(), length.gp(), value_kind_size_log2(elem_kind));
        }
        self.asm.emit_i32_add(end_offset.gp(), end_offset.gp(), offset.gp());
        let frozen_for_conditional_jumps = FreezeCacheState::new(self.asm.p());
        let mut loop_ = Label::new();
        let mut done = Label::new();
        self.asm.bind(loop_.p());
        self.asm.emit_cond_jump(
            Condition::UNSIGNED_GREATER_THAN_EQUAL,
            done.p(),
            ValueKind::I32,
            offset.gp(),
            end_offset.gp(),
            frozen_for_conditional_jumps,
        );
        self.store_object_field(decoder, obj.gp(), offset.gp(), 0, value, false, pinned, elem_kind, write_barrier);
        self.asm.emit_i32_addi(offset.gp(), offset.gp(), value_kind_size(elem_kind));
        self.asm.emit_jump(loop_.p());
        self.asm.bind(done.p());
    }

    #[inline]
    pub unsafe fn register_trapping_instruction(
        &self,
        decoder: Ptr<WasmFullDecoderLiftoffCompiler>,
        trapping_instruction_pc: u32,
    ) {
        self.trapping_instructions
            .emplace_back(Ptr::to(&mut TrappingInstructionData { instr_offset: trapping_instruction_pc }));
        self.source_position_table_builder.add_position(
            trapping_instruction_pc as usize,
            SourcePosition::new(decoder.position(), SourcePosition::NOT_INLINED),
            true,
            true,
        );
        // The trap handler fakes a call from fault_address + 1, so the GC and
        // debugger will look up the safepoint, stack frame, and scope at
        // trapping_instruction_pc + 1.
        if !matches!(self.for_debugging, ForDebugging::NotForDebugging) {
            self.define_safepoint_with_callee_saved_registers(
                (trapping_instruction_pc as i32)
                    .wrapping_add(WasmFrameConstants::TRAPPING_INSTRUCTION_RETURN_ADDRESS_OFFSET),
            );
        }
        if !self.debug_sidetable_builder.is_null() {
            rt::temp!(t, UniqueArray<EntryValue>);
            self.debug_sidetable_builder.new_entry(
                (trapping_instruction_pc as i32)
                    .wrapping_add(WasmFrameConstants::TRAPPING_INSTRUCTION_RETURN_ADDRESS_OFFSET),
                Vector::from_span(
                    ({
                        self.get_current_debug_side_table_entries(t.p(), decoder, AssumeSpilling::AllowRegisters);
                        t.live()
                    })
                    .as_span(),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn next_feedback_vector_slot(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) -> i32 {
        // A constant `int` is sufficient for the vector slot index.
        // The number of call instructions (and hence feedback vector slots) is
        // capped by the number of instructions, which is capped by the maximum
        // function body size.
        const {
            assert!(
                (V8_MAX_WASM_FUNCTION_SIZE * FeedbackConstants::SLOTS_PER_INSTRUCTION as usize
                    + FeedbackConstants::HEADER_SLOTS as usize)
                    < i32::MAX as usize
            )
        };
        if self.enable_compilation_hints_infrastructure() {
            let _mutex = rt::scoped(MutexGuard::new(decoder.module.compilation_hints_mutex.p()));
            decoder
                .module
                .feedback_slots_to_wire_byte_offsets
                .index(Ptr::to(&mut (self.func_index as u32)))
                .push_back_move(decoder.pc_relative_offset());
        }
        (self.encountered_call_instructions.size() as i32)
            .wrapping_mul(FeedbackConstants::SLOTS_PER_INSTRUCTION)
            .wrapping_add(FeedbackConstants::HEADER_SLOTS)
    }

    #[inline]
    pub unsafe fn has_outstanding_op(&self) -> bool { self.outstanding_op != Self::NO_OUTSTANDING_OP }

    #[inline]
    pub unsafe fn test_and_reset_outstanding_op(&self, opcode: WasmOpcode) -> bool {
        rt::dcheck!(Self::NO_OUTSTANDING_OP != opcode);
        if self.outstanding_op != opcode {
            return false;
        }
        self.m().outstanding_op = Self::NO_OUTSTANDING_OP;
        true
    }

    #[inline]
    pub unsafe fn trace_cache_state(&self, decoder: Ptr<WasmFullDecoderLiftoffCompiler>) {
        if !FlagValues::TRACE_LIFTOFF.to_value() {
            return;
        }
        rt::object!(os = StdoutStream::construct());
        let mut control_depth = decoder.control_depth().wrapping_sub(1) as i32;
        while control_depth >= -1 {
            let cache_state: Ptr<CacheState> = if control_depth == -1 {
                self.asm.cache_state()
            } else {
                decoder.control_at(control_depth as u32).label_state.p()
            };
            print_liftoff_var_state(os.cast(), Ptr::to(&mut print_collection(cache_state.stack_state.p())));
            if control_depth != -1 {
                printf(c"; ".p(), rt::va!());
            }
            control_depth -= 1;
        }
        print_str(os.cast(), c"\n".p());
    }

    #[inline]
    pub unsafe fn define_safepoint(&self, pc_offset: i32) {
        rt::object!(
            SafepointTableBuilderSafepoint,
            safepoint = self.safepoint_table_builder.define_safepoint(self.asm.p().cast(), pc_offset)
        );
        self.asm.cache_state_mut().define_safepoint(safepoint);
    }

    #[inline]
    pub unsafe fn define_safepoint_with_callee_saved_registers(&self, pc_offset: i32) {
        rt::object!(
            SafepointTableBuilderSafepoint,
            safepoint = self.safepoint_table_builder.define_safepoint(self.asm.p().cast(), pc_offset)
        );
        self.asm.cache_state_mut().define_safepoint_with_callee_saved_registers(safepoint);
    }

    /// Return a register holding the instance, populating the "cached instance"
    /// register if possible. If no free register is available, the cache is not
    /// set and we use {fallback} instead. This can be freely overwritten by the
    /// caller then.
    #[inline(always)]
    pub unsafe fn load_instance_into_register(&self, pinned: LiftoffRegList, fallback: Register) -> Register {
        let mut instance = self.asm.cache_state_mut().cached_instance_data;
        if instance.eq(NO_REG.base) {
            instance = self.load_instance_into_register_slow(pinned, fallback);
        }
        instance
    }

    #[inline(never)]
    pub unsafe fn load_instance_into_register_slow(&self, pinned: LiftoffRegList, fallback: Register) -> Register {
        // DCHECK_EQ(no_reg, __ cache_state()->cached_instance_data);
        let mut instance = self
            .asm
            .cache_state_mut()
            .try_set_cached_instance_register(pinned.bitor(LiftoffRegList::with_regs(fallback)));
        if instance.eq(NO_REG.base) {
            instance = fallback;
        }
        self.asm.load_instance_data_from_frame(instance);
        instance
    }

    #[inline]
    pub unsafe fn enable_compilation_hints_infrastructure(&self) -> bool {
        V8_FLAGS.wasm_generate_compilation_hints.to_value() || V8_FLAGS.trace_wasm_generate_compilation_hints.to_value()
    }

    pub const NO_OUTSTANDING_OP: WasmOpcode = EXPR_UNREACHABLE;

    pub const UNCONDITIONALLY_SUPPORTED: EnumSet<ValueKind> =
        EnumSet::<ValueKind, i32> { bits: 1758, _of: PhantomData };
}

pub unsafe fn new_liftoff_assembler_buffer(
    func_body_size: i32,
) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
    let code_size_estimate = WasmCodeManager::estimate_liftoff_code_size(func_body_size);
    // Allocate the initial buffer a bit bigger to avoid reallocation during code
    // generation. Overflows when casting to int are fine, as we will allocate at
    // least {AssemblerBase::MINIMAL_BUFFER_SIZE} anyway, so in the worst case we
    // have to grow more often.
    let initial_buffer_size = (128 + code_size_estimate.wrapping_mul(4) / 3) as i32;
    new_assembler_buffer(initial_buffer_size)
}

pub unsafe fn execute_liftoff_compilation(
    ret: Ptr<WasmCompilationResult>,
    mut env: Ptr<CompilationEnv>,
    func_body: Ptr<FunctionBody>,
    compiler_options: Ptr<LiftoffOptions>,
) {
    let mut start_time = TimeTicks::new();
    if V8_FLAGS.trace_wasm_compilation_times.to_value() {
        start_time = TimeTicks::now();
    }
    let func_body_size = rt::ptr_diff(func_body.end, func_body.start) as i32;
    rt::object!(zone = Zone::construct(get_wasm_engine().allocator(), c"LiftoffCompilationZone".p()));
    let mut call_descriptor = get_wasm_call_descriptor(zone, func_body.sig, WasmCallKind::WasmFunction, false);
    rt::scoped!(unique_ptr<DebugSideTableBuilder, default_delete<DebugSideTableBuilder>>, debug_sidetable_builder = unique_ptr::<DebugSideTableBuilder, default_delete<DebugSideTableBuilder>>::new());
    if !compiler_options.debug_sidetable.is_null() {
        debug_sidetable_builder
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_debug_side_table_builder()).0));
    }
    rt::dcheck!(
        compiler_options.max_steps.is_null() || matches!(compiler_options.for_debugging, ForDebugging::ForDebugging)
    );
    let mut unused_detected_features = WasmDetectedFeatures::new();
    let mut function_coverage_data: Ptr<WasmFunctionCoverageData> = Ptr::null();
    if V8_FLAGS.wasm_code_coverage.to_value() {
        // DCHECK_NOT_NULL(env->module_coverage_data);
        let declared_function_index =
            compiler_options.func_index.wrapping_sub(env.module.num_imported_functions as i32);
        function_coverage_data = env.module_coverage_data.get_function_coverage_data(declared_function_index as usize);
        if function_coverage_data.is_null() {
            // There can be a race here, if another thread finds that
            // get_function_coverage_data() returns nullptr, but in that case we would
            // just waste some time calling compute_basic_blocks().
            let basic_block_calculator =
                BasicBlockCalculator::new(zone, Vector::with_data(func_body.start, func_body_size as usize));
            basic_block_calculator.compute_basic_blocks();
            function_coverage_data = env
                .module_coverage_data
                .install_coverage_data(declared_function_index, basic_block_calculator.get_code_ranges());
        }
    }
    rt::object!(
        decoder = WasmFullDecoderLiftoffCompiler::construct(
            zone,
            env.module,
            env.enabled_features,
            if !compiler_options.detected_features.is_null() {
                compiler_options.detected_features
            } else {
                unused_detected_features.p()
            },
            func_body,
            call_descriptor.p(),
            env.p(),
            Ptr::to(&mut { zone }),
            Ptr::to(&mut rt::scoped(new_liftoff_assembler_buffer(func_body_size)).0),
            Ptr::to(&mut debug_sidetable_builder.get()),
            compiler_options,
            function_coverage_data.p()
        )
    );
    decoder.decode();
    let compiler = decoder.interface();
    if Decoder::failed(&*decoder) {
        compiler.on_first_error(decoder);
    }
    // Statically check that the "liftoff_bailout_reasons" histogram configuration
    // matches what we expect according to NumBailoutReasons.
    // Register the bailout reason (can also be {NoReason}).
    compiler_options.counter_updates.add_sample(
        rt::MemberFn::new(Counters::liftoff_bailout_reasons_plain as unsafe fn(*mut Counters) -> *mut Histogram),
        compiler.bailout_reason() as i32,
    );
    if compiler.did_bailout() {
        ret.construct();
        let _result = rt::guard(ret);
        ret.m().bailout_reason = compiler.bailout_reason();
        core::mem::forget(_result);
        return;
    }
    ret.construct();
    let _result = rt::guard(ret);
    compiler.get_code(ret.code_desc.p());
    ret.instr_buffer.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(compiler.release_buffer()).0));
    {
        rt::object!(UniqueArray<u8>, t = compiler.get_source_position_table());
        ret.source_positions.assign(t);
    }
    {
        rt::object!(UniqueArray<u8>, t = compiler.get_trapping_instructions_data());
        ret.trapping_instructions_data.assign(t);
    }
    ret.m().frame_slot_count = compiler.get_total_frame_slot_count_for_gc();
    ret.m().ool_spill_count = compiler.ool_spill_count();
    let lowered_call_desc = get_lowered_call_descriptor(zone, call_descriptor);
    ret.m().tagged_parameter_slots = lowered_call_desc.get_tagged_parameter_slots();
    ret.m().func_index = compiler_options.func_index;
    ret.m().result_tier = ExecutionTier::Liftoff;
    ret.m().for_debugging = compiler_options.for_debugging;
    ret.m().frame_has_feedback_slot = V8_FLAGS.wasm_inlining.to_value();
    ret.liftoff_frame_descriptions
        .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(compiler.release_frame_descriptions()).0));
    let debug_sidetable = compiler_options.debug_sidetable;
    if !debug_sidetable.is_null() {
        debug_sidetable
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(debug_sidetable_builder.generate_debug_side_table()).0));
    }
    if V8_FLAGS.trace_wasm_compilation_times.to_value() {
        let time = TimeTicks::now().sub(start_time);
        let codesize = ret.code_desc.body_size();
        rt::object!(t = StdoutStream::construct());
        shl_2(
            shl::<_, 11>(
                shl_2(
                    shl::<_, 18>(
                        shl_2(
                            shl::<_, 10>(
                                shl_2(
                                    shl::<_, 22>(
                                        shl_2(
                                            shl::<_, 2>(
                                                shl_2::<_, Ptr<rt::c_void>>(
                                                    shl::<_, 19>(t, Ptr::new(rt::literal(b"Compiled function \0"))),
                                                    env.module.cast(),
                                                ),
                                                Ptr::new(rt::literal(b"#\0")),
                                            ),
                                            compiler_options.func_index,
                                        ),
                                        Ptr::new(rt::literal(b" using Liftoff, took \0")),
                                    ),
                                    time.in_microseconds(),
                                ),
                                c" μs and ".p().cast(),
                            ),
                            zone.allocation_size(),
                        ),
                        Ptr::new(rt::literal(b" bytes; bodysize \0")),
                    ),
                    func_body_size,
                ),
                Ptr::new(rt::literal(b" codesize \0")),
            ),
            codesize,
        )
        .cast::<ostream>()
        .shl(Some(endl_plain));
    }
    // DCHECK(result.succeeded());
    core::mem::forget(_result);
}

pub unsafe fn generate_liftoff_debug_side_table(
    code: Ptr<WasmCode>,
) -> unique_ptr<DebugSideTable, default_delete<DebugSideTable>> {
    let native_module = code.native_module();
    let function = native_module.module().functions.index(code.index() as usize);
    let wire_bytes = ModuleWireBytes::new(native_module.wire_bytes());
    let function_bytes = wire_bytes.get_function_bytes(function);
    rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
    let func_body = FunctionBody::new(function.sig, 0, function_bytes.begin(), function_bytes.end());
    rt::object!(zone = Zone::construct(get_wasm_engine().allocator(), c"LiftoffDebugSideTableZone".p()));
    let mut call_descriptor = get_wasm_call_descriptor(zone, function.sig, WasmCallKind::WasmFunction, false);
    rt::object!(debug_sidetable_builder = DebugSideTableBuilder::construct());
    let mut detected = WasmDetectedFeatures::new();
    rt::dcheck!(
        matches!(code.for_debugging(), ForDebugging::ForDebugging)
            || matches!(code.for_debugging(), ForDebugging::ForStepping)
    );
    let breakpoints: Vector<i32> = if matches!(code.for_debugging(), ForDebugging::ForStepping) {
        array_vector::<i32, 1>(STEPPING_BREAKPOINTS.p())
    } else {
        Vector::<i32>::new()
    };
    let mut coverage_data: Ptr<WasmFunctionCoverageData> = Ptr::null();
    if V8_FLAGS.wasm_code_coverage.to_value() {
        // DCHECK_NOT_NULL(env.module_coverage_data);
        let declared_function_index = code.index().wrapping_sub(native_module.module().num_imported_functions as i32);
        coverage_data = env.module_coverage_data.get_function_coverage_data(declared_function_index as usize);
        rt::dcheck!(!coverage_data.is_null());
    }
    rt::object!(
        decoder = WasmFullDecoderLiftoffCompiler::construct(
            zone,
            native_module.module(),
            env.enabled_features,
            detected.p(),
            func_body.p(),
            call_descriptor.p(),
            Ptr::to(&mut env.p()),
            Ptr::to(&mut { zone }),
            Ptr::to(&mut rt::scoped(new_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE)).0),
            Ptr::to(&mut { debug_sidetable_builder }),
            Ptr::to(&mut LiftoffOptions {
                func_index: code.index(),
                for_debugging: code.for_debugging(),
                counter_updates: Ptr::null(),
                detected_features: Ptr::null(),
                breakpoints,
                dead_breakpoints: Vector::new(),
                debug_sidetable: Ptr::null(),
                max_steps: Ptr::null(),
                deopt_info_bytecode_offset: u32::MAX,
                deopt_location_kind: LocationKindForDeopt::None
            }),
            coverage_data.p()
        )
    );
    decoder.decode();
    rt::dcheck!(Decoder::ok(&*decoder));
    // DCHECK(!decoder.interface().did_bailout());
    debug_sidetable_builder.generate_debug_side_table()
}

pub static STEPPING_BREAKPOINTS: rt::Const<[i32; 1]> = rt::Const::new(rt::zeroed());
