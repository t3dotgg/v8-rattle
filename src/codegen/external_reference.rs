// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/external-reference.cc, src/codegen/external-reference.h

use crate::include::cppgc::allocation::{AdditionalBytes, make_garbage_collected_with_additional_bytes};
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_internal::{FAST_API_EXTERNAL_TYPE_TAG, NULL_ADDRESS};
use crate::include::v8_maybe::New;
use crate::include::v8_primitive::Boolean;
use crate::include::v8_value::Value;
use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::stdio::printf_plain;
use crate::lib::string::memchr_mut;
use crate::src::api::api::ApiFunction;
use crate::src::base::atomicops;
use crate::src::base::abort_mode::{AbortMode, G_ABORT_MODE};
use crate::src::base::bits::{count_trailing_zeros, signed_mul_high64};
use crate::src::base::hashing::{HashValueWithId, hash};
use crate::src::base::ieee754::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, exp, expm1, log, log10, log1p, log2, sin, sinh, tan,
    tanh,
};
use crate::src::base::logging::{check, check_not_null, unreachable};
use crate::src::base::macros::bit_cast;
use crate::src::base::platform::platform::OS;
use crate::src::builtins::builtins_string_gen::SearchStringRaw;
use crate::src::codegen::assembler::{CPU_FEATURES_SUPPORTED, SUPPORTS_CETSS, SUPPORTS_SIMD_128};
use crate::src::codegen::bailout_reason::{AbortReason, get_abort_reason, is_valid_abort_reason};
use crate::src::common::globals::{BinaryOperationFeedback, CallApiCallbackMode, CompareOperationFeedback, HOLE_NAN_INT64};
use crate::src::compiler::operator::OpShl;
use crate::src::compiler::turboshaft::operations::EqWithLhs;
use crate::src::copies::base::bits::{count_population_u32, count_population_usize, count_trailing_zeros_u32};
use crate::src::copies::lib::atomic::{
    atomic_compare_exchange_strong, atomic_exchange, atomic_fetch_add, atomic_fetch_and, atomic_fetch_or,
    atomic_fetch_sub, atomic_fetch_xor, atomic_load, atomic_store,
};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::futex_emulation::FutexEmulation;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::{IsolateFieldId, NUM_ISOLATE_FIELD_IDS};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::stack_guard::InterruptLevel;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::ic::stub_cache::SCTableReference;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::logging::counters::StatsCounter;
use crate::src::logging::tracing_flags::RUNTIME_STATS;
use crate::src::numbers::conversions::double_to_float16;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::numbers::ieee754::pow;
use crate::src::numbers::math_random::MathRandom;
use crate::src::objects::bigint::{
    mutable_bigint_absolute_add_and_canonicalize, mutable_bigint_absolute_div_and_canonicalize,
    mutable_bigint_absolute_mod_and_canonicalize, mutable_bigint_absolute_mul_and_canonicalize,
    mutable_bigint_absolute_sub_and_canonicalize, mutable_bigint_bitwise_and_neg_neg_and_canonicalize,
    mutable_bigint_bitwise_and_pos_neg_and_canonicalize, mutable_bigint_bitwise_and_pos_pos_and_canonicalize,
    mutable_bigint_bitwise_or_neg_neg_and_canonicalize, mutable_bigint_bitwise_or_pos_neg_and_canonicalize,
    mutable_bigint_bitwise_or_pos_pos_and_canonicalize, mutable_bigint_bitwise_xor_neg_neg_and_canonicalize,
    mutable_bigint_bitwise_xor_pos_neg_and_canonicalize, mutable_bigint_bitwise_xor_pos_pos_and_canonicalize,
    mutable_bigint_left_shift_and_canonicalize, mutable_bigint_right_shift_and_canonicalize, right_shift_result_length,
};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, sbx_cast, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::elements::{
    copy_fast_number_js_array_elements_to_typed_array, copy_typed_array_elements_slice,
    copy_typed_array_elements_to_typed_array,
};
use crate::src::objects::elements_kind::{
    typed_array_and_rab_gsab_typed_array_elements_kind_shifts, typed_array_and_rab_gsab_typed_array_elements_kind_sizes,
};
use crate::src::objects::heap_object::{is_external_one_byte_string, is_external_two_byte_string};
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_objects::{JSDate, JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::object_type::check_object_type;
use crate::src::objects::objects::{CastTraitsBytecodeArray, CastTraitsCode, Object};
use crate::src::objects::ordered_hash_table::OrderedHashMap;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::simd::{array_index_of_includes_double, array_index_of_includes_smi_or_object};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ExternalOneByteString, ExternalTwoByteString, String};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::regexp::experimental::experimental::ExperimentalRegExp;
use crate::src::regexp::regexp::{RegExp, ResultsCache};
use crate::src::regexp::regexp_interpreter::IrregexpInterpreter;
use crate::src::regexp::regexp_macro_assembler::{NativeRegExpMacroAssembler, RegExpMacroAssembler};
use crate::src::regexp::regexp_result_vector::ResultVector;
use crate::src::regexp::x64::regexp_macro_assembler_x64::RegExpMacroAssemblerX64;
use crate::src::runtime::runtime::{FunctionId, Runtime, RuntimeFunction};
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::sandbox::testing::SandboxTesting;
use crate::src::strings::string_search::{
    search_string_raw_plain_u16_u16, search_string_raw_plain_u16_u8, search_string_raw_plain_u8_u16,
    search_string_raw_plain_u8_u8,
};
use crate::src::strings::unicode::Utf16;
use crate::src::utils::utils::{compute_seeded_hash, modulo};
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_code_pointer_table::get_process_wide_wasm_code_pointer_table;
use crate::src::wasm::wasm_external_refs::{
    array_copy_wrapper, array_fill_wrapper, cont_bind_plain, data_drop_wrapper, f16x8_abs_wrapper, f16x8_add_wrapper,
    f16x8_ceil_wrapper, f16x8_demote_f32x4_zero_wrapper, f16x8_demote_f64x2_zero_wrapper, f16x8_div_wrapper,
    f16x8_eq_wrapper, f16x8_floor_wrapper, f16x8_le_wrapper, f16x8_lt_wrapper, f16x8_max_wrapper, f16x8_min_wrapper,
    f16x8_mul_wrapper, f16x8_ne_wrapper, f16x8_nearest_int_wrapper, f16x8_neg_wrapper, f16x8_pmax_wrapper,
    f16x8_pmin_wrapper, f16x8_qfma_wrapper, f16x8_qfms_wrapper, f16x8_sconvert_i16x8_wrapper, f16x8_sqrt_wrapper,
    f16x8_sub_wrapper, f16x8_trunc_wrapper, f16x8_uconvert_i16x8_wrapper, f32_ceil_wrapper, f32_floor_wrapper,
    f32_nearest_int_wrapper, f32_trunc_wrapper, f32x4_ceil_wrapper, f32x4_floor_wrapper, f32x4_nearest_int_wrapper,
    f32x4_promote_low_f16x8_wrapper, f32x4_trunc_wrapper, f64_ceil_wrapper, f64_floor_wrapper, f64_nearest_int_wrapper,
    f64_trunc_wrapper, f64x2_ceil_wrapper, f64x2_floor_wrapper, f64x2_nearest_int_wrapper, f64x2_trunc_wrapper,
    flat_string_to_f64, float16_to_float32_wrapper, float32_to_float16_wrapper, float32_to_int64_sat_wrapper,
    float32_to_int64_wrapper, float32_to_uint64_sat_wrapper, float32_to_uint64_wrapper, float64_pow_wrapper,
    float64_to_int64_sat_wrapper, float64_to_int64_wrapper, float64_to_uint64_sat_wrapper, float64_to_uint64_wrapper,
    grow_stack_plain, i16x8_sconvert_f16x8_wrapper, i16x8_uconvert_f16x8_wrapper, int64_to_float32_wrapper,
    int64_to_float64_wrapper, memory_copy_wrapper, memory_fill_wrapper, memory_init_wrapper, resume_jspi_stack_plain,
    resume_wasmfx_stack_plain, retire_stack_plain, return_jspi_stack_plain, return_wasmfx_stack_plain,
    shrink_stack_plain, start_stack_plain, suspend_stack_plain, suspend_wasmfx_stack_plain,
    suspender_has_js_frames_plain, switch_from_the_central_stack_for_js_plain, switch_from_the_central_stack_plain,
    switch_to_the_central_stack_for_js_plain, switch_to_the_central_stack_plain, switch_wasmfx_stack_plain,
    uint64_to_float32_wrapper, uint64_to_float64_wrapper, wasm_int128_add_wrapper, wasm_int128_sub_wrapper,
    wasm_int64_mul_wide_s_wrapper, wasm_int64_mul_wide_u_wrapper, wasmfx_set_wasm_code_plain, word32_rol_wrapper,
    word32_ror_wrapper, word64_rol_wrapper, word64_ror_wrapper,
};
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::src::api::api::{
    invoke_accessor_getter_callback_plain, invoke_function_callback_generic_plain,
    invoke_function_callback_optimized_plain, invoke_named_interceptor_getter_callback_plain,
    invoke_named_interceptor_setter_callback_plain,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_js::{
    web_assembly_compile_plain, web_assembly_exception_get_arg_plain, web_assembly_exception_get_stack_plain,
    web_assembly_exception_is_plain, web_assembly_global_get_value_plain, web_assembly_global_set_value_plain,
    web_assembly_global_value_of_plain, web_assembly_instance_get_exports_plain, web_assembly_instantiate_plain,
    web_assembly_memory_get_buffer_plain, web_assembly_memory_grow_plain, web_assembly_memory_map_descriptor_map_plain,
    web_assembly_memory_map_descriptor_plain, web_assembly_memory_map_descriptor_unmap_plain,
    web_assembly_memory_to_fixed_length_buffer_plain, web_assembly_memory_to_resizable_buffer_plain,
    web_assembly_module_custom_sections_plain, web_assembly_module_exports_plain, web_assembly_module_imports_plain,
    web_assembly_table_get_length_plain, web_assembly_table_get_plain, web_assembly_table_grow_plain,
    web_assembly_table_set_plain, web_assembly_validate_plain,
};

/// An ExternalReference represents a C++ address used in the generated
/// code. All references to C++ functions and variables must be encapsulated
/// in an ExternalReference instance. This is done in order to track the
/// origin of all external references in the code so that they can be bound
/// to the correct addresses when deserializing a heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReference {
    pub raw: usize,
}

/// Used in the simulator to support different native api calls.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExternalReferenceType {
    /// Builtin call.
    /// Address f(v8::internal::Arguments).
    /// default
    BUILTIN_CALL,
    /// Builtin call returning object pair.
    /// ObjectPair f(v8::internal::Arguments).
    BUILTIN_CALL_PAIR,
    // TODO(mslekova): Once FAST_C_CALL is supported in the simulator,
    // the following four specific types and their special handling
    // can be removed, as the generic call supports them.
    /// Builtin that takes float arguments and returns an int.
    /// int f(double, double).
    BUILTIN_COMPARE_CALL,
    /// Builtin call that returns floating point.
    /// double f(double, double).
    BUILTIN_FP_FP_CALL,
    /// Builtin call that returns floating point.
    /// double f(double).
    BUILTIN_FP_CALL,
    /// Builtin call that returns floating point.
    /// double f(double, int).
    BUILTIN_FP_INT_CALL,
    /// Builtin call that returns floating point.
    /// double f(Address tagged_ptr).
    BUILTIN_FP_POINTER_CALL,
    /// Builtin call that takes a double and returns an int.
    /// int f(double).
    BUILTIN_INT_FP_CALL,
    /// Direct call to API function callback.
    /// void f(v8::FunctionCallbackInfo&)
    DIRECT_API_CALL,
    /// Direct call to accessor getter callback.
    /// void f(Local<Name>, PropertyCallbackInfo&)
    /// v8::Intercepted f(Local<Name>, PropertyCallbackInfo&)
    DIRECT_GETTER_CALL,
    /// Direct call to accessor setter callback.
    /// void f(Local<Name>, Local<Value>, PropertyCallbackInfo&)
    /// v8::Intercepted f(Local<Name>, Local<Value>, PropertyCallbackInfo&)
    DIRECT_SETTER_CALL,
    /// C call, either representing a fast API call or used in tests.
    /// Can have arbitrary signature from the types supported by the fast API.
    FAST_C_CALL,
}

impl ExternalReference {
    pub const EXTERNAL_REFERENCE_COUNT_ISOLATE_INDEPENDENT: i32 = 299;

    pub const EXTERNAL_REFERENCE_COUNT_ISOLATE_DEPENDENT: i32 = 29;

    #[inline]
    pub unsafe fn new() -> Self { Self { raw: NULL_ADDRESS } }

    #[inline]
    pub unsafe fn create(id: IsolateFieldId) -> Self { Self::with_id(id) }

    #[inline]
    pub unsafe fn from_raw_address(address: usize) -> Self {
        // Use unchecked constructor.
        Self::with_address_and_ptrrtcvoid(address, Ptr::null())
    }

    #[inline]
    pub unsafe fn is_isolate_field_id(self) -> bool { Self::is_isolate_field_id_with_value(self.raw) }

    #[inline]
    pub unsafe fn get_isolate_field_id(self) -> IsolateFieldId {
        rt::dcheck!(self.is_isolate_field_id());
        let field_id = IsolateFieldId::from_raw(self.raw.wrapping_sub(Self::FIRST_ISOLATE_FIELD_ID_VALUE) as u8);
        field_id
    }

    #[inline]
    pub unsafe fn raw(self) -> usize { self.raw }

    /// Returns the machine code behind a function pointer or a redirection
    /// trampoline: the symbol table has the function's name for that address.
    /// Returns the same address where a function pointer is one of code.
    pub unsafe fn entrypoint_of(function: usize) -> usize { rt::code_of(function) }

    /// IsolateFieldId's are encoded as `id + FIRST_ISOLATE_FIELD_ID_VALUE` in order
    /// to avoid clash between first IsolateFieldId and NULL_ADDRESS.
    pub const FIRST_ISOLATE_FIELD_ID_VALUE: usize = 1;

    #[inline]
    pub unsafe fn is_isolate_field_id_with_value(value: usize) -> bool {
        value >= Self::FIRST_ISOLATE_FIELD_ID_VALUE
            && value < Self::FIRST_ISOLATE_FIELD_ID_VALUE + NUM_ISOLATE_FIELD_IDS as usize
    }

    #[inline]
    pub unsafe fn with_address(address: usize) -> Self {
        let this = Self { raw: address };
        check!(!this.is_isolate_field_id(), c"!IsIsolateFieldId()");
        this
    }

    #[inline]
    pub unsafe fn with_address_void(address: Ptr<rt::c_void>) -> Self {
        let this = Self { raw: address.raw() as usize };
        check!(!this.is_isolate_field_id(), c"!IsIsolateFieldId()");
        this
    }

    /// This is an unchecked constructor, used only in from_raw_address.
    #[inline]
    pub unsafe fn with_address_and_ptrrtcvoid(address: usize, p2: Ptr<rt::c_void>) -> Self { Self { raw: address } }

    #[inline]
    pub unsafe fn with_id(id: IsolateFieldId) -> Self { Self { raw: id as usize + Self::FIRST_ISOLATE_FIELD_ID_VALUE } }
}

rt::forward!(ExternalReference as New: new() -> Self = Self::new);

// -----------------------------------------------------------------------------
// Common double constants.

pub const DOUBLE_MIN_INT_CONSTANT: f64 = -2147483648.0;

pub static DOUBLE_MIN_INT_CONSTANT_STATIC: rt::Const<f64> = rt::Const::new(DOUBLE_MIN_INT_CONSTANT);

pub const DOUBLE_ONE_HALF_CONSTANT: f64 = 0.5;

pub static DOUBLE_ONE_HALF_CONSTANT_STATIC: rt::Const<f64> = rt::Const::new(DOUBLE_ONE_HALF_CONSTANT);

pub const DOUBLE_THE_HOLE_NAN_CONSTANT: usize = HOLE_NAN_INT64;

pub static DOUBLE_THE_HOLE_NAN_CONSTANT_STATIC: rt::Const<usize> = rt::Const::new(DOUBLE_THE_HOLE_NAN_CONSTANT);

pub const DOUBLE_UINT32_BIAS_CONSTANT: f64 = 4294967296.0;

pub static DOUBLE_UINT32_BIAS_CONSTANT_STATIC: rt::Const<f64> = rt::Const::new(DOUBLE_UINT32_BIAS_CONSTANT);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct {
    pub a: u16,
    pub b: u16,
    pub c: u16,
    pub d: u16,
    pub e: u16,
    pub f: u16,
    pub g: u16,
    pub h: u16,
}

pub const FP16_ABSOLUTE_CONSTANT: Struct =
    Struct { a: 0x7FFF, b: 0x7FFF, c: 0x7FFF, d: 0x7FFF, e: 0x7FFF, f: 0x7FFF, g: 0x7FFF, h: 0x7FFF };

pub static FP16_ABSOLUTE_CONSTANT_STATIC: rt::Const<Struct> = rt::Const::new(FP16_ABSOLUTE_CONSTANT);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_2 {
    pub a: u16,
    pub b: u16,
    pub c: u16,
    pub d: u16,
    pub e: u16,
    pub f: u16,
    pub g: u16,
    pub h: u16,
}

pub const FP16_NEGATE_CONSTANT: Struct_2 =
    Struct_2 { a: 0x8000, b: 0x8000, c: 0x8000, d: 0x8000, e: 0x8000, f: 0x8000, g: 0x8000, h: 0x8000 };

pub static FP16_NEGATE_CONSTANT_STATIC: rt::Const<Struct_2> = rt::Const::new(FP16_NEGATE_CONSTANT);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_3 {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

pub const FLOAT_ABSOLUTE_CONSTANT: Struct_3 = Struct_3 { a: 0x7FFFFFFF, b: 0x7FFFFFFF, c: 0x7FFFFFFF, d: 0x7FFFFFFF };

pub static FLOAT_ABSOLUTE_CONSTANT_STATIC: rt::Const<Struct_3> = rt::Const::new(FLOAT_ABSOLUTE_CONSTANT);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_4 {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

pub const FLOAT_NEGATE_CONSTANT: Struct_4 = Struct_4 { a: 0x80000000, b: 0x80000000, c: 0x80000000, d: 0x80000000 };

pub static FLOAT_NEGATE_CONSTANT_STATIC: rt::Const<Struct_4> = rt::Const::new(FLOAT_NEGATE_CONSTANT);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_5 {
    pub a: usize,
    pub b: usize,
}

pub const DOUBLE_ABSOLUTE_CONSTANT: Struct_5 = Struct_5 { a: 0x7FFFFFFFFFFFFFFF, b: 0x7FFFFFFFFFFFFFFF };

pub static DOUBLE_ABSOLUTE_CONSTANT_STATIC: rt::Const<Struct_5> = rt::Const::new(DOUBLE_ABSOLUTE_CONSTANT);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_6 {
    pub a: usize,
    pub b: usize,
}

pub const DOUBLE_NEGATE_CONSTANT: Struct_6 = Struct_6 { a: 0x8000000000000000, b: 0x8000000000000000 };

pub static DOUBLE_NEGATE_CONSTANT_STATIC: rt::Const<Struct_6> = rt::Const::new(DOUBLE_NEGATE_CONSTANT);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_7 {
    pub a: usize,
    pub b: usize,
}

pub const WASM_I8X16_SWIZZLE_MASK: Struct_7 = Struct_7 { a: 0x70707070_70707070, b: 0x70707070_70707070 };

pub static WASM_I8X16_SWIZZLE_MASK_STATIC: rt::Const<Struct_7> = rt::Const::new(WASM_I8X16_SWIZZLE_MASK);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_8 {
    pub a: usize,
    pub b: usize,
}

pub const WASM_I8X16_POPCNT_MASK: Struct_8 = Struct_8 { a: 0x03020201_02010100, b: 0x04030302_03020201 };

pub static WASM_I8X16_POPCNT_MASK_STATIC: rt::Const<Struct_8> = rt::Const::new(WASM_I8X16_POPCNT_MASK);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_9 {
    pub a: usize,
    pub b: usize,
}

pub const WASM_I8X16_SPLAT_0X01: Struct_9 = Struct_9 { a: 0x01010101_01010101, b: 0x01010101_01010101 };

pub static WASM_I8X16_SPLAT_0X01_STATIC: rt::Const<Struct_9> = rt::Const::new(WASM_I8X16_SPLAT_0X01);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_10 {
    pub a: usize,
    pub b: usize,
}

pub const WASM_I8X16_SPLAT_0X0F: Struct_10 = Struct_10 { a: 0x0F0F0F0F_0F0F0F0F, b: 0x0F0F0F0F_0F0F0F0F };

pub static WASM_I8X16_SPLAT_0X0F_STATIC: rt::Const<Struct_10> = rt::Const::new(WASM_I8X16_SPLAT_0X0F);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_11 {
    pub a: usize,
    pub b: usize,
}

pub const WASM_I8X16_SPLAT_0X33: Struct_11 = Struct_11 { a: 0x33333333_33333333, b: 0x33333333_33333333 };

pub static WASM_I8X16_SPLAT_0X33_STATIC: rt::Const<Struct_11> = rt::Const::new(WASM_I8X16_SPLAT_0X33);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_12 {
    pub a: usize,
    pub b: usize,
}

pub const WASM_I8X16_SPLAT_0X55: Struct_12 = Struct_12 { a: 0x55555555_55555555, b: 0x55555555_55555555 };

pub static WASM_I8X16_SPLAT_0X55_STATIC: rt::Const<Struct_12> = rt::Const::new(WASM_I8X16_SPLAT_0X55);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_13 {
    pub a: usize,
    pub b: usize,
}

pub const WASM_I16X8_SPLAT_0X0001: Struct_13 = Struct_13 { a: 0x00010001_00010001, b: 0x00010001_00010001 };

pub static WASM_I16X8_SPLAT_0X0001_STATIC: rt::Const<Struct_13> = rt::Const::new(WASM_I16X8_SPLAT_0X0001);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_14 {
    pub a: usize,
    pub b: usize,
}

pub const WASM_F64X2_CONVERT_LOW_I32X4_U_INT_MASK: Struct_14 =
    Struct_14 { a: 0x4330000043300000, b: 0x4330000043300000 };

pub static WASM_F64X2_CONVERT_LOW_I32X4_U_INT_MASK_STATIC: rt::Const<Struct_14> =
    rt::Const::new(WASM_F64X2_CONVERT_LOW_I32X4_U_INT_MASK);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_15 {
    pub a: usize,
    pub b: usize,
}

pub const WASM_DOUBLE_2_POWER_52: Struct_15 = Struct_15 { a: 0x4330000000000000, b: 0x4330000000000000 };

pub static WASM_DOUBLE_2_POWER_52_STATIC: rt::Const<Struct_15> = rt::Const::new(WASM_DOUBLE_2_POWER_52);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_16 {
    pub a: usize,
    pub b: usize,
}

pub const WASM_INT32_MAX_AS_DOUBLE: Struct_16 = Struct_16 { a: 0x41dfffffffc00000, b: 0x41dfffffffc00000 };

pub static WASM_INT32_MAX_AS_DOUBLE_STATIC: rt::Const<Struct_16> = rt::Const::new(WASM_INT32_MAX_AS_DOUBLE);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_17 {
    pub a: usize,
    pub b: usize,
}

pub const WASM_UINT32_MAX_AS_DOUBLE: Struct_17 = Struct_17 { a: 0x41efffffffe00000, b: 0x41efffffffe00000 };

pub static WASM_UINT32_MAX_AS_DOUBLE_STATIC: rt::Const<Struct_17> = rt::Const::new(WASM_UINT32_MAX_AS_DOUBLE);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_18 {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

/// This is 2147483648.0, which is 1 more than INT32_MAX.
pub const WASM_INT32_OVERFLOW_AS_FLOAT: Struct_18 =
    Struct_18 { a: 0x4f00_0000, b: 0x4f00_0000, c: 0x4f00_0000, d: 0x4f00_0000 };

pub static WASM_INT32_OVERFLOW_AS_FLOAT_STATIC: rt::Const<Struct_18> = rt::Const::new(WASM_INT32_OVERFLOW_AS_FLOAT);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_19 {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
    pub e: u32,
    pub f: u32,
    pub g: u32,
    pub h: u32,
}

pub static WASM_I32X8_INT32_OVERFLOW_AS_FLOAT: rt::Const<Struct_19> = rt::Const::new(Struct_19 {
    a: 0x4f00_0000,
    b: 0x4f00_0000,
    c: 0x4f00_0000,
    d: 0x4f00_0000,
    e: 0x4f00_0000,
    f: 0x4f00_0000,
    g: 0x4f00_0000,
    h: 0x4f00_0000,
});

impl ExternalReference {
    // Implementation of ExternalReference

    pub unsafe fn address(&self) -> usize {
        // If this CHECK triggers, then an ExternalReference gets created with an
        // IsolateFieldId where the root register is not available, and therefore
        // IsolateFieldIds cannot be used, or ExternalReferences with IsolateFieldIds
        // don't get supported yet and support should be added.
        check!(!self.is_isolate_field_id(), c"!IsIsolateFieldId()");
        self.raw
    }

    pub unsafe fn offset_from_root_register(&self) -> i32 {
        check!(self.is_isolate_field_id(), c"IsIsolateFieldId()");
        IsolateData::get_offset(self.get_isolate_field_id())
    }
}

pub unsafe fn builtin_call_type_for_result_size(result_size: i32) -> ExternalReferenceType {
    match result_size {
        1 => return ExternalReferenceType::BUILTIN_CALL,
        2 => return ExternalReferenceType::BUILTIN_CALL_PAIR,
        _ => {}
    }
    unreachable!()
}

impl ExternalReference {
    pub unsafe fn create_api_function(fun: Ptr<ApiFunction>, type_: ExternalReferenceType) -> Self {
        Self::with_address(Self::redirect(fun.address(), type_))
    }

    /// The following version is used by JSCallReducer in the compiler
    /// to create a reference for a fast API call, with one or more
    /// overloads. In simulator builds, it additionally "registers"
    /// the overloads with the simulator to ensure it maintains a
    /// mapping of callable Address'es to a function signature, encoding
    /// GP and FP arguments.
    pub unsafe fn create_isolate(
        isolate: Ptr<Isolate>,
        fun: Ptr<ApiFunction>,
        type_: ExternalReferenceType,
        c_functions: Ptr<usize>,
        c_signatures: Ptr<Ptr<CFunctionInfo>>,
        num_functions: u32,
    ) -> Self {
        Self::with_address(Self::redirect(fun.address(), type_))
    }

    pub unsafe fn create_function_id(id: FunctionId) -> Self {
        Self::create_runtime_function(Runtime::function_for_id(id))
    }

    pub unsafe fn create_runtime_function(f: Ptr<RuntimeFunction>) -> Self {
        Self::with_address(Self::redirect(
            f.entry.raw() as usize,
            builtin_call_type_for_result_size(f.result_size as i32),
        ))
    }

    pub unsafe fn create_usize(address: usize, type_: ExternalReferenceType) -> Self {
        Self::with_address(Self::redirect(address, type_))
    }

    pub unsafe fn isolate_address_with_isolate(isolate: Ptr<Isolate>) -> Self {
        Self::with_address_void(isolate.cast())
    }

    pub unsafe fn isolate_address() -> Self { Self::with_id(IsolateFieldId::IsolateAddress) }

    pub unsafe fn sandbox_base_address() -> Self { Self::with_address(Sandbox::current().base_address()) }

    pub unsafe fn sandbox_end_address() -> Self { Self::with_address(Sandbox::current().end_address()) }

    pub unsafe fn sandboxed_mode_pkey_mask_address() -> Self { Self::with_address(NULL_ADDRESS) }

    pub unsafe fn empty_backing_store_buffer() -> Self {
        Self::with_address(Sandbox::current().constants().empty_backing_store_buffer_address())
    }

    pub unsafe fn memory_chunk_metadata_table_address() -> Self {
        Self::with_address(MemoryChunk::metadata_table_address().raw() as usize)
    }

    pub unsafe fn js_dispatch_table_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.js_dispatch_table().base_address())
    }

    pub unsafe fn interpreter_dispatch_table_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.interpreter().dispatch_table_address())
    }

    pub unsafe fn address_of_interpreter_entry_trampoline_instruction_start(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.interpreter().address_of_interpreter_entry_trampoline_instruction_start())
    }

    pub unsafe fn bytecode_size_table_address() -> Self { Self::with_address(Bytecodes::bytecode_size_table_address()) }

    pub unsafe fn create_stats_counter(counter: Ptr<StatsCounter>) -> Self {
        Self::with_address(counter.get_internal_pointer().raw() as usize)
    }

    pub unsafe fn create_with_isolate(id: IsolateFieldId, isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.isolate_data_mut().get_address(id))
    }

    pub unsafe fn create_sc_table_reference(table_ref: Ptr<SCTableReference>) -> Self {
        Self::with_address(table_ref.address())
    }
}

pub unsafe fn fp64_to_fp16_raw_bits(input: f64) -> u32 { double_to_float16(input) as u32 }

/// Since floating point parameters and return value are not supported
/// for C-linkage functions on 32bit architectures, we should use raw bits.
pub unsafe fn fp64_raw_bits_to_fp16_raw_bits_for_32bit_arch(hi: u32, lo: u32) -> u32 {
    let input = ((hi as usize) << 32) | lo as usize;
    double_to_float16(bit_cast::<f64, _>(input.p())) as u32
}

/// Since floating point parameters and return value are not supported
/// for C-linkage functions on 32bit architectures, we should use raw bits.
pub unsafe fn fp16_raw_bits_ieee_to_fp32_raw_bits(input: u32) -> u32 {
    let value = fp16_ieee_to_fp32_value(input as u16);
    bit_cast(value.p())
}

impl ExternalReference {
    pub unsafe fn ieee754_fp64_raw_bits_to_fp16_raw_bits_for_32bit_arch() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(fp64_raw_bits_to_fp16_raw_bits_for_32bit_arch as unsafe fn(u32, u32) -> u32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn ieee754_fp64_to_fp16_raw_bits() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(fp64_to_fp16_raw_bits as unsafe fn(f64) -> u32, rt::Signature::new(1, 0b1, false)),
            ExternalReferenceType::BUILTIN_INT_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_fp16_raw_bits_to_fp32_raw_bits() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(fp16_raw_bits_ieee_to_fp32_raw_bits as unsafe fn(u32) -> u32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn write_barrier_marking_from_code_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(WriteBarrier::marking_from_code as unsafe fn(usize, usize) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn write_barrier_trusted_pointer_marking_from_code_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(WriteBarrier::trusted_pointer_marking_from_code as unsafe fn(usize, usize, usize) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn write_barrier_shared_marking_from_code_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(WriteBarrier::shared_marking_from_code as unsafe fn(usize, usize) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn shared_barrier_from_code_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(WriteBarrier::shared_from_code as unsafe fn(usize, usize) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn insert_remembered_set_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                Heap::insert_into_remembered_set_from_code_plain as unsafe fn(*mut MutablePage, usize) -> i32,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn verify_skipped_write_barrier() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(Heap::verify_skipped_write_barrier as unsafe fn(usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn verify_skipped_trusted_write_barrier() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(Heap::verify_skipped_trusted_write_barrier as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

/// Returns an smi if it needs to break, Code otherwise.
pub unsafe fn debug_break_at_entry(isolate: Ptr<Isolate>, raw_sfi: usize) -> usize {
    let sfi = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(TaggedObject::with_usize(raw_sfi));
    if isolate.debug().break_at_entry(sfi) { Smi::zero().ptr() } else { sfi.get_code(isolate).base.base.ptr() }
}

pub unsafe fn debug_break_at_entry_plain(p0: *mut Isolate, p1: usize) -> usize {
    debug_break_at_entry(Ptr::new(p0), p1)
}

pub unsafe fn debug_get_coverage_info(isolate: Ptr<Isolate>, raw_sfi: usize) -> usize {
    let sfi = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(TaggedObject::with_usize(raw_sfi));
    let debug_info = isolate.debug().try_get_debug_info(sfi);
    if debug_info.base.base.base.base.base.has_value() && debug_info.value_mut().has_coverage_info() {
        return debug_info.value_mut().coverage_info().base.base.ptr();
    }
    Smi::zero().ptr()
}

pub unsafe fn debug_get_coverage_info_plain(p0: *mut Isolate, p1: usize) -> usize {
    debug_get_coverage_info(Ptr::new(p0), p1)
}

impl ExternalReference {
    pub unsafe fn debug_break_at_entry_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(debug_break_at_entry_plain as unsafe fn(*mut Isolate, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn debug_get_coverage_info_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(debug_get_coverage_info_plain as unsafe fn(*mut Isolate, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn delete_handle_scope_extensions() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(HandleScope::delete_extensions_plain as unsafe fn(*mut Isolate)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn ephemeron_key_write_barrier_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                WriteBarrier::ephemeron_key_write_barrier_from_code_plain as unsafe fn(usize, usize, *mut Isolate),
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn allocate_and_initialize_young_external_pointer_table_entry(isolate: Ptr<Isolate>, pointer: usize) -> u32 {
    isolate.external_pointer_table().allocate_and_initialize_entry(
        isolate.heap_mut().young_external_pointer_space(),
        pointer,
        FAST_API_EXTERNAL_TYPE_TAG,
    )
}

pub unsafe fn allocate_and_initialize_young_external_pointer_table_entry_plain(p0: *mut Isolate, p1: usize) -> u32 {
    allocate_and_initialize_young_external_pointer_table_entry(Ptr::new(p0), p1)
}

impl ExternalReference {
    pub unsafe fn allocate_and_initialize_young_external_pointer_table_entry() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                allocate_and_initialize_young_external_pointer_table_entry_plain
                    as unsafe fn(*mut Isolate, usize) -> u32,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn get_date_field_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(JSDate::get_field_plain as unsafe fn(*mut Isolate, usize, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    #[inline(never)]
    pub unsafe fn runtime_function_table_address_for_unittests(isolate: Ptr<Isolate>) -> Self {
        Self::runtime_function_table_address(isolate)
    }

    // Generated code calls C functions as C does, and ours want their arguments in other registers. So it gets the address of a stub, which hands
    // them on. The same function always has the same stub. What the function takes was told where its address was taken (rt::fn_address_with), so
    // the kind of the reference isn't needed. A simulator has its own way for that, and calls functions as C++ does.
    pub unsafe fn redirect(external_function: usize, _type: ExternalReferenceType) -> usize {
        rt::stub(external_function)
    }

    /// Returns C function associated with given redirection trampoline for
    /// simulated builds.
    /// Returns the same address otherwise.
    pub unsafe fn unwrap_redirection(redirection_trampoline: usize) -> usize {
        rt::function_of_stub(redirection_trampoline)
    }

    pub unsafe fn force_slow_path(isolate: Ptr<Isolate>) -> Self {
        Self::with_address_void(isolate.force_slow_path_address().cast())
    }

    pub unsafe fn new_deoptimizer_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                Deoptimizer::make_plain as unsafe fn(usize, u8, usize, i32, *mut Isolate) -> *mut Deoptimizer,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn compute_output_frames_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(Deoptimizer::compute_output_frames_plain as unsafe fn(*mut Deoptimizer)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_start_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(start_stack_plain as unsafe fn(*mut Isolate, *mut StackMemory, usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_suspender_has_js_frames() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(suspender_has_js_frames_plain as unsafe fn(*mut Isolate) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_suspend_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(suspend_stack_plain as unsafe fn(*mut Isolate, *mut StackMemory, usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_resume_jspi_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                resume_jspi_stack_plain as unsafe fn(*mut Isolate, *mut StackMemory, usize, usize, usize, usize),
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_resume_wasmfx_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(resume_wasmfx_stack_plain as unsafe fn(*mut Isolate, *mut StackMemory, usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_suspend_wasmfx_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(
                suspend_wasmfx_stack_plain
                    as unsafe fn(*mut Isolate, usize, usize, usize, usize, usize, usize, u32) -> usize,
                rt::Signature::new(8, 0, false),
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_switch_wasmfx_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(
                switch_wasmfx_stack_plain
                    as unsafe fn(
                        *mut Isolate,
                        usize,
                        usize,
                        usize,
                        usize,
                        usize,
                        *mut StackMemory,
                        usize,
                        u32,
                    ) -> usize,
                rt::Signature::new(9, 0, false),
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_return_jspi_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(return_jspi_stack_plain as unsafe fn(*mut Isolate, *mut StackMemory)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_return_wasmfx_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(return_wasmfx_stack_plain as unsafe fn(*mut Isolate, *mut StackMemory)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_retire_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(retire_stack_plain as unsafe fn(*mut Isolate, *mut StackMemory)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasmfx_set_wasm_code() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(wasmfx_set_wasm_code_plain as unsafe fn(*mut StackMemory, *mut WasmCode)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_cont_bind() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(cont_bind_plain as unsafe fn(usize, *mut StackMemory, i32, u32)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_switch_to_the_central_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(switch_to_the_central_stack_plain as unsafe fn(*mut Isolate, usize) -> isize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_switch_from_the_central_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(switch_from_the_central_stack_plain as unsafe fn(*mut Isolate)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_switch_to_the_central_stack_for_js() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(switch_to_the_central_stack_for_js_plain as unsafe fn(*mut Isolate, usize) -> isize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_switch_from_the_central_stack_for_js() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(switch_from_the_central_stack_for_js_plain as unsafe fn(*mut Isolate)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_grow_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                grow_stack_plain as unsafe fn(*mut Isolate, *mut rt::c_void, usize, usize, usize, usize) -> usize,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_shrink_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(shrink_stack_plain as unsafe fn(*mut Isolate, *mut rt::c_void) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f32_trunc() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f32_trunc_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f32_floor() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f32_floor_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f32_ceil() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f32_ceil_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f32_nearest_int() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f32_nearest_int_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f64_trunc() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f64_trunc_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f64_floor() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f64_floor_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f64_ceil() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f64_ceil_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f64_nearest_int() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f64_nearest_int_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_int64_to_float32() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(int64_to_float32_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_uint64_to_float32() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(uint64_to_float32_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_int64_to_float64() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(int64_to_float64_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_uint64_to_float64() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(uint64_to_float64_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float32_to_int64() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(float32_to_int64_wrapper as unsafe fn(usize) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float32_to_uint64() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(float32_to_uint64_wrapper as unsafe fn(usize) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float64_to_int64() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(float64_to_int64_wrapper as unsafe fn(usize) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float64_to_uint64() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(float64_to_uint64_wrapper as unsafe fn(usize) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float32_to_int64_sat() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(float32_to_int64_sat_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float32_to_uint64_sat() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(float32_to_uint64_sat_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float64_to_int64_sat() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(float64_to_int64_sat_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float64_to_uint64_sat() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(float64_to_uint64_sat_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float16_to_float32() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(float16_to_float32_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float32_to_float16() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(float32_to_float16_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word32_ctz() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(count_trailing_zeros_u32 as unsafe fn(u32) -> u32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word64_ctz() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(count_trailing_zeros as unsafe fn(usize) -> u32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word32_popcnt() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(count_population_u32 as unsafe fn(u32) -> u32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word64_popcnt() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(count_population_usize as unsafe fn(usize) -> u32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word32_rol() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(word32_rol_wrapper as unsafe fn(u32, u32) -> u32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word32_ror() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(word32_ror_wrapper as unsafe fn(u32, u32) -> u32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word64_rol() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(word64_rol_wrapper as unsafe fn(usize, u32) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word64_ror() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(word64_ror_wrapper as unsafe fn(usize, u32) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_int128_add() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(wasm_int128_add_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_int128_sub() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(wasm_int128_sub_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_int64_mul_wide_s() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(wasm_int64_mul_wide_s_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_int64_mul_wide_u() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(wasm_int64_mul_wide_u_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f64x2_ceil() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f64x2_ceil_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f64x2_floor() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f64x2_floor_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f64x2_trunc() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f64x2_trunc_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f64x2_nearest_int() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f64x2_nearest_int_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f32x4_ceil() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f32x4_ceil_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f32x4_floor() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f32x4_floor_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f32x4_trunc() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f32x4_trunc_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f32x4_nearest_int() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f32x4_nearest_int_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_abs() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_abs_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_neg() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_neg_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_sqrt() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_sqrt_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_ceil() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_ceil_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_floor() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_floor_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_trunc() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_trunc_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_nearest_int() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_nearest_int_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_eq() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_eq_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_ne() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_ne_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_lt() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_lt_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_le() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_le_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_add() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_add_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_sub() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_sub_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_mul() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_mul_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_div() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_div_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_min() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_min_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_max() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_max_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_pmin() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_pmin_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_pmax() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_pmax_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_i16x8_sconvert_f16x8() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(i16x8_sconvert_f16x8_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_i16x8_uconvert_f16x8() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(i16x8_uconvert_f16x8_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_sconvert_i16x8() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_sconvert_i16x8_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_uconvert_i16x8() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_uconvert_i16x8_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f32x4_promote_low_f16x8() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f32x4_promote_low_f16x8_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_demote_f32x4_zero() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_demote_f32x4_zero_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_demote_f64x2_zero() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_demote_f64x2_zero_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_qfma() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_qfma_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_qfms() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(f16x8_qfms_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_data_drop() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(data_drop_wrapper as unsafe fn(usize, u32)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_memory_init() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(memory_init_wrapper as unsafe fn(usize, u32, usize, u32, u32, u32) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_memory_copy() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(memory_copy_wrapper as unsafe fn(usize, u32, u32, usize, usize, usize) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_memory_fill() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(memory_fill_wrapper as unsafe fn(usize, u32, usize, u8, usize) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float64_pow() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(float64_pow_wrapper as unsafe fn(usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_array_copy() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(array_copy_wrapper as unsafe fn(usize, u32, usize, u32, u32)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_array_fill() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(array_fill_wrapper as unsafe fn(usize, u32, u32, u32, u32, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_string_to_f64() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(flat_string_to_f64 as unsafe fn(usize) -> f64, rt::Signature::new(1, 0, true)),
            ExternalReferenceType::BUILTIN_FP_POINTER_CALL,
        ))
    }
}

pub static FUTEX_EMULATION_WAKE: rt::Const<Option<unsafe fn(*mut rt::c_void, u32) -> i32>> =
    rt::Const::new(Some(FutexEmulation::wake_plain));

impl ExternalReference {
    pub unsafe fn wasm_atomic_notify() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(*FUTEX_EMULATION_WAKE.p()),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub static FUTEX_EMULATION_WAITQUEUE_WAIT: rt::Const<Option<unsafe fn(usize, u32) -> i32>> =
    rt::Const::new(Some(FutexEmulation::wake_usize));

impl ExternalReference {
    pub unsafe fn wasm_waitqueue_notify() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(*FUTEX_EMULATION_WAITQUEUE_WAIT.p()),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_compile() -> Self {
        Self::with_address(rt::fn_address(web_assembly_compile_plain as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_exception_get_arg() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_exception_get_arg_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_exception_get_stack() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_exception_get_stack_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_exception_is() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_exception_is_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_global_get_value() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_global_get_value_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_global_set_value() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_global_set_value_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_global_value_of() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_global_value_of_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_instance_get_exports() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_instance_get_exports_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_instantiate() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_instantiate_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_memory_get_buffer() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_get_buffer_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_memory_grow() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_grow_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_memory_map_descriptor() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_map_descriptor_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_memory_map_descriptor_map() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_map_descriptor_map_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_memory_map_descriptor_unmap() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_map_descriptor_unmap_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_memory_to_fixed_length_buffer() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_to_fixed_length_buffer_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_memory_to_resizable_buffer() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_to_resizable_buffer_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_module_custom_sections() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_module_custom_sections_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_module_exports() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_module_exports_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_module_imports() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_module_imports_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_table_get() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_table_get_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_table_get_length() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_table_get_length_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_table_grow() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_table_grow_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_table_set() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_table_set_plain as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wasm_web_assembly_validate() -> Self {
        Self::with_address(rt::fn_address(web_assembly_validate_plain as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_code_pointer_table() -> Self {
        Self::with_address(get_process_wide_wasm_code_pointer_table().base())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedBuffer {
    pub _empty: u8,
}

pub unsafe fn allocate_buffer_impl(isolate: Ptr<Isolate>, size: u32) -> Ptr<rt::c_void> {
    let result = make_garbage_collected_with_additional_bytes::<GCedBuffer>(
        isolate.heap_mut().cpp_heap().get_allocation_handle(),
        AdditionalBytes::new(size),
    )
    .cast::<rt::c_void>();
    check_not_null!(result, c"(result) != nullptr");
    result
}

pub unsafe fn allocate_buffer_impl_plain(p0: *mut Isolate, p1: u32) -> *mut rt::c_void {
    allocate_buffer_impl(Ptr::new(p0), p1).raw()
}

impl ExternalReference {
    pub unsafe fn allocate_buffer() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(allocate_buffer_impl_plain as unsafe fn(*mut Isolate, u32) -> *mut rt::c_void),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn isolate_root(isolate: Ptr<Isolate>) -> Self { Self::with_address(isolate.isolate_root()) }

    pub unsafe fn address_of_jslimit(isolate: Ptr<Isolate>) -> Self {
        let address = isolate.stack_guard().address_of_jslimit();
        // For efficient generated code, this should be root-register-addressable.
        rt::dcheck!(isolate.root_register_addressable_region().contains(address));
        Self::with_address(address)
    }

    pub unsafe fn address_of_no_heap_write_interrupt_request(isolate: Ptr<Isolate>) -> Self {
        let address = isolate.stack_guard().address_of_interrupt_request(InterruptLevel::NoHeapWrites);
        // For efficient generated code, this should be root-register-addressable.
        rt::dcheck!(isolate.root_register_addressable_region().contains(address));
        Self::with_address(address)
    }

    pub unsafe fn address_of_real_jslimit(isolate: Ptr<Isolate>) -> Self {
        let address = isolate.stack_guard().address_of_real_jslimit();
        // For efficient generated code, this should be root-register-addressable.
        rt::dcheck!(isolate.root_register_addressable_region().contains(address));
        Self::with_address(address)
    }

    pub unsafe fn heap_is_marking_flag_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address_void(isolate.heap_mut().is_marking_flag_address().cast())
    }

    pub unsafe fn is_shared_space_isolate_flag_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.isolate_data_mut().is_shared_space_isolate_flag_address())
    }

    pub unsafe fn last_young_allocation_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.isolate_data_mut().last_young_allocation_address())
    }

    pub unsafe fn array_buffer_max_allocation_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address_void(isolate.array_buffer_max_size_address().cast())
    }

    pub unsafe fn handle_scope_level_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(HandleScope::current_level_address(isolate))
    }

    pub unsafe fn handle_scope_next_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(HandleScope::current_next_address(isolate))
    }

    pub unsafe fn handle_scope_limit_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(HandleScope::current_limit_address(isolate))
    }

    pub unsafe fn exception_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address_void(isolate.exception_address().cast())
    }

    pub unsafe fn address_of_pending_message(isolate: Ptr<Isolate>) -> Self {
        Self::with_address_void(isolate.pending_message_address().cast())
    }

    pub unsafe fn address_of_pending_message_local_isolate(local_isolate: Ptr<LocalIsolate>) -> Self {
        Self::with_address_void(local_isolate.pending_message_address().cast())
    }

    pub unsafe fn abort_with_reason() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(abort_with_reason as unsafe fn(i32)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn abort_with_sandbox_violation() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(abort_with_sandbox_violation as unsafe fn()),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn address_of_min_int() -> Self { Self::with_address(DOUBLE_MIN_INT_CONSTANT_STATIC.p().raw() as usize) }

    pub unsafe fn address_of_mock_arraybuffer_allocator_flag() -> Self {
        Self::with_address_void(V8_FLAGS.p().mock_arraybuffer_allocator.p().cast())
    }

    /// TODO(jgruber): Update the other extrefs pointing at v8_flags. addresses to be
    /// called address_of_FLAG_foo (easier grep-ability).
    pub unsafe fn address_of_log_or_trace_osr() -> Self {
        Self::with_address_void(V8_FLAGS.p().log_or_trace_osr.p().cast())
    }

    pub unsafe fn address_of_builtin_subclassing_flag() -> Self {
        Self::with_address_void(V8_FLAGS.p().builtin_subclassing.p().cast())
    }

    pub unsafe fn address_of_js_pr_3883_flag() -> Self { Self::with_address_void(V8_FLAGS.p().js_pr_3883.p().cast()) }

    pub unsafe fn address_of_runtime_stats_flag() -> Self { Self::with_address_void(RUNTIME_STATS.p().cast()) }

    pub unsafe fn address_of_track_array_buffer_views_flag() -> Self {
        Self::with_address_void(V8_FLAGS.p().track_array_buffer_views.p().cast())
    }

    pub unsafe fn additive_safe_int_feedback_flag() -> Self {
        Self::with_address_void(V8_FLAGS.p().additive_safe_int_feedback.p().cast())
    }

    pub unsafe fn address_of_load_from_stack_count(function_name: Ptr<i8>) -> Self {
        Self::with_address(Isolate::load_from_stack_count_address(function_name))
    }

    pub unsafe fn address_of_store_to_stack_count(function_name: Ptr<i8>) -> Self {
        Self::with_address(Isolate::store_to_stack_count_address(function_name))
    }

    pub unsafe fn address_of_one_half() -> Self {
        Self::with_address(DOUBLE_ONE_HALF_CONSTANT_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_the_hole_nan() -> Self {
        Self::with_address(DOUBLE_THE_HOLE_NAN_CONSTANT_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_uint32_bias() -> Self {
        Self::with_address(DOUBLE_UINT32_BIAS_CONSTANT_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_fp16_abs_constant() -> Self {
        Self::with_address(FP16_ABSOLUTE_CONSTANT_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_fp16_neg_constant() -> Self {
        Self::with_address(FP16_NEGATE_CONSTANT_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_float_abs_constant() -> Self {
        Self::with_address(FLOAT_ABSOLUTE_CONSTANT_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_float_neg_constant() -> Self {
        Self::with_address(FLOAT_NEGATE_CONSTANT_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_double_abs_constant() -> Self {
        Self::with_address(DOUBLE_ABSOLUTE_CONSTANT_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_double_neg_constant() -> Self {
        Self::with_address(DOUBLE_NEGATE_CONSTANT_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_wasm_i8x16_swizzle_mask() -> Self {
        Self::with_address(WASM_I8X16_SWIZZLE_MASK_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_wasm_i8x16_popcnt_mask() -> Self {
        Self::with_address(WASM_I8X16_POPCNT_MASK_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_wasm_i8x16_splat_0x01() -> Self {
        Self::with_address(WASM_I8X16_SPLAT_0X01_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_wasm_i8x16_splat_0x0f() -> Self {
        Self::with_address(WASM_I8X16_SPLAT_0X0F_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_wasm_i8x16_splat_0x33() -> Self {
        Self::with_address(WASM_I8X16_SPLAT_0X33_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_wasm_i8x16_splat_0x55() -> Self {
        Self::with_address(WASM_I8X16_SPLAT_0X55_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_wasm_i16x8_splat_0x0001() -> Self {
        Self::with_address(WASM_I16X8_SPLAT_0X0001_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_wasm_f64x2_convert_low_i32x4_u_int_mask() -> Self {
        Self::with_address(WASM_F64X2_CONVERT_LOW_I32X4_U_INT_MASK_STATIC.p().raw() as usize)
    }

    pub unsafe fn supports_simd_128_address() -> Self { Self::with_address(SUPPORTS_SIMD_128.p().raw() as usize) }

    pub unsafe fn address_of_wasm_double_2_power_52() -> Self {
        Self::with_address(WASM_DOUBLE_2_POWER_52_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_wasm_int32_max_as_double() -> Self {
        Self::with_address(WASM_INT32_MAX_AS_DOUBLE_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_wasm_uint32_max_as_double() -> Self {
        Self::with_address(WASM_UINT32_MAX_AS_DOUBLE_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_wasm_int32_overflow_as_float() -> Self {
        Self::with_address(WASM_INT32_OVERFLOW_AS_FLOAT_STATIC.p().raw() as usize)
    }

    pub unsafe fn address_of_wasm_i32x8_int32_overflow_as_float() -> Self {
        Self::with_address(WASM_I32X8_INT32_OVERFLOW_AS_FLOAT.p().raw() as usize)
    }

    pub unsafe fn supports_cetss_address() -> Self { Self::with_address(SUPPORTS_CETSS.p().raw() as usize) }

    pub unsafe fn address_of_enable_experimental_regexp_engine() -> Self {
        Self::with_address_void(V8_FLAGS.p().enable_experimental_regexp_engine.p().cast())
    }
}

pub unsafe fn baseline_pc_for_next_executed_bytecode(
    raw_code_obj: usize,
    bytecode_offset: i32,
    raw_bytecode_array: usize,
) -> usize {
    let code_obj = sbx_cast::<Code, _, CastTraitsCode>(
        trusted_cast::<TrustedObject, Object, _, Tagged<TrustedObject>>(TaggedObject::with_usize(raw_code_obj)),
    );
    let bytecode_array =
        sbx_cast::<BytecodeArray, _, CastTraitsBytecodeArray>(trusted_cast::<
            TrustedObject,
            Object,
            _,
            Tagged<TrustedObject>,
        >(TaggedObject::with_usize(raw_bytecode_array)));
    code_obj.get_baseline_pc_for_next_executed_bytecode(bytecode_offset, bytecode_array)
}

impl ExternalReference {
    pub unsafe fn baseline_pc_for_next_executed_bytecode() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(baseline_pc_for_next_executed_bytecode as unsafe fn(usize, i32, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn invoke_function_callback_generic() -> Self {
        let thunk_address: usize =
            rt::fn_address(invoke_function_callback_generic_plain as unsafe fn(*const FunctionCallbackInfo<Value>));
        let thunk_type = ExternalReferenceType::DIRECT_API_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::create_api_function(thunk_fun.p(), thunk_type)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn invoke_function_callback_optimized() -> Self {
        let thunk_address: usize =
            rt::fn_address(invoke_function_callback_optimized_plain as unsafe fn(*const FunctionCallbackInfo<Value>));
        let thunk_type = ExternalReferenceType::DIRECT_API_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::create_api_function(thunk_fun.p(), thunk_type)
    }

    pub unsafe fn invoke_function_callback(mode: CallApiCallbackMode) -> Self {
        match mode {
            CallApiCallbackMode::Generic => Self::invoke_function_callback_generic(),
            CallApiCallbackMode::Optimized => Self::invoke_function_callback_optimized(),
            CallApiCallbackMode::OptimizedNoProfiling => Self::new(),
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn invoke_accessor_getter_callback() -> Self {
        let thunk_address: usize = rt::fn_address(
            invoke_accessor_getter_callback_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>),
        );
        let thunk_type = ExternalReferenceType::DIRECT_GETTER_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::create_api_function(thunk_fun.p(), thunk_type)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn invoke_named_interceptor_getter_callback() -> Self {
        let thunk_address: usize = rt::fn_address(
            invoke_named_interceptor_getter_callback_plain
                as unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32,
        );
        let thunk_type = ExternalReferenceType::DIRECT_GETTER_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::create_api_function(thunk_fun.p(), thunk_type)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn invoke_named_interceptor_setter_callback() -> Self {
        let thunk_address: usize = rt::fn_address(
            invoke_named_interceptor_setter_callback_plain
                as unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32,
        );
        let thunk_type = ExternalReferenceType::DIRECT_SETTER_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::create_api_function(thunk_fun.p(), thunk_type)
    }

    pub unsafe fn re_check_stack_guard_state() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                RegExpMacroAssemblerX64::check_stack_guard_state_plain
                    as unsafe fn(*mut usize, usize, usize, usize) -> i32,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_grow_stack() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(NativeRegExpMacroAssembler::grow_stack_plain as unsafe fn(*mut Isolate) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_match_for_call_from_js() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(
                IrregexpInterpreter::match_for_call_from_js_plain
                    as unsafe fn(usize, i32, usize, usize, *mut i32, i32, i32, *mut Isolate, usize) -> i32,
                rt::Signature::new(9, 0, false),
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_experimental_match_for_call_from_js() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(
                ExperimentalRegExp::match_for_call_from_js_plain
                    as unsafe fn(usize, i32, usize, usize, *mut i32, i32, i32, *mut Isolate, usize) -> i32,
                rt::Signature::new(9, 0, false),
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_atom_exec_raw() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                RegExp::atom_exec_raw_plain as unsafe fn(*mut Isolate, usize, usize, i32, *mut i32, i32) -> isize,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_split_cache_enter() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                ResultsCache::enter_raw_plain as unsafe fn(*mut Isolate, usize, usize, usize, usize) -> usize,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn allocate_regexp_result_vector() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(ResultVector::allocate_plain as unsafe fn(*mut Isolate, u32) -> *mut i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn free_regexp_result_vector() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(ResultVector::free_plain as unsafe fn(*mut Isolate, *mut i32)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_case_insensitive_compare_unicode() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                RegExpMacroAssembler::case_insensitive_compare_unicode_plain
                    as unsafe fn(usize, usize, usize, *mut Isolate) -> i32,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_case_insensitive_compare_non_unicode() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                RegExpMacroAssembler::case_insensitive_compare_non_unicode_plain
                    as unsafe fn(usize, usize, usize, *mut Isolate) -> i32,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_is_character_in_range_array() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(RegExpMacroAssembler::is_character_in_range_array as unsafe fn(u32, usize) -> u32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_word_character_map() -> Self {
        Self::with_address(RegExpMacroAssembler::word_character_map_address())
    }

    pub unsafe fn address_of_regexp_static_result_offsets_vector(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.address_of_regexp_static_result_offsets_vector())
    }

    pub unsafe fn address_of_regexp_stack_thread_local(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.regexp_stack().thread_local_address())
    }

    pub unsafe fn ieee754_acos_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(acos as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_acosh_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(acosh as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_asin_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(asin as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_asinh_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(asinh as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_atan_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(atan as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_atanh_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(atanh as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_atan2_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(atan2 as unsafe fn(f64, f64) -> f64, rt::Signature::new(2, 0b11, true)),
            ExternalReferenceType::BUILTIN_FP_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_cbrt_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(cbrt as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_cos_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(cos as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_cosh_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(cosh as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_exp_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(exp as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_expm1_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(expm1 as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_log_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(log as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_log1p_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(log1p as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_log10_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(log10 as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_log2_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(log2 as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_sin_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(sin as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_sinh_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(sinh as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_tan_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(tan as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_tanh_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(tanh as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            ExternalReferenceType::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_pow_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(pow as unsafe fn(f64, f64) -> f64, rt::Signature::new(2, 0b11, true)),
            ExternalReferenceType::BUILTIN_FP_FP_CALL,
        ))
    }
}

pub unsafe fn libc_memchr_plain(p0: *mut rt::c_void, p1: i32, p2: usize) -> *mut rt::c_void {
    libc_memchr(Ptr::new(p0), p1, p2).raw()
}

pub unsafe fn libc_memchr(string: Ptr<rt::c_void>, character: i32, search_length: usize) -> Ptr<rt::c_void> {
    memchr_mut(string, character, search_length)
}

impl ExternalReference {
    pub unsafe fn libc_memchr_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(libc_memchr_plain as unsafe fn(*mut rt::c_void, i32, usize) -> *mut rt::c_void),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn libc_memcpy(dest: Ptr<rt::c_void>, src: Ptr<rt::c_void>, n: usize) -> Ptr<rt::c_void> {
    rt::memcpy(dest, src, n)
}

pub unsafe fn libc_memcpy_plain(p0: *mut rt::c_void, p1: *const rt::c_void, p2: usize) -> *mut rt::c_void {
    libc_memcpy(Ptr::new(p0), Ptr::new(p1), p2).raw()
}

impl ExternalReference {
    pub unsafe fn libc_memcpy_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                libc_memcpy_plain as unsafe fn(*mut rt::c_void, *const rt::c_void, usize) -> *mut rt::c_void,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn libc_memmove(dest: Ptr<rt::c_void>, src: Ptr<rt::c_void>, n: usize) -> Ptr<rt::c_void> {
    rt::memmove(dest, src, n)
}

pub unsafe fn libc_memmove_plain(p0: *mut rt::c_void, p1: *const rt::c_void, p2: usize) -> *mut rt::c_void {
    libc_memmove(Ptr::new(p0), Ptr::new(p1), p2).raw()
}

impl ExternalReference {
    pub unsafe fn libc_memmove_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                libc_memmove_plain as unsafe fn(*mut rt::c_void, *const rt::c_void, usize) -> *mut rt::c_void,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

// DCHECK_EQ(static_cast<uint8_t>(value), value);
pub unsafe fn libc_memset(dest: Ptr<rt::c_void>, value: i32, n: usize) -> Ptr<rt::c_void> { rt::memset(dest, value, n) }

pub unsafe fn libc_memset_plain(p0: *mut rt::c_void, p1: i32, p2: usize) -> *mut rt::c_void {
    libc_memset(Ptr::new(p0), p1, p2).raw()
}

impl ExternalReference {
    pub unsafe fn libc_memset_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(libc_memset_plain as unsafe fn(*mut rt::c_void, i32, usize) -> *mut rt::c_void),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn relaxed_memcpy(dest: Ptr<i8>, src: Ptr<i8>, n: usize) { atomicops::relaxed_memcpy(dest, src, n); }

pub unsafe fn relaxed_memcpy_plain(p0: *mut i8, p1: *const i8, p2: usize) {
    relaxed_memcpy(Ptr::new(p0), Ptr::new(p1), p2)
}

impl ExternalReference {
    pub unsafe fn relaxed_memcpy_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(relaxed_memcpy_plain as unsafe fn(*mut i8, *const i8, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn relaxed_memmove(dest: Ptr<i8>, src: Ptr<i8>, n: usize) { atomicops::relaxed_memmove(dest, src, n); }

pub unsafe fn relaxed_memmove_plain(p0: *mut i8, p1: *const i8, p2: usize) {
    relaxed_memmove(Ptr::new(p0), Ptr::new(p1), p2)
}

impl ExternalReference {
    pub unsafe fn relaxed_memmove_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(relaxed_memmove_plain as unsafe fn(*mut i8, *const i8, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn printf_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(printf_plain as unsafe fn(*const i8, rt::Varargs) -> i32, rt::Signature::VARIADIC),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn initialize_and_maybe_refill_math_random() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                MathRandom::initialize_and_maybe_refill_cache_plain as unsafe fn(*mut Isolate, usize) -> usize,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn search_string_raw_u8_u8() -> Self {
        let f: Option<unsafe fn(*mut Isolate, *const u8, i32, *const u8, i32, i32) -> isize> =
            Some(search_string_raw_plain_u8_u8);
        Self::with_address(Self::redirect(rt::fn_address(f), ExternalReferenceType::BUILTIN_CALL))
    }

    pub unsafe fn search_string_raw_u8_u16() -> Self {
        let f: Option<unsafe fn(*mut Isolate, *const u8, i32, *const u16, i32, i32) -> isize> =
            Some(search_string_raw_plain_u8_u16);
        Self::with_address(Self::redirect(rt::fn_address(f), ExternalReferenceType::BUILTIN_CALL))
    }

    pub unsafe fn search_string_raw_u16_u8() -> Self {
        let f: Option<unsafe fn(*mut Isolate, *const u16, i32, *const u8, i32, i32) -> isize> =
            Some(search_string_raw_plain_u16_u8);
        Self::with_address(Self::redirect(rt::fn_address(f), ExternalReferenceType::BUILTIN_CALL))
    }

    pub unsafe fn search_string_raw_u16_u16() -> Self {
        let f: Option<unsafe fn(*mut Isolate, *const u16, i32, *const u16, i32, i32) -> isize> =
            Some(search_string_raw_plain_u16_u16);
        Self::with_address(Self::redirect(rt::fn_address(f), ExternalReferenceType::BUILTIN_CALL))
    }
}

rt::forward!(ExternalReference as SearchStringRaw<u8, u8>: search_string_raw() -> Self = Self::search_string_raw_u8_u8);
rt::forward!(ExternalReference as SearchStringRaw<u8, u16>: search_string_raw() -> Self = Self::search_string_raw_u8_u16);
rt::forward!(ExternalReference as SearchStringRaw<u16, u8>: search_string_raw() -> Self = Self::search_string_raw_u16_u8);
rt::forward!(ExternalReference as SearchStringRaw<u16, u16>: search_string_raw() -> Self = Self::search_string_raw_u16_u16);

impl ExternalReference {
    pub unsafe fn jsarray_array_join_concat_to_sequential_string() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                JSArray::array_join_concat_to_sequential_string_plain
                    as unsafe fn(*mut Isolate, usize, usize, usize, usize) -> usize,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn gsab_byte_length() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(JSArrayBuffer::gsab_byte_length_plain as unsafe fn(*mut Isolate, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn search_string_raw_one_one() -> Self { Self::search_string_raw_u8_u8() }

    pub unsafe fn search_string_raw_one_two() -> Self { Self::search_string_raw_u8_u16() }

    pub unsafe fn search_string_raw_two_one() -> Self { Self::search_string_raw_u16_u8() }

    pub unsafe fn search_string_raw_two_two() -> Self { Self::search_string_raw_u16_u16() }

    pub unsafe fn typed_array_and_rab_gsab_typed_array_elements_kind_shifts() -> Self {
        let ptr = typed_array_and_rab_gsab_typed_array_elements_kind_shifts();
        Self::with_address(ptr.raw() as usize)
    }

    pub unsafe fn typed_array_and_rab_gsab_typed_array_elements_kind_sizes() -> Self {
        let ptr = typed_array_and_rab_gsab_typed_array_elements_kind_sizes();
        Self::with_address(ptr.raw() as usize)
    }
}

pub unsafe fn string_write_to_flat_one_byte_plain(p0: usize, p1: *mut u8, p2: i32, p3: i32) {
    string_write_to_flat_one_byte(p0, Ptr::new(p1), p2, p3)
}

pub unsafe fn string_write_to_flat_one_byte(source: usize, sink: Ptr<u8>, start: i32, length: i32) {
    String::write_to_flat(
        cast::<String, Object, _, _>(TaggedObject::with_usize(source)),
        sink,
        start as u32,
        length as u32,
    );
}

pub unsafe fn string_write_to_flat_two_byte_plain(p0: usize, p1: *mut u16, p2: i32, p3: i32) {
    string_write_to_flat_two_byte(p0, Ptr::new(p1), p2, p3)
}

pub unsafe fn string_write_to_flat_two_byte(source: usize, sink: Ptr<u16>, start: i32, length: i32) {
    String::write_to_flat(
        cast::<String, Object, _, _>(TaggedObject::with_usize(source)),
        sink,
        start as u32,
        length as u32,
    );
}

pub unsafe fn external_one_byte_string_get_chars_plain(p0: usize) -> *const u8 {
    external_one_byte_string_get_chars(p0).raw()
}

pub unsafe fn external_one_byte_string_get_chars(string: usize) -> Ptr<u8> {
    // The following CHECK is a workaround to prevent a CFI bug where
    // ExternalOneByteStringGetChars() and ExternalTwoByteStringGetChars() are
    // merged by the linker, resulting in one of the input type's vtable address
    // failing the address range check.
    // TODO(chromium:1160961): Consider removing the CHECK when CFI is fixed.
    check!(
        is_external_one_byte_string(TaggedObject::with_usize(string)),
        c"IsExternalOneByteString(Tagged<Object>(string))"
    );
    cast::<ExternalOneByteString, Object, _, Tagged<ExternalOneByteString>>(TaggedObject::with_usize(string))
        .get_chars()
}

pub unsafe fn external_two_byte_string_get_chars_plain(p0: usize) -> *const u16 {
    external_two_byte_string_get_chars(p0).raw()
}

pub unsafe fn external_two_byte_string_get_chars(string: usize) -> Ptr<u16> {
    // The following CHECK is a workaround to prevent a CFI bug where
    // ExternalOneByteStringGetChars() and ExternalTwoByteStringGetChars() are
    // merged by the linker, resulting in one of the input type's vtable address
    // failing the address range check.
    // TODO(chromium:1160961): Consider removing the CHECK when CFI is fixed.
    check!(
        is_external_two_byte_string(TaggedObject::with_usize(string)),
        c"IsExternalTwoByteString(Tagged<Object>(string))"
    );
    cast::<ExternalTwoByteString, Object, _, Tagged<ExternalTwoByteString>>(TaggedObject::with_usize(string))
        .get_chars()
}

impl ExternalReference {
    pub unsafe fn string_write_to_flat_one_byte() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(string_write_to_flat_one_byte_plain as unsafe fn(usize, *mut u8, i32, i32)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn string_write_to_flat_two_byte() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(string_write_to_flat_two_byte_plain as unsafe fn(usize, *mut u16, i32, i32)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn external_one_byte_string_get_chars() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(external_one_byte_string_get_chars_plain as unsafe fn(usize) -> *const u8),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn external_two_byte_string_get_chars() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(external_two_byte_string_get_chars_plain as unsafe fn(usize) -> *const u16),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

/// See:
/// https://lemire.me/blog/2021/06/03/computing-the-number-of-digits-of-an-integer-even-faster/
pub static LOG10_OFFSET_TABLE: rt::Const<[usize; 32]> = rt::Const::new([
    0x100000000,
    0x1fffffff6,
    0x1fffffff6,
    0x1fffffff6,
    0x2ffffff9c,
    0x2ffffff9c,
    0x2ffffff9c,
    0x3fffffc18,
    0x3fffffc18,
    0x3fffffc18,
    0x4ffffd8f0,
    0x4ffffd8f0,
    0x4ffffd8f0,
    0x4ffffd8f0,
    0x5fffe7960,
    0x5fffe7960,
    0x5fffe7960,
    0x6fff0bdc0,
    0x6fff0bdc0,
    0x6fff0bdc0,
    0x7ff676980,
    0x7ff676980,
    0x7ff676980,
    0x7ff676980,
    0x8fa0a1f00,
    0x8fa0a1f00,
    0x8fa0a1f00,
    0x9c4653600,
    0x9c4653600,
    0x9c4653600,
    0xa00000000,
    0xa00000000,
]);

impl ExternalReference {
    pub unsafe fn address_of_log10_offset_table() -> Self {
        Self::with_address(LOG10_OFFSET_TABLE.p()[0].p().raw() as usize)
    }

    pub unsafe fn orderedhashmap_gethash_raw() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(OrderedHashMap::get_hash_plain as unsafe fn(*mut Isolate, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn get_or_create_hash(isolate: Ptr<Isolate>, raw_key: usize) -> usize {
    Object::get_or_create_hash(TaggedObject::with_usize(raw_key), isolate).ptr()
}

pub unsafe fn get_or_create_hash_plain(p0: *mut Isolate, p1: usize) -> usize { get_or_create_hash(Ptr::new(p0), p1) }

impl ExternalReference {
    pub unsafe fn get_or_create_hash_raw() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(get_or_create_hash_plain as unsafe fn(*mut Isolate, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn js_receiver_create_identity_hash(isolate: Ptr<Isolate>, raw_key: usize) -> usize {
    let key = cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(TaggedObject::with_usize(raw_key));
    JSReceiver::create_identity_hash(isolate, key).ptr()
}

pub unsafe fn js_receiver_create_identity_hash_plain(p0: *mut Isolate, p1: usize) -> usize {
    js_receiver_create_identity_hash(Ptr::new(p0), p1)
}

impl ExternalReference {
    pub unsafe fn jsreceiver_create_identity_hash() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(js_receiver_create_identity_hash_plain as unsafe fn(*mut Isolate, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn compute_seeded_integer_hash(isolate: Ptr<Isolate>, key: i32) -> u32 {
    compute_seeded_hash(key as u32, HashSeed::from_isolate(isolate).seed())
}

pub unsafe fn compute_seeded_integer_hash_plain(p0: *mut Isolate, p1: i32) -> u32 {
    compute_seeded_integer_hash(Ptr::new(p0), p1)
}

impl ExternalReference {
    pub unsafe fn compute_integer_hash() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(compute_seeded_integer_hash_plain as unsafe fn(*mut Isolate, i32) -> u32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn copy_fast_number_jsarray_elements_to_typed_array() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                copy_fast_number_js_array_elements_to_typed_array as unsafe fn(usize, usize, usize, usize, usize),
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn copy_typed_array_elements_to_typed_array() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(copy_typed_array_elements_to_typed_array as unsafe fn(usize, usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn copy_typed_array_elements_slice() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(copy_typed_array_elements_slice as unsafe fn(usize, usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn try_string_to_index_or_lookup_existing() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                StringTable::try_string_to_index_or_lookup_existing_plain as unsafe fn(*mut Isolate, usize) -> usize,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn string_table_lookup_existing() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(StringTable::lookup_existing_plain as unsafe fn(*mut Isolate, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn string_to_array_index_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(String::to_array_index as unsafe fn(usize) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn array_indexof_includes_smi_or_object() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(array_index_of_includes_smi_or_object as unsafe fn(usize, usize, usize, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn array_indexof_includes_double() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(array_index_of_includes_double as unsafe fn(usize, usize, usize, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn lexicographic_compare_wrapper(isolate: Ptr<Isolate>, smi_x: usize, smi_y: usize) -> usize {
    let x = TaggedSmi::with_ptr(smi_x);
    let y = TaggedSmi::with_ptr(smi_y);
    Smi::lexicographic_compare(isolate, x, y)
}

pub unsafe fn lexicographic_compare_wrapper_plain(p0: *mut Isolate, p1: usize, p2: usize) -> usize {
    lexicographic_compare_wrapper(Ptr::new(p0), p1, p2)
}

impl ExternalReference {
    pub unsafe fn smi_lexicographic_compare_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(lexicographic_compare_wrapper_plain as unsafe fn(*mut Isolate, usize, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn has_unpaired_surrogate(code_units: Ptr<u16>, length: usize) -> u32 {
    // Use uint32_t to avoid complexity around bool return types.
    if Utf16::has_unpaired_surrogate(code_units, length) {
        HAS_UNPAIRED_SURROGATE_TRUE
    } else {
        HAS_UNPAIRED_SURROGATE_FALSE
    }
}

pub unsafe fn has_unpaired_surrogate_plain(p0: *const u16, p1: usize) -> u32 {
    has_unpaired_surrogate(Ptr::new(p0), p1)
}

/// Use uint32_t to avoid complexity around bool return types.
pub const HAS_UNPAIRED_SURROGATE_TRUE: u32 = 1;

pub const HAS_UNPAIRED_SURROGATE_FALSE: u32 = 0;

impl ExternalReference {
    pub unsafe fn has_unpaired_surrogate() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(has_unpaired_surrogate_plain as unsafe fn(*const u16, usize) -> u32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn replace_unpaired_surrogates_plain(p0: *const u16, p1: *mut u16, p2: usize) {
    replace_unpaired_surrogates(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn replace_unpaired_surrogates(source_code_units: Ptr<u16>, dest_code_units: Ptr<u16>, length: usize) {
    Utf16::replace_unpaired_surrogates(source_code_units, dest_code_units, length);
}

impl ExternalReference {
    pub unsafe fn replace_unpaired_surrogates() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(replace_unpaired_surrogates_plain as unsafe fn(*const u16, *mut u16, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_absolute_add_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_absolute_add_and_canonicalize as unsafe fn(usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_absolute_sub_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_absolute_sub_and_canonicalize as unsafe fn(usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_absolute_mul_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                mutable_bigint_absolute_mul_and_canonicalize as unsafe fn(usize, usize, usize, usize) -> i32,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_absolute_div_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                mutable_bigint_absolute_div_and_canonicalize as unsafe fn(usize, usize, usize, usize) -> i32,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_absolute_mod_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                mutable_bigint_absolute_mod_and_canonicalize as unsafe fn(usize, usize, usize, usize) -> i32,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_and_pp_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_bitwise_and_pos_pos_and_canonicalize as unsafe fn(usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_and_nn_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_bitwise_and_neg_neg_and_canonicalize as unsafe fn(usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_and_pn_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_bitwise_and_pos_neg_and_canonicalize as unsafe fn(usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_or_pp_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_bitwise_or_pos_pos_and_canonicalize as unsafe fn(usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_or_nn_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_bitwise_or_neg_neg_and_canonicalize as unsafe fn(usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_or_pn_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_bitwise_or_pos_neg_and_canonicalize as unsafe fn(usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_xor_pp_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_bitwise_xor_pos_pos_and_canonicalize as unsafe fn(usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_xor_nn_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_bitwise_xor_neg_neg_and_canonicalize as unsafe fn(usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_xor_pn_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_bitwise_xor_pos_neg_and_canonicalize as unsafe fn(usize, usize, usize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_left_shift_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_left_shift_and_canonicalize as unsafe fn(usize, usize, isize)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn big_int_right_shift_result_length_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(right_shift_result_length as unsafe fn(usize, u32, isize) -> u32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_right_shift_and_canonicalize_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(mutable_bigint_right_shift_and_canonicalize as unsafe fn(usize, usize, isize, u32)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn check_object_type() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(check_object_type as unsafe fn(usize, usize, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn convert_one_byte_to_lower(raw_src: usize, raw_dst: usize) -> usize {
    let src = cast::<String, Object, _, Tagged<String>>(TaggedObject::with_usize(raw_src));
    let dst = cast::<String, Object, _, Tagged<String>>(TaggedObject::with_usize(raw_dst));
    Intl::convert_one_byte_to_lower(src, dst).base.base.ptr()
}

impl ExternalReference {
    pub unsafe fn intl_convert_one_byte_to_lower() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(convert_one_byte_to_lower as unsafe fn(usize, usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn intl_to_latin1_lower_table() -> Self {
        let ptr = Intl::to_latin1_lower_table();
        Self::with_address(ptr.raw() as usize)
    }

    pub unsafe fn intl_ascii_collation_weights_l1() -> Self {
        let ptr = Intl::ascii_collation_weights_l1();
        Self::with_address(ptr.raw() as usize)
    }

    pub unsafe fn intl_ascii_collation_weights_l3() -> Self {
        let ptr = Intl::ascii_collation_weights_l3();
        Self::with_address(ptr.raw() as usize)
    }

    // DCHECK(CpuFeatures::initialized);
    pub unsafe fn cpu_features() -> Self { Self::with_address_void(CPU_FEATURES_SUPPORTED.p().cast()) }

    pub unsafe fn promise_hook_flags_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.promise_hook_flags_address())
    }

    pub unsafe fn compare_operation_feedback_transition_table() -> Self {
        Self::with_address(CompareOperationFeedback::get_transition_map_address())
    }

    pub unsafe fn compare_operation_feedback_encode_table() -> Self {
        Self::with_address(CompareOperationFeedback::get_feedback_encode_table_address())
    }

    pub unsafe fn binary_operation_feedback_transition_table() -> Self {
        Self::with_address(BinaryOperationFeedback::get_transition_map_address())
    }

    pub unsafe fn binary_operation_feedback_encode_table() -> Self {
        Self::with_address(BinaryOperationFeedback::get_feedback_encode_table_address())
    }

    pub unsafe fn promise_hook_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.promise_hook_address())
    }

    pub unsafe fn async_event_delegate_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.async_event_delegate_address())
    }

    pub unsafe fn debug_is_active_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.debug().is_active_address())
    }

    pub unsafe fn debug_hook_on_function_call_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.debug().hook_on_function_call_address())
    }

    pub unsafe fn runtime_function_table_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address_void(Runtime::runtime_function_table(isolate).cast())
    }
}

pub unsafe fn invalidate_prototype_chains_wrapper(raw_map: usize) -> usize {
    let map = cast::<Map, Object, _, Tagged<Map>>(TaggedObject::with_usize(raw_map));
    JSObject::invalidate_prototype_chains(map).base.base.ptr()
}

#[cfg(not(feature = "libv8.so"))]
impl ExternalReference {
    pub unsafe fn invalidate_prototype_chains_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(invalidate_prototype_chains_wrapper as unsafe fn(usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn modulo_double_double(x: f64, y: f64) -> f64 { modulo(x, y) }

impl ExternalReference {
    pub unsafe fn mod_two_doubles_operation() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address_with(modulo_double_double as unsafe fn(f64, f64) -> f64, rt::Signature::new(2, 0b11, true)),
            ExternalReferenceType::BUILTIN_FP_FP_CALL,
        ))
    }

    pub unsafe fn debug_suspended_generator_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.debug().suspended_generator_address())
    }

    pub unsafe fn context_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address_void(isolate.context_address().cast())
    }

    pub unsafe fn descriptor_lookup_cache_address(isolate: Ptr<Isolate>) -> Self {
        Self::with_address(isolate.descriptor_lookup_cache().entries_address())
    }

    pub unsafe fn call_enqueue_microtask_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(
                MicrotaskQueue::call_enqueue_microtask_plain as unsafe fn(*mut Isolate, isize, usize) -> usize,
            ),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }

    pub unsafe fn int64_mul_high_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(signed_mul_high64 as unsafe fn(isize, isize) -> isize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_load(address: isize) -> isize {
    atomic_load(Ptr::new(address as usize as *mut atomic<isize, __atomic_base<isize>>))
}

impl ExternalReference {
    pub unsafe fn atomic_pair_load_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(atomic_pair_load as unsafe fn(isize) -> isize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_store(address: isize, value_low: i32, value_high: i32) {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_store(Ptr::new(address as usize as *mut atomic<isize, __atomic_base<isize>>), value);
}

impl ExternalReference {
    pub unsafe fn atomic_pair_store_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(atomic_pair_store as unsafe fn(isize, i32, i32)),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_add(address: isize, value_low: i32, value_high: i32) -> isize {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_fetch_add(Ptr::new(address as usize as *mut atomic<isize, __atomic_base<isize>>), value)
}

impl ExternalReference {
    pub unsafe fn atomic_pair_add_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(atomic_pair_add as unsafe fn(isize, i32, i32) -> isize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_sub(address: isize, value_low: i32, value_high: i32) -> isize {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_fetch_sub(Ptr::new(address as usize as *mut atomic<isize, __atomic_base<isize>>), value)
}

impl ExternalReference {
    pub unsafe fn atomic_pair_sub_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(atomic_pair_sub as unsafe fn(isize, i32, i32) -> isize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_and(address: isize, value_low: i32, value_high: i32) -> isize {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_fetch_and(Ptr::new(address as usize as *mut atomic<isize, __atomic_base<isize>>), value)
}

impl ExternalReference {
    pub unsafe fn atomic_pair_and_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(atomic_pair_and as unsafe fn(isize, i32, i32) -> isize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_or(address: isize, value_low: i32, value_high: i32) -> isize {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_fetch_or(Ptr::new(address as usize as *mut atomic<isize, __atomic_base<isize>>), value)
}

impl ExternalReference {
    pub unsafe fn atomic_pair_or_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(atomic_pair_or as unsafe fn(isize, i32, i32) -> isize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_xor(address: isize, value_low: i32, value_high: i32) -> isize {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_fetch_xor(Ptr::new(address as usize as *mut atomic<isize, __atomic_base<isize>>), value)
}

impl ExternalReference {
    pub unsafe fn atomic_pair_xor_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(atomic_pair_xor as unsafe fn(isize, i32, i32) -> isize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_exchange(address: isize, value_low: i32, value_high: i32) -> isize {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_exchange(Ptr::new(address as usize as *mut atomic<isize, __atomic_base<isize>>), value)
}

impl ExternalReference {
    pub unsafe fn atomic_pair_exchange_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(atomic_pair_exchange as unsafe fn(isize, i32, i32) -> isize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_compare_exchange(
    address: isize,
    old_value_low: i32,
    old_value_high: i32,
    new_value_low: i32,
    new_value_high: i32,
) -> usize {
    let mut old_value = ((old_value_high as usize) << 32) | (old_value_low & -1) as u32 as usize;
    let new_value = ((new_value_high as usize) << 32) | (new_value_low & -1) as u32 as usize;
    atomic_compare_exchange_strong(
        Ptr::new(address as usize as *mut atomic<usize, __atomic_base<usize>>),
        old_value.p(),
        new_value,
    );
    old_value
}

impl ExternalReference {
    pub unsafe fn atomic_pair_compare_exchange_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(atomic_pair_compare_exchange as unsafe fn(isize, i32, i32, i32, i32) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn enter_context_wrapper(hsi: Ptr<HandleScopeImplementer>, raw_context: usize) -> i32 {
    let context = cast::<NativeContext, Object, _, Tagged<NativeContext>>(TaggedObject::with_usize(raw_context));
    hsi.enter_context(context);
    0
}

pub unsafe fn enter_context_wrapper_plain(p0: *mut HandleScopeImplementer, p1: usize) -> i32 {
    enter_context_wrapper(Ptr::new(p0), p1)
}

impl ExternalReference {
    pub unsafe fn call_enter_context_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(enter_context_wrapper_plain as unsafe fn(*mut HandleScopeImplementer, usize) -> i32),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn eq(lhs: ExternalReference, rhs: ExternalReference) -> bool { lhs.raw() == rhs.raw() }

rt::forward!(ExternalReference as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq);

pub unsafe fn ne(lhs: ExternalReference, rhs: ExternalReference) -> bool { !eq(lhs, rhs) }

pub unsafe fn hash_value(reference: ExternalReference) -> usize {
    if V8_FLAGS.predictable.to_value() {
        // Avoid ASLR non-determinism in predictable mode. For this, just take the
        // lowest 12 bit corresponding to a 4K page size.
        return rt::zeroed!(hash<usize>).call(reference.raw() & 0xfff);
    }
    rt::zeroed!(hash<usize>).call(reference.raw())
}

rt::forward!(ExternalReference as HashValueWithId: hash_value(reference: Self) -> usize = hash_value);

#[inline]
pub unsafe fn get_name_of_isolate_field_id(id: IsolateFieldId) -> Ptr<i8> {
    match id {
        IsolateFieldId::CageBase => c"cage_base".p(),
        IsolateFieldId::StackGuard => c"stack_guard".p(),
        IsolateFieldId::IsMarkingFlag => c"is_marking_flag".p(),
        IsolateFieldId::IsMarkingFlagPadding => c"is_marking_flag_padding".p(),
        IsolateFieldId::IsSharedSpaceIsolateFlag => c"is_shared_space_isolate_flag".p(),
        IsolateFieldId::UsesSharedHeapFlag => c"uses_shared_heap_flag".p(),
        IsolateFieldId::ExecutionMode => c"execution_mode".p(),
        IsolateFieldId::StackIsIterable => c"stack_is_iterable".p(),
        IsolateFieldId::ErrorMessageParam => c"error_message_param".p(),
        IsolateFieldId::HasLazyClosures => c"has_lazy_closures".p(),
        IsolateFieldId::TablesAlignmentPadding => c"tables_alignment_padding".p(),
        IsolateFieldId::RegExpStaticResultOffsetsVector => c"regexp_static_result_offsets_vector".p(),
        IsolateFieldId::BuiltinTier0EntryTable => c"builtin_tier0_entry_table".p(),
        IsolateFieldId::BuiltinsTier0Table => c"builtin_tier0_table".p(),
        IsolateFieldId::NewAllocationInfo => c"new_allocation_info".p(),
        IsolateFieldId::OldAllocationInfo => c"old_allocation_info".p(),
        IsolateFieldId::LastYoungAllocation => c"last_young_allocation".p(),
        IsolateFieldId::KkFastCCallAlignmentPaddingOffset => c"fast_c_call_alignment_padding".p(),
        IsolateFieldId::FastCCallCallerPC => c"fast_c_call_caller_pc".p(),
        IsolateFieldId::FastCCallCallerFP => c"fast_c_call_caller_fp".p(),
        IsolateFieldId::FastApiCallTarget => c"fast_api_call_target".p(),
        IsolateFieldId::LongTaskStatsCounter => c"long_task_stats_counter".p(),
        IsolateFieldId::ThreadLocalTop => c"thread_local_top".p(),
        IsolateFieldId::HandleScopeData => c"handle_scope_data".p(),
        IsolateFieldId::HandleScopeImplementer => c"handle_scope_implementer".p(),
        IsolateFieldId::EmbedderData => c"embedder_data".p(),
        IsolateFieldId::ExternalPointerTable => c"external_pointer_table".p(),
        IsolateFieldId::SharedExternalPointerTable => c"shared_external_pointer_table".p(),
        IsolateFieldId::CppHeapPointerTable => c"cpp_heap_pointer_table".p(),
        IsolateFieldId::TrustedCageBase => c"trusted_cage_base".p(),
        IsolateFieldId::TrustedPointerTable => c"trusted_pointer_table".p(),
        IsolateFieldId::SharedTrustedPointerTable => c"shared_trusted_pointer_table".p(),
        IsolateFieldId::TrustedPointerPublishingScope => c"trusted_pointer_publishing_scope".p(),
        IsolateFieldId::JSDispatchTable => c"js_dispatch_table".p(),
        IsolateFieldId::ApiCallbackThunkArgument => c"api_callback_thunk_argument".p(),
        IsolateFieldId::RegexpExecVectorArgument => c"regexp_exec_vector_argument".p(),
        IsolateFieldId::ContinuationPreservedEmbedderData => c"continuation_preserved_embedder_data".p(),
        IsolateFieldId::CurrentMicrotaskQueue => c"current_microtask_queue".p(),
        IsolateFieldId::CurrentMicrotaskNativeContext => c"current_microtask_native_context".p(),
        IsolateFieldId::AllocationSiteCache => c"allocation_site_cache".p(),
        IsolateFieldId::RootsTable => c"roots_table".p(),
        IsolateFieldId::ExternalReferenceTable => c"external_reference_table".p(),
        IsolateFieldId::BuiltinEntryTable => c"builtin_entry_table".p(),
        IsolateFieldId::BuiltinTable => c"builtin_table".p(),
        IsolateFieldId::ActiveStack => c"active_stack".p(),
        IsolateFieldId::ActiveSuspender => c"active_suspender".p(),
        IsolateFieldId::DateCacheStamp => c"date_cache_stamp".p(),
        IsolateFieldId::IsDateCacheUsed => c"is_date_cache_used".p(),
        IsolateFieldId::DebugHookOnFunctionCall => c"debug_hook_on_function_call".p(),
        IsolateFieldId::DefaultLocaleMayRequireSpecialCaseMapping => {
            c"default_locale_may_require_special_case_mapping".p()
        }
        IsolateFieldId::RawArgumentsPadding => c"raw_arguments_padding".p(),
        IsolateFieldId::RawArguments => c"raw_arguments".p(),
        IsolateFieldId::StressDeoptCount => c"stress_deopt_count".p(),
        IsolateFieldId::CpuFeatures => c"cpu_features".p(),
        IsolateFieldId::IsolateAddress => c"isolate_address".p(),
        IsolateFieldId::Context => c"context".p(),
        IsolateFieldId::LastEnteredContext => c"last_entered_context".p(),
        IsolateFieldId::Exception => c"exception".p(),
        IsolateFieldId::PendingMessage => c"pending_message".p(),
        IsolateFieldId::TopmostScriptHavingContext => c"topmost_script_having_context".p(),
        IsolateFieldId::CEntryFP => c"c_entry_fp".p(),
        IsolateFieldId::Handler => c"handler".p(),
        IsolateFieldId::CFunction => c"c_function".p(),
        IsolateFieldId::PendingHandlerContext => c"pending_handler_context".p(),
        IsolateFieldId::PendingHandlerEntrypoint => c"pending_handler_entrypoint".p(),
        IsolateFieldId::PendingHandlerConstantPool => c"pending_handler_constant_pool".p(),
        IsolateFieldId::PendingHandlerFP => c"pending_handler_fp".p(),
        IsolateFieldId::PendingHandlerSP => c"pending_handler_sp".p(),
        IsolateFieldId::NumFramesAbovePendingHandler => c"num_frames_above_pending_handler".p(),
        IsolateFieldId::IsOnCentralStackFlag => c"is_on_central_stack_flag".p(),
        IsolateFieldId::CentralStackSP => c"central_stack_sp".p(),
        IsolateFieldId::CentralStackLimit => c"central_stack_limit".p(),
        IsolateFieldId::JSEntrySP => c"js_entry_sp".p(),
        IsolateFieldId::HandleScopeLevel => c"handle_scope_level".p(),
        IsolateFieldId::HandleScopeNext => c"handle_scope_next".p(),
        IsolateFieldId::HandleScopeLimit => c"handle_scope_limit".p(),
        IsolateFieldId::EnteredContextCount => c"entered_context_count".p(),
        IsolateFieldId::EnteredContextCapacity => c"entered_context_capacity".p(),
        IsolateFieldId::EnteredContextData => c"entered_context_data".p(),
        IsolateFieldId::NewAllocationInfoStart => c"new_allocation_info_start".p(),
        IsolateFieldId::NewAllocationInfoTop => c"new_allocation_info_top".p(),
        IsolateFieldId::NewAllocationInfoLimit => c"new_allocation_info_limit".p(),
        IsolateFieldId::OldAllocationInfoStart => c"old_allocation_info_start".p(),
        IsolateFieldId::OldAllocationInfoTop => c"old_allocation_info_top".p(),
        IsolateFieldId::OldAllocationInfoLimit => c"old_allocation_info_limit".p(),
        IsolateFieldId::JsLimit => c"jslimit".p(),
        IsolateFieldId::RealJsLimit => c"real_jslimit".p(),
        IsolateFieldId::NoHeapWriteInterruptRequest => c"no_heap_write_interrupt_request".p(),
    }
}

pub unsafe fn print_external_reference(os: Ptr<ostream>, reference: ExternalReference) -> Ptr<ostream> {
    os.shl_void(Ptr::new(reference.raw() as *mut rt::c_void));
    if reference.is_isolate_field_id() {
        print_str(
            print_str(print_str(os, c" <".p()), get_name_of_isolate_field_id(reference.get_isolate_field_id())),
            c">".p(),
        );
    } else {
        let fn_ = Runtime::function_for_entry(ExternalReference::unwrap_redirection(reference.address()));
        if !fn_.is_null() {
            print_str(print_str(print_str(os, c" <".p()), fn_.name), c".entry>".p());
        }
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<ExternalReference>: op_shl(os: Self, reference: ExternalReference) -> Self = print_external_reference);

pub unsafe fn abort_with_reason(reason: i32) {
    if is_valid_abort_reason(reason) {
        let message = get_abort_reason(AbortReason::from_raw(reason as u8));
        OS::print_error(c"abort: %s\n".p(), rt::va!(message));
    } else {
        OS::print_error(c"abort: <unknown reason: %d>\n".p(), rt::va!(reason));
    }
    OS::abort()
}

pub unsafe fn abort_with_sandbox_violation() {
    OS::print_error(c"\n## V8 sandbox violation detected!\n\n".p(), rt::va!());
    // We're reporting a sandbox violation so we must disable the sandbox crash
    // filter here (if it is enabled). Otherwise it will treat this crash as a
    // controlled/harmless crash and filter it.
    SandboxTesting::disable();
    // We must also update the abort mode so that OS::Abort() crashes. Otherwise
    // it would do a normal exit if sandbox testing/fuzzing mode is enabled.
    *G_ABORT_MODE.p().m() = AbortMode::Default;
    OS::abort()
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/codegen/external_reference.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
