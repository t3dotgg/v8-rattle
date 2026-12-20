// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/external-reference.cc, src/codegen/external-reference.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::cppgc::allocation::{AdditionalBytes, MakeGarbageCollected_GCedBuffer};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_internal::{kFastApiExternalTypeTag, kNullAddress};
use crate::include::v8_primitive::Boolean;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::Intercepted;
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::{atomic_isize, atomic_usize};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::stdio::printf_plain;
use crate::lib::string::memchr_void_ptr_i32_usize_de366;
use crate::src::api::api::{
    ApiFunction, InvokeAccessorGetterCallback_plain, InvokeFunctionCallbackGeneric, InvokeFunctionCallbackOptimized,
    InvokeNamedInterceptorGetterCallback_plain, InvokeNamedInterceptorSetterCallback_plain,
};
use crate::src::base::abort_mode::{abort_mode, g_abort_mode};
use crate::src::base::atomicops::{Relaxed_Memcpy, Relaxed_Memmove};
use crate::src::base::bits::{CountTrailingZeros_usize_64, SignedMulHigh64};
use crate::src::base::hashing::hash;
use crate::src::base::ieee754::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, exp, expm1, log, log10, log1p, log2, sin, sinh, tan,
    tanh,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::platform::platform::OS;
use crate::src::codegen::assembler::{CpuFeatures_supported_, CpuFeatures_supports_cetss_, CpuFeatures_supports_simd_128_};
use crate::src::codegen::bailout_reason::{AbortReason, GetAbortReason, IsValidAbortReason};
use crate::src::common::globals::{
    BinaryOperationFeedback, CallApiCallbackMode, CompareOperationFeedback, DeoptimizeKind, call_api_callback_mode,
    kHoleNanInt64,
};
use crate::src::copies::base::bits::{CountPopulation_u32, CountPopulation_usize, CountTrailingZeros_u32_32};
use crate::src::copies::lib::__atomic::atomic::{
    atomic_compare_exchange_strong_usize, atomic_exchange_isize, atomic_fetch_add_isize, atomic_fetch_and_isize_0,
    atomic_fetch_or_isize_0, atomic_fetch_sub_isize, atomic_fetch_xor_isize_0, atomic_load_isize, atomic_store_isize,
};
use crate::src::debug::debug::Debug;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::futex_emulation::FutexEmulation;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::{IsolateFieldId, isolate_field_id, kNumIsolateFieldIds};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::ic::stub_cache::SCTableReference;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::interpreter::interpreter::Interpreter;
use crate::src::logging::counters::StatsCounter;
use crate::src::logging::tracing_flags::TracingFlags_runtime_stats;
use crate::src::numbers::conversions::DoubleToFloat16;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::numbers::ieee754::pow;
use crate::src::numbers::math_random::MathRandom;
use crate::src::objects::bigint::{
    MutableBigInt_AbsoluteAddAndCanonicalize, MutableBigInt_AbsoluteDivAndCanonicalize,
    MutableBigInt_AbsoluteModAndCanonicalize, MutableBigInt_AbsoluteMulAndCanonicalize,
    MutableBigInt_AbsoluteSubAndCanonicalize, MutableBigInt_BitwiseAndNegNegAndCanonicalize,
    MutableBigInt_BitwiseAndPosNegAndCanonicalize, MutableBigInt_BitwiseAndPosPosAndCanonicalize,
    MutableBigInt_BitwiseOrNegNegAndCanonicalize, MutableBigInt_BitwiseOrPosNegAndCanonicalize,
    MutableBigInt_BitwiseOrPosPosAndCanonicalize, MutableBigInt_BitwiseXorNegNegAndCanonicalize,
    MutableBigInt_BitwiseXorPosNegAndCanonicalize, MutableBigInt_BitwiseXorPosPosAndCanonicalize,
    MutableBigInt_LeftShiftAndCanonicalize, MutableBigInt_RightShiftAndCanonicalize, RightShiftResultLength,
};
use crate::src::objects::casting::{
    SbxCast_BytecodeArray_3dec, SbxCast_Code_TrustedObject_Tagged,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::elements::{
    CopyFastNumberJSArrayElementsToTypedArray, CopyTypedArrayElementsSlice, CopyTypedArrayElementsToTypedArray,
};
use crate::src::objects::elements_kind::{
    TypedArrayAndRabGsabTypedArrayElementsKindShifts, TypedArrayAndRabGsabTypedArrayElementsKindSizes,
};
use crate::src::objects::heap_object::{IsExternalOneByteString, IsExternalTwoByteString};
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_objects::{JSDate, JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::object_type::CheckObjectType;
use crate::src::objects::objects::Object;
use crate::src::objects::ordered_hash_table::OrderedHashMap;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::simd::{ArrayIndexOfIncludesDouble, ArrayIndexOfIncludesSmiOrObject};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ExternalOneByteString, ExternalTwoByteString, String_};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::regexp::experimental::experimental::ExperimentalRegExp;
use crate::src::regexp::regexp::{RegExp, RegExp_CallOrigin, ResultsCache};
use crate::src::regexp::regexp_interpreter::IrregexpInterpreter;
use crate::src::regexp::regexp_macro_assembler::{NativeRegExpMacroAssembler, RegExpMacroAssembler};
use crate::src::regexp::regexp_result_vector::ResultVector;
use crate::src::regexp::regexp_stack::Stack;
use crate::src::regexp::x64::regexp_macro_assembler_x64::RegExpMacroAssemblerX64;
use crate::src::runtime::runtime::{Runtime, Runtime_Function, Runtime_FunctionId};
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::sandbox::{Sandbox, Sandbox_SandboxedPointerConstants};
use crate::src::sandbox::segmented_table::SegmentedTableBase;
use crate::src::sandbox::testing::SandboxTesting;
use crate::src::strings::string_search::{
    SearchStringRaw_const_u16_const_u16, SearchStringRaw_const_u16_const_u8, SearchStringRaw_const_u8_const_u16,
    SearchStringRaw_const_u8_const_u8,
};
use crate::src::strings::unicode::Utf16;
use crate::src::utils::utils::{ComputeSeededHash, Modulo};
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_code_pointer_table::GetProcessWideWasmCodePointerTable;
use crate::src::wasm::wasm_external_refs::{
    array_copy_wrapper, array_fill_wrapper, cont_bind, data_drop_wrapper, f16x8_abs_wrapper, f16x8_add_wrapper,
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
    grow_stack, i16x8_sconvert_f16x8_wrapper, i16x8_uconvert_f16x8_wrapper, int64_to_float32_wrapper,
    int64_to_float64_wrapper, memory_copy_wrapper, memory_fill_wrapper, memory_init_wrapper, resume_jspi_stack,
    resume_wasmfx_stack, retire_stack, return_jspi_stack, return_wasmfx_stack, shrink_stack, start_stack,
    suspend_stack, suspend_wasmfx_stack, suspender_has_js_frames, switch_from_the_central_stack,
    switch_from_the_central_stack_for_js, switch_to_the_central_stack, switch_to_the_central_stack_for_js,
    switch_wasmfx_stack, uint64_to_float32_wrapper, uint64_to_float64_wrapper, wasm_int128_add_wrapper,
    wasm_int128_sub_wrapper, wasm_int64_mul_wide_s_wrapper, wasm_int64_mul_wide_u_wrapper, wasmfx_set_wasm_code,
    word32_rol_wrapper, word32_ror_wrapper, word64_rol_wrapper, word64_ror_wrapper,
};
use crate::src::wasm::wasm_js::{
    WebAssemblyCompile, WebAssemblyExceptionGetArg, WebAssemblyExceptionGetStack, WebAssemblyExceptionIs,
    WebAssemblyGlobalGetValue, WebAssemblyGlobalSetValue, WebAssemblyGlobalValueOf, WebAssemblyInstanceGetExports,
    WebAssemblyInstantiate, WebAssemblyMemoryGetBuffer, WebAssemblyMemoryGrow, WebAssemblyMemoryMapDescriptor,
    WebAssemblyMemoryMapDescriptorMap, WebAssemblyMemoryMapDescriptorUnmap, WebAssemblyMemoryToFixedLengthBuffer,
    WebAssemblyMemoryToResizableBuffer, WebAssemblyModuleCustomSections, WebAssemblyModuleExports,
    WebAssemblyModuleImports, WebAssemblyTableGet, WebAssemblyTableGetLength, WebAssemblyTableGrow,
    WebAssemblyTableSet, WebAssemblyValidate,
};
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;

// -----------------------------------------------------------------------------
// Common double constants.

pub const double_min_int_constant: f64 = -2147483648.0;

pub static double_min_int_constant_: rt::Const<f64> = rt::Const::new(double_min_int_constant);

pub const double_one_half_constant: f64 = 0.5;

pub static double_one_half_constant_: rt::Const<f64> = rt::Const::new(double_one_half_constant);

pub const double_the_hole_nan_constant: usize = kHoleNanInt64;

pub static double_the_hole_nan_constant_: rt::Const<usize> = rt::Const::new(double_the_hole_nan_constant);

pub const double_uint32_bias_constant: f64 = 4294967296.0;

pub static double_uint32_bias_constant_: rt::Const<f64> = rt::Const::new(double_uint32_bias_constant);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_77 {
    pub a: u16,
    pub b: u16,
    pub c: u16,
    pub d: u16,
    pub e: u16,
    pub f: u16,
    pub g: u16,
    pub h: u16,
}

pub const fp16_absolute_constant: Struct_77 =
    Struct_77 { a: 0x7FFF, b: 0x7FFF, c: 0x7FFF, d: 0x7FFF, e: 0x7FFF, f: 0x7FFF, g: 0x7FFF, h: 0x7FFF };

pub static fp16_absolute_constant_: rt::Const<Struct_77> = rt::Const::new(fp16_absolute_constant);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_89 {
    pub a: u16,
    pub b: u16,
    pub c: u16,
    pub d: u16,
    pub e: u16,
    pub f: u16,
    pub g: u16,
    pub h: u16,
}

pub const fp16_negate_constant: Struct_89 =
    Struct_89 { a: 0x8000, b: 0x8000, c: 0x8000, d: 0x8000, e: 0x8000, f: 0x8000, g: 0x8000, h: 0x8000 };

pub static fp16_negate_constant_: rt::Const<Struct_89> = rt::Const::new(fp16_negate_constant);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_101 {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

pub const float_absolute_constant: Struct_101 =
    Struct_101 { a: 0x7FFFFFFF, b: 0x7FFFFFFF, c: 0x7FFFFFFF, d: 0x7FFFFFFF };

pub static float_absolute_constant_: rt::Const<Struct_101> = rt::Const::new(float_absolute_constant);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_108 {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

pub const float_negate_constant: Struct_108 = Struct_108 { a: 0x80000000, b: 0x80000000, c: 0x80000000, d: 0x80000000 };

pub static float_negate_constant_: rt::Const<Struct_108> = rt::Const::new(float_negate_constant);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_115 {
    pub a: usize,
    pub b: usize,
}

pub const double_absolute_constant: Struct_115 = Struct_115 { a: 0x7FFFFFFFFFFFFFFF, b: 0x7FFFFFFFFFFFFFFF };

pub static double_absolute_constant_: rt::Const<Struct_115> = rt::Const::new(double_absolute_constant);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_121 {
    pub a: usize,
    pub b: usize,
}

pub const double_negate_constant: Struct_121 = Struct_121 { a: 0x8000000000000000, b: 0x8000000000000000 };

pub static double_negate_constant_: rt::Const<Struct_121> = rt::Const::new(double_negate_constant);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_127 {
    pub a: usize,
    pub b: usize,
}

pub const wasm_i8x16_swizzle_mask: Struct_127 = Struct_127 { a: 0x70707070_70707070, b: 0x70707070_70707070 };

pub static wasm_i8x16_swizzle_mask_: rt::Const<Struct_127> = rt::Const::new(wasm_i8x16_swizzle_mask);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_133 {
    pub a: usize,
    pub b: usize,
}

pub const wasm_i8x16_popcnt_mask: Struct_133 = Struct_133 { a: 0x03020201_02010100, b: 0x04030302_03020201 };

pub static wasm_i8x16_popcnt_mask_: rt::Const<Struct_133> = rt::Const::new(wasm_i8x16_popcnt_mask);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_139 {
    pub a: usize,
    pub b: usize,
}

pub const wasm_i8x16_splat_0x01: Struct_139 = Struct_139 { a: 0x01010101_01010101, b: 0x01010101_01010101 };

pub static wasm_i8x16_splat_0x01_: rt::Const<Struct_139> = rt::Const::new(wasm_i8x16_splat_0x01);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_145 {
    pub a: usize,
    pub b: usize,
}

pub const wasm_i8x16_splat_0x0f: Struct_145 = Struct_145 { a: 0x0F0F0F0F_0F0F0F0F, b: 0x0F0F0F0F_0F0F0F0F };

pub static wasm_i8x16_splat_0x0f_: rt::Const<Struct_145> = rt::Const::new(wasm_i8x16_splat_0x0f);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_151 {
    pub a: usize,
    pub b: usize,
}

pub const wasm_i8x16_splat_0x33: Struct_151 = Struct_151 { a: 0x33333333_33333333, b: 0x33333333_33333333 };

pub static wasm_i8x16_splat_0x33_: rt::Const<Struct_151> = rt::Const::new(wasm_i8x16_splat_0x33);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_157 {
    pub a: usize,
    pub b: usize,
}

pub const wasm_i8x16_splat_0x55: Struct_157 = Struct_157 { a: 0x55555555_55555555, b: 0x55555555_55555555 };

pub static wasm_i8x16_splat_0x55_: rt::Const<Struct_157> = rt::Const::new(wasm_i8x16_splat_0x55);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_163 {
    pub a: usize,
    pub b: usize,
}

pub const wasm_i16x8_splat_0x0001: Struct_163 = Struct_163 { a: 0x00010001_00010001, b: 0x00010001_00010001 };

pub static wasm_i16x8_splat_0x0001_: rt::Const<Struct_163> = rt::Const::new(wasm_i16x8_splat_0x0001);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_169 {
    pub a: usize,
    pub b: usize,
}

pub const wasm_f64x2_convert_low_i32x4_u_int_mask: Struct_169 =
    Struct_169 { a: 0x4330000043300000, b: 0x4330000043300000 };

pub static wasm_f64x2_convert_low_i32x4_u_int_mask_: rt::Const<Struct_169> =
    rt::Const::new(wasm_f64x2_convert_low_i32x4_u_int_mask);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_175 {
    pub a: usize,
    pub b: usize,
}

pub const wasm_double_2_power_52: Struct_175 = Struct_175 { a: 0x4330000000000000, b: 0x4330000000000000 };

pub static wasm_double_2_power_52_: rt::Const<Struct_175> = rt::Const::new(wasm_double_2_power_52);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_181 {
    pub a: usize,
    pub b: usize,
}

pub const wasm_int32_max_as_double: Struct_181 = Struct_181 { a: 0x41dfffffffc00000, b: 0x41dfffffffc00000 };

pub static wasm_int32_max_as_double_: rt::Const<Struct_181> = rt::Const::new(wasm_int32_max_as_double);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_187 {
    pub a: usize,
    pub b: usize,
}

pub const wasm_uint32_max_as_double: Struct_187 = Struct_187 { a: 0x41efffffffe00000, b: 0x41efffffffe00000 };

pub static wasm_uint32_max_as_double_: rt::Const<Struct_187> = rt::Const::new(wasm_uint32_max_as_double);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_194 {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

/// This is 2147483648.0, which is 1 more than INT32_MAX.
pub const wasm_int32_overflow_as_float: Struct_194 =
    Struct_194 { a: 0x4f00_0000, b: 0x4f00_0000, c: 0x4f00_0000, d: 0x4f00_0000 };

pub static wasm_int32_overflow_as_float_: rt::Const<Struct_194> = rt::Const::new(wasm_int32_overflow_as_float);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Struct_206 {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
    pub e: u32,
    pub f: u32,
    pub g: u32,
    pub h: u32,
}

pub static wasm_i32x8_int32_overflow_as_float: rt::Const<Struct_206> = rt::Const::new(Struct_206 {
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

    pub unsafe fn address(this: *const Self) -> usize {
        // If this CHECK triggers, then an ExternalReference gets created with an
        // IsolateFieldId where the root register is not available, and therefore
        // IsolateFieldIds cannot be used, or ExternalReferences with IsolateFieldIds
        // don't get supported yet and support should be added.
        rt::check!(!(*this).IsIsolateFieldId(), V8_Fatal, c"!IsIsolateFieldId()");
        (*this).raw_
    }

    pub unsafe fn offset_from_root_register(this: *const Self) -> i32 {
        rt::check!((*this).IsIsolateFieldId(), V8_Fatal, c"IsIsolateFieldId()");
        IsolateData::GetOffset((*this).GetIsolateFieldId())
    }
}

pub unsafe fn BuiltinCallTypeForResultSize(result_size: i32) -> ExternalReference_Type {
    match result_size {
        1 => return ExternalReference::BUILTIN_CALL,
        2 => return ExternalReference::BUILTIN_CALL_PAIR,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl ExternalReference {
    pub unsafe fn Create_ApiFunction_ptr(fun: *mut ApiFunction, type_: ExternalReference_Type) -> Self {
        Self::new_usize(Self::Redirect(ApiFunction::address(fun), type_))
    }

    /// The following version is used by JSCallReducer in the compiler
    /// to create a reference for a fast API call, with one or more
    /// overloads. In simulator builds, it additionally "registers"
    /// the overloads with the simulator to ensure it maintains a
    /// mapping of callable Address'es to a function signature, encoding
    /// GP and FP arguments.
    pub unsafe fn Create_Isolate_ptr(
        isolate: *mut Isolate,
        fun: *mut ApiFunction,
        type_: ExternalReference_Type,
        c_functions: *mut usize,
        c_signatures: *const *const CFunctionInfo,
        num_functions: u32,
    ) -> Self {
        Self::new_usize(Self::Redirect(ApiFunction::address(fun), type_))
    }

    pub unsafe fn Create(id: Runtime_FunctionId) -> Self { Self::Create_Function_ptr(Runtime::FunctionForId(id)) }

    pub unsafe fn Create_Function_ptr(f: *const Runtime_Function) -> Self {
        Self::new_usize(Self::Redirect((*f).entry, BuiltinCallTypeForResultSize((*f).result_size as i32)))
    }

    pub unsafe fn Create_usize(address: usize, type_: ExternalReference_Type) -> Self {
        Self::new_usize(Self::Redirect(address, type_))
    }

    pub unsafe fn isolate_address_Isolate_ptr(isolate: *mut Isolate) -> Self {
        Self::new_void_ptr(isolate as *mut rt::c_void)
    }

    pub unsafe fn isolate_address() -> Self { Self::new_IsolateFieldId(isolate_field_id::kIsolateAddress) }

    pub unsafe fn sandbox_base_address() -> Self { Self::new_usize(Sandbox::base_address(Sandbox::current())) }

    pub unsafe fn sandbox_end_address() -> Self { Self::new_usize(Sandbox::end_address(Sandbox::current())) }

    pub unsafe fn sandboxed_mode_pkey_mask_address() -> Self { Self::new_usize(kNullAddress) }

    pub unsafe fn empty_backing_store_buffer() -> Self {
        Self::new_usize(Sandbox_SandboxedPointerConstants::empty_backing_store_buffer_address(Sandbox::constants(
            Sandbox::current(),
        )))
    }

    pub unsafe fn memory_chunk_metadata_table_address() -> Self {
        Self::new_usize(MemoryChunk::MetadataTableAddress() as usize)
    }

    pub unsafe fn js_dispatch_table_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(JSDispatchTable::base_address(Isolate::js_dispatch_table(isolate)))
    }

    pub unsafe fn interpreter_dispatch_table_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(Interpreter::dispatch_table_address(Isolate::interpreter(isolate)))
    }

    pub unsafe fn address_of_interpreter_entry_trampoline_instruction_start(isolate: *mut Isolate) -> Self {
        Self::new_usize(Interpreter::address_of_interpreter_entry_trampoline_instruction_start(Isolate::interpreter(
            isolate,
        )))
    }

    pub unsafe fn bytecode_size_table_address() -> Self { Self::new_usize(Bytecodes::bytecode_size_table_address()) }

    pub unsafe fn Create_StatsCounter_ptr(counter: *mut StatsCounter) -> Self {
        Self::new_usize(StatsCounter::GetInternalPointer(counter) as usize)
    }

    pub unsafe fn Create_IsolateFieldId_Isolate_ptr(id: IsolateFieldId, isolate: *mut Isolate) -> Self {
        Self::new_usize(IsolateData::GetAddress(Isolate::isolate_data(isolate), id))
    }

    pub unsafe fn Create_SCTableReference_ref(table_ref: *const SCTableReference) -> Self {
        Self::new_usize((*table_ref).address())
    }
}

pub unsafe fn fp64_to_fp16_raw_bits(input: f64) -> u32 { DoubleToFloat16(input) as u32 }

/// Since floating point parameters and return value are not supported
/// for C-linkage functions on 32bit architectures, we should use raw bits.
pub unsafe fn fp64_raw_bits_to_fp16_raw_bits_for_32bit_arch(hi: u32, lo: u32) -> u32 {
    let input = ((hi as usize) << 32) | lo as usize;
    DoubleToFloat16(base_bit_cast_T_144_2b5b3::<usize, f64>(&raw const input)) as u32
}

/// Since floating point parameters and return value are not supported
/// for C-linkage functions on 32bit architectures, we should use raw bits.
pub unsafe fn fp16_raw_bits_ieee_to_fp32_raw_bits(input: u32) -> u32 {
    let value = fp16_ieee_to_fp32_value(input as u16);
    base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const value)
}

impl ExternalReference {
    pub unsafe fn ieee754_fp64_raw_bits_to_fp16_raw_bits_for_32bit_arch() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(fp64_raw_bits_to_fp16_raw_bits_for_32bit_arch as unsafe fn(u32, u32) -> u32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn ieee754_fp64_to_fp16_raw_bits() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(fp64_to_fp16_raw_bits as unsafe fn(f64) -> u32, rt::Signature::new(1, 0b1, false)),
            Self::BUILTIN_INT_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_fp16_raw_bits_to_fp32_raw_bits() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(fp16_raw_bits_ieee_to_fp32_raw_bits as unsafe fn(u32) -> u32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn write_barrier_marking_from_code_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(WriteBarrier::MarkingFromCode as unsafe fn(usize, usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn write_barrier_trusted_pointer_marking_from_code_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(WriteBarrier::TrustedPointerMarkingFromCode as unsafe fn(usize, usize, usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn write_barrier_shared_marking_from_code_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(WriteBarrier::SharedMarkingFromCode as unsafe fn(usize, usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn shared_barrier_from_code_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(WriteBarrier::SharedFromCode as unsafe fn(usize, usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn insert_remembered_set_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(Heap::InsertIntoRememberedSetFromCode as unsafe fn(*mut MutablePage, usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn verify_skipped_write_barrier() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(Heap::VerifySkippedWriteBarrier as unsafe fn(usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn verify_skipped_trusted_write_barrier() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(Heap::VerifySkippedTrustedWriteBarrier as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }
}

/// Returns an smi if it needs to break, Code otherwise.
pub unsafe fn DebugBreakAtEntry(isolate: *mut Isolate, raw_sfi: usize) -> usize {
    let sfi = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
        Tagged_Object::new_usize(raw_sfi),
        SourceLocation::CurrentIfDebug(),
    );
    if Debug::BreakAtEntry(Isolate::debug(isolate), sfi) {
        Smi::zero().base.ptr()
    } else {
        SharedFunctionInfo::GetCode(sfi.op_arrow(), isolate).base.base.ptr()
    }
}

pub unsafe fn DebugGetCoverageInfo(isolate: *mut Isolate, raw_sfi: usize) -> usize {
    let sfi = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
        Tagged_Object::new_usize(raw_sfi),
        SourceLocation::CurrentIfDebug(),
    );
    let mut debug_info = Debug::TryGetDebugInfo(Isolate::debug(isolate), sfi);
    if debug_info.base.base.base.base.base.__Cr_has_value_const_bef97()
        && DebugInfo::HasCoverageInfo(
            (*__Cr_optional_15d95::<internal_Tagged_c3d49<DebugInfo>>::__Cr_value_f7c19(&raw mut debug_info))
                .op_arrow(),
        )
    {
        return DebugInfo::coverage_info(
            (*__Cr_optional_15d95::<internal_Tagged_c3d49<DebugInfo>>::__Cr_value_f7c19(&raw mut debug_info))
                .op_arrow(),
        )
        .base
        .base
        .ptr();
    }
    Smi::zero().base.ptr()
}

impl ExternalReference {
    pub unsafe fn debug_break_at_entry_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(DebugBreakAtEntry as unsafe fn(*mut Isolate, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn debug_get_coverage_info_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(DebugGetCoverageInfo as unsafe fn(*mut Isolate, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn delete_handle_scope_extensions() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(HandleScope::DeleteExtensions as unsafe fn(*mut Isolate)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn ephemeron_key_write_barrier_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(WriteBarrier::EphemeronKeyWriteBarrierFromCode as unsafe fn(usize, usize, *mut Isolate)),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn AllocateAndInitializeYoungExternalPointerTableEntry(isolate: *mut Isolate, pointer: usize) -> u32 {
    ExternalPointerTable::AllocateAndInitializeEntry(
        Isolate::external_pointer_table(isolate),
        Heap::young_external_pointer_space(Isolate::heap(isolate)),
        pointer,
        kFastApiExternalTypeTag,
    )
}

impl ExternalReference {
    pub unsafe fn allocate_and_initialize_young_external_pointer_table_entry() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(
                AllocateAndInitializeYoungExternalPointerTableEntry as unsafe fn(*mut Isolate, usize) -> u32,
            ),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn get_date_field_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(JSDate::GetField as unsafe fn(*mut Isolate, usize, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    #[inline(never)]
    pub unsafe fn runtime_function_table_address_for_unittests(isolate: *mut Isolate) -> Self {
        Self::runtime_function_table_address(isolate)
    }

    // Generated code calls C functions as C does, and ours want their arguments in other registers. So it gets the address of a stub, which hands
    // them on. The same function always has the same stub. What the function takes was told where its address was taken (rt::fn_address_with), so
    // the kind of the reference isn't needed. A simulator has its own way for that, and calls functions as C++ does.
    pub unsafe fn Redirect(external_function: usize, _type: ExternalReference_Type) -> usize {
        rt::stub(external_function)
    }

    /// Returns C function associated with given redirection trampoline for
    /// simulated builds.
    /// Returns the same address otherwise.
    pub unsafe fn UnwrapRedirection(redirection_trampoline: usize) -> usize {
        rt::function_of_stub(redirection_trampoline)
    }

    pub unsafe fn force_slow_path(isolate: *mut Isolate) -> Self {
        Self::new_void_ptr(Isolate::force_slow_path_address(isolate) as *mut rt::c_void)
    }

    pub unsafe fn new_deoptimizer_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(
                Deoptimizer::New as unsafe fn(usize, DeoptimizeKind, usize, i32, *mut Isolate) -> *mut Deoptimizer,
            ),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn compute_output_frames_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(Deoptimizer::ComputeOutputFrames as unsafe fn(*mut Deoptimizer)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_start_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(start_stack as unsafe fn(*mut Isolate, *mut StackMemory, usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_suspender_has_js_frames() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(suspender_has_js_frames as unsafe fn(*mut Isolate) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_suspend_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(suspend_stack as unsafe fn(*mut Isolate, *mut StackMemory, usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_resume_jspi_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(resume_jspi_stack as unsafe fn(*mut Isolate, *mut StackMemory, usize, usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_resume_wasmfx_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(resume_wasmfx_stack as unsafe fn(*mut Isolate, *mut StackMemory, usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_suspend_wasmfx_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(
                suspend_wasmfx_stack as unsafe fn(*mut Isolate, usize, usize, usize, usize, usize, usize, u32) -> usize,
                rt::Signature::new(8, 0, false),
            ),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_switch_wasmfx_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(
                switch_wasmfx_stack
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
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_return_jspi_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(return_jspi_stack as unsafe fn(*mut Isolate, *mut StackMemory)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_return_wasmfx_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(return_wasmfx_stack as unsafe fn(*mut Isolate, *mut StackMemory)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_retire_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(retire_stack as unsafe fn(*mut Isolate, *mut StackMemory)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasmfx_set_wasm_code() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(wasmfx_set_wasm_code as unsafe fn(*mut StackMemory, *mut WasmCode)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_cont_bind() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(cont_bind as unsafe fn(usize, *mut StackMemory, i32, u32)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_switch_to_the_central_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(switch_to_the_central_stack as unsafe fn(*mut Isolate, usize) -> isize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_switch_from_the_central_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(switch_from_the_central_stack as unsafe fn(*mut Isolate)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_switch_to_the_central_stack_for_js() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(switch_to_the_central_stack_for_js as unsafe fn(*mut Isolate, usize) -> isize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_switch_from_the_central_stack_for_js() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(switch_from_the_central_stack_for_js as unsafe fn(*mut Isolate)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_grow_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(grow_stack as unsafe fn(*mut Isolate, *mut rt::c_void, usize, usize, usize, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_shrink_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(shrink_stack as unsafe fn(*mut Isolate, *mut rt::c_void) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f32_trunc() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f32_trunc_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f32_floor() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f32_floor_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f32_ceil() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f32_ceil_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f32_nearest_int() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f32_nearest_int_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f64_trunc() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f64_trunc_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f64_floor() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f64_floor_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f64_ceil() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f64_ceil_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f64_nearest_int() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f64_nearest_int_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_int64_to_float32() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(int64_to_float32_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_uint64_to_float32() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(uint64_to_float32_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_int64_to_float64() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(int64_to_float64_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_uint64_to_float64() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(uint64_to_float64_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float32_to_int64() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(float32_to_int64_wrapper as unsafe fn(usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float32_to_uint64() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(float32_to_uint64_wrapper as unsafe fn(usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float64_to_int64() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(float64_to_int64_wrapper as unsafe fn(usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float64_to_uint64() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(float64_to_uint64_wrapper as unsafe fn(usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float32_to_int64_sat() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(float32_to_int64_sat_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float32_to_uint64_sat() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(float32_to_uint64_sat_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float64_to_int64_sat() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(float64_to_int64_sat_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float64_to_uint64_sat() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(float64_to_uint64_sat_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float16_to_float32() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(float16_to_float32_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float32_to_float16() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(float32_to_float16_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word32_ctz() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(CountTrailingZeros_u32_32 as unsafe fn(u32) -> u32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word64_ctz() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(CountTrailingZeros_usize_64 as unsafe fn(usize) -> u32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word32_popcnt() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(CountPopulation_u32 as unsafe fn(u32) -> u32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word64_popcnt() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(CountPopulation_usize as unsafe fn(usize) -> u32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word32_rol() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(word32_rol_wrapper as unsafe fn(u32, u32) -> u32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word32_ror() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(word32_ror_wrapper as unsafe fn(u32, u32) -> u32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word64_rol() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(word64_rol_wrapper as unsafe fn(usize, u32) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_word64_ror() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(word64_ror_wrapper as unsafe fn(usize, u32) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_int128_add() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(wasm_int128_add_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_int128_sub() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(wasm_int128_sub_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_int64_mul_wide_s() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(wasm_int64_mul_wide_s_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_int64_mul_wide_u() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(wasm_int64_mul_wide_u_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f64x2_ceil() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f64x2_ceil_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f64x2_floor() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f64x2_floor_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f64x2_trunc() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f64x2_trunc_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f64x2_nearest_int() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(f64x2_nearest_int_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f32x4_ceil() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f32x4_ceil_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f32x4_floor() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f32x4_floor_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f32x4_trunc() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f32x4_trunc_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f32x4_nearest_int() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(f32x4_nearest_int_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_abs() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_abs_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_neg() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_neg_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_sqrt() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_sqrt_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_ceil() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_ceil_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_floor() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_floor_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_trunc() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_trunc_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_nearest_int() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(f16x8_nearest_int_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_eq() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_eq_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_ne() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_ne_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_lt() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_lt_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_le() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_le_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_add() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_add_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_sub() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_sub_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_mul() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_mul_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_div() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_div_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_min() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_min_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_max() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_max_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_pmin() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_pmin_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_pmax() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_pmax_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_i16x8_sconvert_f16x8() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(i16x8_sconvert_f16x8_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_i16x8_uconvert_f16x8() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(i16x8_uconvert_f16x8_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_sconvert_i16x8() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(f16x8_sconvert_i16x8_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_uconvert_i16x8() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(f16x8_uconvert_i16x8_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f32x4_promote_low_f16x8() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(f32x4_promote_low_f16x8_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_demote_f32x4_zero() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(f16x8_demote_f32x4_zero_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_demote_f64x2_zero() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(f16x8_demote_f64x2_zero_wrapper as unsafe fn(usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_f16x8_qfma() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_qfma_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_f16x8_qfms() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(f16x8_qfms_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_data_drop() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(data_drop_wrapper as unsafe fn(usize, u32)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_memory_init() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(memory_init_wrapper as unsafe fn(usize, u32, usize, u32, u32, u32) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_memory_copy() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(memory_copy_wrapper as unsafe fn(usize, u32, u32, usize, usize, usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_memory_fill() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(memory_fill_wrapper as unsafe fn(usize, u32, usize, u8, usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_float64_pow() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(float64_pow_wrapper as unsafe fn(usize)), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_array_copy() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(array_copy_wrapper as unsafe fn(usize, u32, usize, u32, u32)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_array_fill() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(array_fill_wrapper as unsafe fn(usize, u32, u32, u32, u32, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn wasm_string_to_f64() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(flat_string_to_f64 as unsafe fn(usize) -> f64, rt::Signature::new(1, 0, true)),
            Self::BUILTIN_FP_POINTER_CALL,
        ))
    }
}

pub static futex_emulation_wake: rt::Const<Option<unsafe fn(*mut rt::c_void, u32) -> i32>> =
    rt::Const::new(Some(FutexEmulation::Wake_void_ptr));

impl ExternalReference {
    pub unsafe fn wasm_atomic_notify() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(*futex_emulation_wake.p()), Self::BUILTIN_CALL))
    }
}

pub static futex_emulation_waitqueue_wait: rt::Const<Option<unsafe fn(usize, u32) -> i32>> =
    rt::Const::new(Some(FutexEmulation::Wake));

impl ExternalReference {
    pub unsafe fn wasm_waitqueue_notify() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(*futex_emulation_waitqueue_wait.p()), Self::BUILTIN_CALL))
    }

    pub unsafe fn wasm_WebAssemblyCompile() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyCompile as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyExceptionGetArg() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyExceptionGetArg as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyExceptionGetStack() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyExceptionGetStack as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyExceptionIs() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyExceptionIs as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyGlobalGetValue() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyGlobalGetValue as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyGlobalSetValue() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyGlobalSetValue as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyGlobalValueOf() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyGlobalValueOf as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyInstanceGetExports() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyInstanceGetExports as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyInstantiate() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyInstantiate as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyMemoryGetBuffer() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyMemoryGetBuffer as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyMemoryGrow() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyMemoryGrow as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyMemoryMapDescriptor() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyMemoryMapDescriptor as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyMemoryMapDescriptorMap() -> Self {
        Self::new_usize(rt::fn_address(
            WebAssemblyMemoryMapDescriptorMap as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_WebAssemblyMemoryMapDescriptorUnmap() -> Self {
        Self::new_usize(rt::fn_address(
            WebAssemblyMemoryMapDescriptorUnmap as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_WebAssemblyMemoryToFixedLengthBuffer() -> Self {
        Self::new_usize(rt::fn_address(
            WebAssemblyMemoryToFixedLengthBuffer as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_WebAssemblyMemoryToResizableBuffer() -> Self {
        Self::new_usize(rt::fn_address(
            WebAssemblyMemoryToResizableBuffer as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_WebAssemblyModuleCustomSections() -> Self {
        Self::new_usize(rt::fn_address(
            WebAssemblyModuleCustomSections as unsafe fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_WebAssemblyModuleExports() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyModuleExports as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyModuleImports() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyModuleImports as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyTableGet() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyTableGet as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyTableGetLength() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyTableGetLength as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyTableGrow() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyTableGrow as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyTableSet() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyTableSet as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_WebAssemblyValidate() -> Self {
        Self::new_usize(rt::fn_address(WebAssemblyValidate as unsafe fn(*const FunctionCallbackInfo<Value>)))
    }

    pub unsafe fn wasm_code_pointer_table() -> Self {
        Self::new_usize(SegmentedTableBase::base(GetProcessWideWasmCodePointerTable() as *const SegmentedTableBase))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedBuffer {
    pub _empty: u8,
}

pub unsafe fn allocate_buffer_impl(isolate: *mut Isolate, size: u32) -> *mut rt::c_void {
    let result = MakeGarbageCollected_GCedBuffer(
        CppHeap::GetAllocationHandle(Heap::cpp_heap(Isolate::heap(isolate))),
        AdditionalBytes::new(size),
    ) as *mut rt::c_void;
    rt::check!(!result.is_null(), V8_Fatal, c"(result) != nullptr");
    result
}

impl ExternalReference {
    pub unsafe fn allocate_buffer() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(allocate_buffer_impl as unsafe fn(*mut Isolate, u32) -> *mut rt::c_void),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn isolate_root(isolate: *mut Isolate) -> Self { Self::new_usize(Isolate::isolate_root(isolate)) }

    pub unsafe fn address_of_jslimit(isolate: *mut Isolate) -> Self {
        let address = StackGuard::address_of_jslimit(Isolate::stack_guard(isolate));
        // For efficient generated code, this should be root-register-addressable.
        Self::new_usize(address)
    }

    pub unsafe fn address_of_no_heap_write_interrupt_request(isolate: *mut Isolate) -> Self {
        let address = StackGuard::address_of_interrupt_request(
            Isolate::stack_guard(isolate),
            stack_guard_interrupt_level::kNoHeapWrites,
        );
        // For efficient generated code, this should be root-register-addressable.
        Self::new_usize(address)
    }

    pub unsafe fn address_of_real_jslimit(isolate: *mut Isolate) -> Self {
        let address = StackGuard::address_of_real_jslimit(Isolate::stack_guard(isolate));
        // For efficient generated code, this should be root-register-addressable.
        Self::new_usize(address)
    }

    pub unsafe fn heap_is_marking_flag_address(isolate: *mut Isolate) -> Self {
        Self::new_void_ptr(Heap::IsMarkingFlagAddress(Isolate::heap(isolate)) as *mut rt::c_void)
    }

    pub unsafe fn is_shared_space_isolate_flag_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(IsolateData::is_shared_space_isolate_flag_address(Isolate::isolate_data(isolate)))
    }

    pub unsafe fn last_young_allocation_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(IsolateData::last_young_allocation_address(Isolate::isolate_data(isolate)))
    }

    pub unsafe fn array_buffer_max_allocation_address(isolate: *mut Isolate) -> Self {
        Self::new_void_ptr(Isolate::array_buffer_max_size_address(isolate) as *mut rt::c_void)
    }

    pub unsafe fn handle_scope_level_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(HandleScope::current_level_address(isolate))
    }

    pub unsafe fn handle_scope_next_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(HandleScope::current_next_address(isolate))
    }

    pub unsafe fn handle_scope_limit_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(HandleScope::current_limit_address(isolate))
    }

    pub unsafe fn exception_address(isolate: *mut Isolate) -> Self {
        Self::new_void_ptr(Isolate::exception_address(isolate) as *mut rt::c_void)
    }

    pub unsafe fn address_of_pending_message(isolate: *mut Isolate) -> Self {
        Self::new_void_ptr(Isolate::pending_message_address(isolate) as *mut rt::c_void)
    }

    pub unsafe fn address_of_pending_message_LocalIsolate_ptr(local_isolate: *mut LocalIsolate) -> Self {
        Self::new_void_ptr(LocalIsolate::pending_message_address(local_isolate) as *mut rt::c_void)
    }

    pub unsafe fn abort_with_reason() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(abort_with_reason as unsafe fn(i32)), Self::BUILTIN_CALL))
    }

    pub unsafe fn abort_with_sandbox_violation() -> Self {
        Self::new_usize(Self::Redirect(rt::fn_address(abort_with_sandbox_violation as unsafe fn()), Self::BUILTIN_CALL))
    }

    pub unsafe fn address_of_min_int() -> Self { Self::new_usize(double_min_int_constant_.p() as usize) }

    pub unsafe fn address_of_mock_arraybuffer_allocator_flag() -> Self {
        Self::new_void_ptr(&raw mut (*v8_flags.p()).mock_arraybuffer_allocator as *mut rt::c_void)
    }

    /// TODO(jgruber): Update the other extrefs pointing at v8_flags. addresses to be
    /// called address_of_FLAG_foo (easier grep-ability).
    pub unsafe fn address_of_log_or_trace_osr() -> Self {
        Self::new_void_ptr(&raw mut (*v8_flags.p()).log_or_trace_osr as *mut rt::c_void)
    }

    pub unsafe fn address_of_builtin_subclassing_flag() -> Self {
        Self::new_void_ptr(&raw mut (*v8_flags.p()).builtin_subclassing as *mut rt::c_void)
    }

    pub unsafe fn address_of_js_pr_3883_flag() -> Self {
        Self::new_void_ptr(&raw mut (*v8_flags.p()).js_pr_3883 as *mut rt::c_void)
    }

    pub unsafe fn address_of_runtime_stats_flag() -> Self {
        Self::new_void_ptr(TracingFlags_runtime_stats.p() as *mut rt::c_void)
    }

    pub unsafe fn address_of_track_array_buffer_views_flag() -> Self {
        Self::new_void_ptr(&raw mut (*v8_flags.p()).track_array_buffer_views as *mut rt::c_void)
    }

    pub unsafe fn additive_safe_int_feedback_flag() -> Self {
        Self::new_void_ptr(&raw mut (*v8_flags.p()).additive_safe_int_feedback as *mut rt::c_void)
    }

    pub unsafe fn address_of_load_from_stack_count(function_name: *const i8) -> Self {
        Self::new_usize(Isolate::load_from_stack_count_address(function_name))
    }

    pub unsafe fn address_of_store_to_stack_count(function_name: *const i8) -> Self {
        Self::new_usize(Isolate::store_to_stack_count_address(function_name))
    }

    pub unsafe fn address_of_one_half() -> Self { Self::new_usize(double_one_half_constant_.p() as usize) }

    pub unsafe fn address_of_the_hole_nan() -> Self { Self::new_usize(double_the_hole_nan_constant_.p() as usize) }

    pub unsafe fn address_of_uint32_bias() -> Self { Self::new_usize(double_uint32_bias_constant_.p() as usize) }

    pub unsafe fn address_of_fp16_abs_constant() -> Self { Self::new_usize(fp16_absolute_constant_.p() as usize) }

    pub unsafe fn address_of_fp16_neg_constant() -> Self { Self::new_usize(fp16_negate_constant_.p() as usize) }

    pub unsafe fn address_of_float_abs_constant() -> Self { Self::new_usize(float_absolute_constant_.p() as usize) }

    pub unsafe fn address_of_float_neg_constant() -> Self { Self::new_usize(float_negate_constant_.p() as usize) }

    pub unsafe fn address_of_double_abs_constant() -> Self { Self::new_usize(double_absolute_constant_.p() as usize) }

    pub unsafe fn address_of_double_neg_constant() -> Self { Self::new_usize(double_negate_constant_.p() as usize) }

    pub unsafe fn address_of_wasm_i8x16_swizzle_mask() -> Self {
        Self::new_usize(wasm_i8x16_swizzle_mask_.p() as usize)
    }

    pub unsafe fn address_of_wasm_i8x16_popcnt_mask() -> Self { Self::new_usize(wasm_i8x16_popcnt_mask_.p() as usize) }

    pub unsafe fn address_of_wasm_i8x16_splat_0x01() -> Self { Self::new_usize(wasm_i8x16_splat_0x01_.p() as usize) }

    pub unsafe fn address_of_wasm_i8x16_splat_0x0f() -> Self { Self::new_usize(wasm_i8x16_splat_0x0f_.p() as usize) }

    pub unsafe fn address_of_wasm_i8x16_splat_0x33() -> Self { Self::new_usize(wasm_i8x16_splat_0x33_.p() as usize) }

    pub unsafe fn address_of_wasm_i8x16_splat_0x55() -> Self { Self::new_usize(wasm_i8x16_splat_0x55_.p() as usize) }

    pub unsafe fn address_of_wasm_i16x8_splat_0x0001() -> Self {
        Self::new_usize(wasm_i16x8_splat_0x0001_.p() as usize)
    }

    pub unsafe fn address_of_wasm_f64x2_convert_low_i32x4_u_int_mask() -> Self {
        Self::new_usize(wasm_f64x2_convert_low_i32x4_u_int_mask_.p() as usize)
    }

    pub unsafe fn supports_simd_128_address() -> Self { Self::new_usize(CpuFeatures_supports_simd_128_.p() as usize) }

    pub unsafe fn address_of_wasm_double_2_power_52() -> Self { Self::new_usize(wasm_double_2_power_52_.p() as usize) }

    pub unsafe fn address_of_wasm_int32_max_as_double() -> Self {
        Self::new_usize(wasm_int32_max_as_double_.p() as usize)
    }

    pub unsafe fn address_of_wasm_uint32_max_as_double() -> Self {
        Self::new_usize(wasm_uint32_max_as_double_.p() as usize)
    }

    pub unsafe fn address_of_wasm_int32_overflow_as_float() -> Self {
        Self::new_usize(wasm_int32_overflow_as_float_.p() as usize)
    }

    pub unsafe fn address_of_wasm_i32x8_int32_overflow_as_float() -> Self {
        Self::new_usize(wasm_i32x8_int32_overflow_as_float.p() as usize)
    }

    pub unsafe fn supports_cetss_address() -> Self { Self::new_usize(CpuFeatures_supports_cetss_.p() as usize) }

    pub unsafe fn address_of_enable_experimental_regexp_engine() -> Self {
        Self::new_void_ptr(&raw mut (*v8_flags.p()).enable_experimental_regexp_engine as *mut rt::c_void)
    }
}

pub unsafe fn BaselinePCForNextExecutedBytecode(
    raw_code_obj: usize,
    bytecode_offset: i32,
    raw_bytecode_array: usize,
) -> usize {
    let code_obj = SbxCast_Code_TrustedObject_Tagged(
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<TrustedObject>(
            Tagged_Object::new_usize(raw_code_obj),
            SourceLocation::CurrentIfDebug(),
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let bytecode_array = SbxCast_BytecodeArray_3dec(
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<TrustedObject>(
            Tagged_Object::new_usize(raw_bytecode_array),
            SourceLocation::CurrentIfDebug(),
        ),
        SourceLocation::CurrentIfDebug(),
    );
    Code::GetBaselinePCForNextExecutedBytecode(code_obj.op_arrow(), bytecode_offset, bytecode_array)
}

impl ExternalReference {
    pub unsafe fn baseline_pc_for_next_executed_bytecode() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(BaselinePCForNextExecutedBytecode as unsafe fn(usize, i32, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn invoke_function_callback_generic() -> Self {
        let thunk_address: usize =
            rt::fn_address(InvokeFunctionCallbackGeneric as unsafe fn(*const FunctionCallbackInfo<Value>));
        let thunk_type = Self::DIRECT_API_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::Create_ApiFunction_ptr(&raw mut thunk_fun, thunk_type)
    }

    pub unsafe fn invoke_function_callback_optimized() -> Self {
        let thunk_address: usize =
            rt::fn_address(InvokeFunctionCallbackOptimized as unsafe fn(*const FunctionCallbackInfo<Value>));
        let thunk_type = Self::DIRECT_API_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::Create_ApiFunction_ptr(&raw mut thunk_fun, thunk_type)
    }

    pub unsafe fn invoke_function_callback(mode: CallApiCallbackMode) -> Self {
        match mode {
            call_api_callback_mode::kGeneric => return Self::invoke_function_callback_generic(),
            call_api_callback_mode::kOptimized => return Self::invoke_function_callback_optimized(),
            call_api_callback_mode::kOptimizedNoProfiling => return Self::new(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn invoke_accessor_getter_callback() -> Self {
        let thunk_address: usize =
            rt::fn_address(InvokeAccessorGetterCallback_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>));
        let thunk_type = Self::DIRECT_GETTER_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::Create_ApiFunction_ptr(&raw mut thunk_fun, thunk_type)
    }

    pub unsafe fn invoke_named_interceptor_getter_callback() -> Self {
        let thunk_address: usize = rt::fn_address(
            InvokeNamedInterceptorGetterCallback_plain
                as unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted,
        );
        let thunk_type = Self::DIRECT_GETTER_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::Create_ApiFunction_ptr(&raw mut thunk_fun, thunk_type)
    }

    pub unsafe fn invoke_named_interceptor_setter_callback() -> Self {
        let thunk_address: usize = rt::fn_address(
            InvokeNamedInterceptorSetterCallback_plain
                as unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> Intercepted,
        );
        let thunk_type = Self::DIRECT_SETTER_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::Create_ApiFunction_ptr(&raw mut thunk_fun, thunk_type)
    }

    pub unsafe fn re_check_stack_guard_state() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(
                RegExpMacroAssemblerX64::CheckStackGuardState as unsafe fn(*mut usize, usize, usize, usize) -> i32,
            ),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_grow_stack() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(NativeRegExpMacroAssembler::GrowStack as unsafe fn(*mut Isolate) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_match_for_call_from_js() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(
                IrregexpInterpreter::MatchForCallFromJs
                    as unsafe fn(
                        usize,
                        i32,
                        usize,
                        usize,
                        *mut i32,
                        i32,
                        RegExp_CallOrigin,
                        *mut Isolate,
                        usize,
                    ) -> i32,
                rt::Signature::new(9, 0, false),
            ),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_experimental_match_for_call_from_js() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(
                ExperimentalRegExp::MatchForCallFromJs
                    as unsafe fn(
                        usize,
                        i32,
                        usize,
                        usize,
                        *mut i32,
                        i32,
                        RegExp_CallOrigin,
                        *mut Isolate,
                        usize,
                    ) -> i32,
                rt::Signature::new(9, 0, false),
            ),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_atom_exec_raw() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(RegExp::AtomExecRaw as unsafe fn(*mut Isolate, usize, usize, i32, *mut i32, i32) -> isize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_split_cache_enter() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(ResultsCache::EnterRaw as unsafe fn(*mut Isolate, usize, usize, usize, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn allocate_regexp_result_vector() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(ResultVector::Allocate as unsafe fn(*mut Isolate, u32) -> *mut i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn free_regexp_result_vector() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(ResultVector::Free as unsafe fn(*mut Isolate, *mut i32)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_case_insensitive_compare_unicode() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(
                RegExpMacroAssembler::CaseInsensitiveCompareUnicode
                    as unsafe fn(usize, usize, usize, *mut Isolate) -> i32,
            ),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_case_insensitive_compare_non_unicode() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(
                RegExpMacroAssembler::CaseInsensitiveCompareNonUnicode
                    as unsafe fn(usize, usize, usize, *mut Isolate) -> i32,
            ),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_is_character_in_range_array() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(RegExpMacroAssembler::IsCharacterInRangeArray as unsafe fn(u32, usize) -> u32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn re_word_character_map() -> Self {
        Self::new_usize(RegExpMacroAssembler::word_character_map_address())
    }

    pub unsafe fn address_of_regexp_static_result_offsets_vector(isolate: *mut Isolate) -> Self {
        Self::new_usize(Isolate::address_of_regexp_static_result_offsets_vector(isolate))
    }

    pub unsafe fn address_of_regexp_stack_thread_local(isolate: *mut Isolate) -> Self {
        Self::new_usize(Stack::thread_local_address(Isolate::regexp_stack(isolate)))
    }

    pub unsafe fn ieee754_acos_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(acos as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_acosh_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(acosh as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_asin_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(asin as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_asinh_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(asinh as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_atan_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(atan as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_atanh_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(atanh as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_atan2_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(atan2 as unsafe fn(f64, f64) -> f64, rt::Signature::new(2, 0b11, true)),
            Self::BUILTIN_FP_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_cbrt_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(cbrt as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_cos_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(cos as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_cosh_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(cosh as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_exp_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(exp as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_expm1_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(expm1 as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_log_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(log as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_log1p_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(log1p as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_log10_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(log10 as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_log2_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(log2 as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_sin_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(sin as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_sinh_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(sinh as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_tan_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(tan as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_tanh_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(tanh as unsafe fn(f64) -> f64, rt::Signature::new(1, 0b1, true)),
            Self::BUILTIN_FP_CALL,
        ))
    }

    pub unsafe fn ieee754_pow_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(pow as unsafe fn(f64, f64) -> f64, rt::Signature::new(2, 0b11, true)),
            Self::BUILTIN_FP_FP_CALL,
        ))
    }
}

pub unsafe fn libc_memchr(string: *mut rt::c_void, character: i32, search_length: usize) -> *mut rt::c_void {
    memchr_void_ptr_i32_usize_de366(string, character, search_length)
}

impl ExternalReference {
    pub unsafe fn libc_memchr_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(libc_memchr as unsafe fn(*mut rt::c_void, i32, usize) -> *mut rt::c_void),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn libc_memcpy(dest: *mut rt::c_void, src: *const rt::c_void, n: usize) -> *mut rt::c_void {
    rt::memcpy(dest, src, n)
}

impl ExternalReference {
    pub unsafe fn libc_memcpy_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(libc_memcpy as unsafe fn(*mut rt::c_void, *const rt::c_void, usize) -> *mut rt::c_void),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn libc_memmove(dest: *mut rt::c_void, src: *const rt::c_void, n: usize) -> *mut rt::c_void {
    rt::memmove(dest, src, n)
}

impl ExternalReference {
    pub unsafe fn libc_memmove_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(libc_memmove as unsafe fn(*mut rt::c_void, *const rt::c_void, usize) -> *mut rt::c_void),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn libc_memset(dest: *mut rt::c_void, value: i32, n: usize) -> *mut rt::c_void { rt::memset(dest, value, n) }

impl ExternalReference {
    pub unsafe fn libc_memset_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(libc_memset as unsafe fn(*mut rt::c_void, i32, usize) -> *mut rt::c_void),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn relaxed_memcpy(dest: *mut i8, src: *const i8, n: usize) { Relaxed_Memcpy(dest, src, n); }

impl ExternalReference {
    pub unsafe fn relaxed_memcpy_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(relaxed_memcpy as unsafe fn(*mut i8, *const i8, usize)),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn relaxed_memmove(dest: *mut i8, src: *const i8, n: usize) { Relaxed_Memmove(dest, src, n); }

impl ExternalReference {
    pub unsafe fn relaxed_memmove_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(relaxed_memmove as unsafe fn(*mut i8, *const i8, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn printf_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(printf_plain as unsafe fn(*const i8, rt::Varargs) -> i32, rt::Signature::VARIADIC),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn initialize_and_maybe_refill_math_random() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MathRandom::InitializeAndMaybeRefillCache as unsafe fn(*mut Isolate, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn search_string_raw_const_u8_const_u8() -> Self {
        let f: Option<unsafe fn(*mut Isolate, *const u8, i32, *const u8, i32, i32) -> isize> =
            Some(SearchStringRaw_const_u8_const_u8);
        Self::new_usize(Self::Redirect(rt::fn_address(f), Self::BUILTIN_CALL))
    }

    pub unsafe fn search_string_raw_const_u8_const_u16() -> Self {
        let f: Option<unsafe fn(*mut Isolate, *const u8, i32, *const u16, i32, i32) -> isize> =
            Some(SearchStringRaw_const_u8_const_u16);
        Self::new_usize(Self::Redirect(rt::fn_address(f), Self::BUILTIN_CALL))
    }

    pub unsafe fn search_string_raw_const_u16_const_u8() -> Self {
        let f: Option<unsafe fn(*mut Isolate, *const u16, i32, *const u8, i32, i32) -> isize> =
            Some(SearchStringRaw_const_u16_const_u8);
        Self::new_usize(Self::Redirect(rt::fn_address(f), Self::BUILTIN_CALL))
    }

    pub unsafe fn search_string_raw_const_u16_const_u16() -> Self {
        let f: Option<unsafe fn(*mut Isolate, *const u16, i32, *const u16, i32, i32) -> isize> =
            Some(SearchStringRaw_const_u16_const_u16);
        Self::new_usize(Self::Redirect(rt::fn_address(f), Self::BUILTIN_CALL))
    }

    pub unsafe fn jsarray_array_join_concat_to_sequential_string() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(
                JSArray::ArrayJoinConcatToSequentialString
                    as unsafe fn(*mut Isolate, usize, usize, usize, usize) -> usize,
            ),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn gsab_byte_length() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(JSArrayBuffer::GsabByteLength as unsafe fn(*mut Isolate, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn search_string_raw_one_one() -> Self { Self::search_string_raw_const_u8_const_u8() }

    pub unsafe fn search_string_raw_one_two() -> Self { Self::search_string_raw_const_u8_const_u16() }

    pub unsafe fn search_string_raw_two_one() -> Self { Self::search_string_raw_const_u16_const_u8() }

    pub unsafe fn search_string_raw_two_two() -> Self { Self::search_string_raw_const_u16_const_u16() }

    pub unsafe fn typed_array_and_rab_gsab_typed_array_elements_kind_shifts() -> Self {
        let ptr = TypedArrayAndRabGsabTypedArrayElementsKindShifts() as *mut u8;
        Self::new_usize(ptr as usize)
    }

    pub unsafe fn typed_array_and_rab_gsab_typed_array_elements_kind_sizes() -> Self {
        let ptr = TypedArrayAndRabGsabTypedArrayElementsKindSizes() as *mut u8;
        Self::new_usize(ptr as usize)
    }
}

pub unsafe fn StringWriteToFlatOneByte(source: usize, sink: *mut u8, start: i32, length: i32) {
    String_::WriteToFlat_u8(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            Tagged_Object::new_usize(source),
            SourceLocation::CurrentIfDebug(),
        ),
        sink,
        start as u32,
        length as u32,
    );
}

pub unsafe fn StringWriteToFlatTwoByte(source: usize, sink: *mut u16, start: i32, length: i32) {
    String_::WriteToFlat_u16(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            Tagged_Object::new_usize(source),
            SourceLocation::CurrentIfDebug(),
        ),
        sink,
        start as u32,
        length as u32,
    );
}

pub unsafe fn ExternalOneByteStringGetChars(string: usize) -> *const u8 {
    // The following CHECK is a workaround to prevent a CFI bug where
    // ExternalOneByteStringGetChars() and ExternalTwoByteStringGetChars() are
    // merged by the linker, resulting in one of the input type's vtable address
    // failing the address range check.
    // TODO(chromium:1160961): Consider removing the CHECK when CFI is fixed.
    rt::check!(
        IsExternalOneByteString(Tagged_Object::new_usize(string)),
        V8_Fatal,
        c"IsExternalOneByteString(Tagged<Object>(string))"
    );
    ExternalOneByteString::GetChars(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ExternalOneByteString>(
            Tagged_Object::new_usize(string),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
    )
}

pub unsafe fn ExternalTwoByteStringGetChars(string: usize) -> *const u16 {
    // The following CHECK is a workaround to prevent a CFI bug where
    // ExternalOneByteStringGetChars() and ExternalTwoByteStringGetChars() are
    // merged by the linker, resulting in one of the input type's vtable address
    // failing the address range check.
    // TODO(chromium:1160961): Consider removing the CHECK when CFI is fixed.
    rt::check!(
        IsExternalTwoByteString(Tagged_Object::new_usize(string)),
        V8_Fatal,
        c"IsExternalTwoByteString(Tagged<Object>(string))"
    );
    ExternalTwoByteString::GetChars(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ExternalTwoByteString>(
            Tagged_Object::new_usize(string),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
    )
}

impl ExternalReference {
    pub unsafe fn string_write_to_flat_one_byte() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(StringWriteToFlatOneByte as unsafe fn(usize, *mut u8, i32, i32)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn string_write_to_flat_two_byte() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(StringWriteToFlatTwoByte as unsafe fn(usize, *mut u16, i32, i32)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn external_one_byte_string_get_chars() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(ExternalOneByteStringGetChars as unsafe fn(usize) -> *const u8),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn external_two_byte_string_get_chars() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(ExternalTwoByteStringGetChars as unsafe fn(usize) -> *const u16),
            Self::BUILTIN_CALL,
        ))
    }
}

/// See:
/// https://lemire.me/blog/2021/06/03/computing-the-number-of-digits-of-an-integer-even-faster/
pub static kLog10OffsetTable: rt::Const<[usize; 32]> = rt::Const::new([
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
        Self::new_usize(&raw const (*kLog10OffsetTable.p())[0] as usize)
    }

    pub unsafe fn orderedhashmap_gethash_raw() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(OrderedHashMap::GetHash as unsafe fn(*mut Isolate, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn GetOrCreateHash(isolate: *mut Isolate, raw_key: usize) -> usize {
    Object::GetOrCreateHash(Tagged_Object::new_usize(raw_key), isolate).base.ptr()
}

impl ExternalReference {
    pub unsafe fn get_or_create_hash_raw() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(GetOrCreateHash as unsafe fn(*mut Isolate, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn JSReceiverCreateIdentityHash(isolate: *mut Isolate, raw_key: usize) -> usize {
    let key = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
        Tagged_Object::new_usize(raw_key),
        SourceLocation::CurrentIfDebug(),
    );
    JSReceiver::CreateIdentityHash(isolate, key).base.ptr()
}

impl ExternalReference {
    pub unsafe fn jsreceiver_create_identity_hash() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(JSReceiverCreateIdentityHash as unsafe fn(*mut Isolate, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn ComputeSeededIntegerHash(isolate: *mut Isolate, key: i32) -> u32 {
    ComputeSeededHash(key as u32, HashSeed::new_Isolate_ptr(isolate).seed())
}

impl ExternalReference {
    pub unsafe fn compute_integer_hash() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(ComputeSeededIntegerHash as unsafe fn(*mut Isolate, i32) -> u32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn copy_fast_number_jsarray_elements_to_typed_array() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(CopyFastNumberJSArrayElementsToTypedArray as unsafe fn(usize, usize, usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn copy_typed_array_elements_to_typed_array() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(CopyTypedArrayElementsToTypedArray as unsafe fn(usize, usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn copy_typed_array_elements_slice() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(CopyTypedArrayElementsSlice as unsafe fn(usize, usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn try_string_to_index_or_lookup_existing() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(StringTable::TryStringToIndexOrLookupExisting as unsafe fn(*mut Isolate, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn string_to_array_index_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(String_::ToArrayIndex as unsafe fn(usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn array_indexof_includes_smi_or_object() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(ArrayIndexOfIncludesSmiOrObject as unsafe fn(usize, usize, usize, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn array_indexof_includes_double() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(ArrayIndexOfIncludesDouble as unsafe fn(usize, usize, usize, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn LexicographicCompareWrapper(isolate: *mut Isolate, smi_x: usize, smi_y: usize) -> usize {
    let x = Tagged_Smi::new_usize(smi_x);
    let y = Tagged_Smi::new_usize(smi_y);
    Smi::LexicographicCompare(isolate, x, y)
}

impl ExternalReference {
    pub unsafe fn smi_lexicographic_compare_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(LexicographicCompareWrapper as unsafe fn(*mut Isolate, usize, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn HasUnpairedSurrogate(code_units: *const u16, length: usize) -> u32 {
    // Use uint32_t to avoid complexity around bool return types.
    if Utf16::HasUnpairedSurrogate(code_units, length) {
        HasUnpairedSurrogate_kTrue
    } else {
        HasUnpairedSurrogate_kFalse
    }
}

/// Use uint32_t to avoid complexity around bool return types.
pub const HasUnpairedSurrogate_kTrue: u32 = 1;

pub const HasUnpairedSurrogate_kFalse: u32 = 0;

impl ExternalReference {
    pub unsafe fn has_unpaired_surrogate() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(HasUnpairedSurrogate as unsafe fn(*const u16, usize) -> u32),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn ReplaceUnpairedSurrogates(source_code_units: *const u16, dest_code_units: *mut u16, length: usize) {
    Utf16::ReplaceUnpairedSurrogates(source_code_units, dest_code_units, length);
}

impl ExternalReference {
    pub unsafe fn replace_unpaired_surrogates() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(ReplaceUnpairedSurrogates as unsafe fn(*const u16, *mut u16, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_absolute_add_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_AbsoluteAddAndCanonicalize as unsafe fn(usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_absolute_sub_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_AbsoluteSubAndCanonicalize as unsafe fn(usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_absolute_mul_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_AbsoluteMulAndCanonicalize as unsafe fn(usize, usize, usize, usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_absolute_div_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_AbsoluteDivAndCanonicalize as unsafe fn(usize, usize, usize, usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_absolute_mod_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_AbsoluteModAndCanonicalize as unsafe fn(usize, usize, usize, usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_and_pp_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_BitwiseAndPosPosAndCanonicalize as unsafe fn(usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_and_nn_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_BitwiseAndNegNegAndCanonicalize as unsafe fn(usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_and_pn_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_BitwiseAndPosNegAndCanonicalize as unsafe fn(usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_or_pp_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_BitwiseOrPosPosAndCanonicalize as unsafe fn(usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_or_nn_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_BitwiseOrNegNegAndCanonicalize as unsafe fn(usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_or_pn_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_BitwiseOrPosNegAndCanonicalize as unsafe fn(usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_xor_pp_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_BitwiseXorPosPosAndCanonicalize as unsafe fn(usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_xor_nn_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_BitwiseXorNegNegAndCanonicalize as unsafe fn(usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_bitwise_xor_pn_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_BitwiseXorPosNegAndCanonicalize as unsafe fn(usize, usize, usize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_left_shift_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_LeftShiftAndCanonicalize as unsafe fn(usize, usize, isize)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn big_int_right_shift_result_length_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(RightShiftResultLength as unsafe fn(usize, u32, isize) -> u32),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn mutable_big_int_right_shift_and_canonicalize_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MutableBigInt_RightShiftAndCanonicalize as unsafe fn(usize, usize, isize, u32)),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn check_object_type() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(CheckObjectType as unsafe fn(usize, usize, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn ConvertOneByteToLower(raw_src: usize, raw_dst: usize) -> usize {
    let src = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
        Tagged_Object::new_usize(raw_src),
        SourceLocation::CurrentIfDebug(),
    );
    let dst = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
        Tagged_Object::new_usize(raw_dst),
        SourceLocation::CurrentIfDebug(),
    );
    Intl::ConvertOneByteToLower(src, dst).base.base.ptr()
}

impl ExternalReference {
    pub unsafe fn intl_convert_one_byte_to_lower() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(ConvertOneByteToLower as unsafe fn(usize, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn intl_to_latin1_lower_table() -> Self {
        let ptr = Intl::ToLatin1LowerTable() as *mut u8;
        Self::new_usize(ptr as usize)
    }

    pub unsafe fn intl_ascii_collation_weights_l1() -> Self {
        let ptr = Intl::AsciiCollationWeightsL1() as *mut u8;
        Self::new_usize(ptr as usize)
    }

    pub unsafe fn intl_ascii_collation_weights_l3() -> Self {
        let ptr = Intl::AsciiCollationWeightsL3() as *mut u8;
        Self::new_usize(ptr as usize)
    }

    pub unsafe fn cpu_features() -> Self { Self::new_void_ptr(CpuFeatures_supported_.p() as *mut rt::c_void) }

    pub unsafe fn promise_hook_flags_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(Isolate::promise_hook_flags_address(isolate))
    }

    pub unsafe fn compare_operation_feedback_transition_table() -> Self {
        Self::new_usize(CompareOperationFeedback::GetTransitionMapAddress())
    }

    pub unsafe fn compare_operation_feedback_encode_table() -> Self {
        Self::new_usize(CompareOperationFeedback::GetFeedbackEncodeTableAddress())
    }

    pub unsafe fn binary_operation_feedback_transition_table() -> Self {
        Self::new_usize(BinaryOperationFeedback::GetTransitionMapAddress())
    }

    pub unsafe fn binary_operation_feedback_encode_table() -> Self {
        Self::new_usize(BinaryOperationFeedback::GetFeedbackEncodeTableAddress())
    }

    pub unsafe fn promise_hook_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(Isolate::promise_hook_address(isolate))
    }

    pub unsafe fn async_event_delegate_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(Isolate::async_event_delegate_address(isolate))
    }

    pub unsafe fn debug_is_active_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(Debug::is_active_address(Isolate::debug(isolate)))
    }

    pub unsafe fn debug_hook_on_function_call_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(Debug::hook_on_function_call_address(Isolate::debug(isolate)))
    }

    pub unsafe fn runtime_function_table_address(isolate: *mut Isolate) -> Self {
        Self::new_void_ptr(Runtime::RuntimeFunctionTable(isolate) as *mut rt::c_void)
    }
}

pub unsafe fn InvalidatePrototypeChainsWrapper(raw_map: usize) -> usize {
    let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
        Tagged_Object::new_usize(raw_map),
        SourceLocation::CurrentIfDebug(),
    );
    JSObject::InvalidatePrototypeChains(map).base.base.ptr()
}

impl ExternalReference {
    pub unsafe fn invalidate_prototype_chains_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(InvalidatePrototypeChainsWrapper as unsafe fn(usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn modulo_double_double(x: f64, y: f64) -> f64 { Modulo(x, y) }

impl ExternalReference {
    pub unsafe fn mod_two_doubles_operation() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address_with(modulo_double_double as unsafe fn(f64, f64) -> f64, rt::Signature::new(2, 0b11, true)),
            Self::BUILTIN_FP_FP_CALL,
        ))
    }

    pub unsafe fn debug_suspended_generator_address(isolate: *mut Isolate) -> Self {
        Self::new_usize(Debug::suspended_generator_address(Isolate::debug(isolate)))
    }

    pub unsafe fn context_address(isolate: *mut Isolate) -> Self {
        Self::new_void_ptr(Isolate::context_address(isolate) as *mut rt::c_void)
    }

    pub unsafe fn call_enqueue_microtask_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(MicrotaskQueue::CallEnqueueMicrotask as unsafe fn(*mut Isolate, isize, usize) -> usize),
            Self::BUILTIN_CALL,
        ))
    }

    pub unsafe fn int64_mul_high_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(SignedMulHigh64 as unsafe fn(isize, isize) -> isize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_load(address: isize) -> isize { atomic_load_isize(address as usize as *mut atomic_isize) }

impl ExternalReference {
    pub unsafe fn atomic_pair_load_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(atomic_pair_load as unsafe fn(isize) -> isize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_store(address: isize, value_low: i32, value_high: i32) {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_store_isize(address as usize as *mut atomic_isize, value);
}

impl ExternalReference {
    pub unsafe fn atomic_pair_store_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(atomic_pair_store as unsafe fn(isize, i32, i32)),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_add(address: isize, value_low: i32, value_high: i32) -> isize {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_fetch_add_isize(address as usize as *mut atomic_isize, value)
}

impl ExternalReference {
    pub unsafe fn atomic_pair_add_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(atomic_pair_add as unsafe fn(isize, i32, i32) -> isize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_sub(address: isize, value_low: i32, value_high: i32) -> isize {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_fetch_sub_isize(address as usize as *mut atomic_isize, value)
}

impl ExternalReference {
    pub unsafe fn atomic_pair_sub_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(atomic_pair_sub as unsafe fn(isize, i32, i32) -> isize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_and(address: isize, value_low: i32, value_high: i32) -> isize {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_fetch_and_isize_0(address as usize as *mut atomic_isize, value)
}

impl ExternalReference {
    pub unsafe fn atomic_pair_and_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(atomic_pair_and as unsafe fn(isize, i32, i32) -> isize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_or(address: isize, value_low: i32, value_high: i32) -> isize {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_fetch_or_isize_0(address as usize as *mut atomic_isize, value)
}

impl ExternalReference {
    pub unsafe fn atomic_pair_or_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(atomic_pair_or as unsafe fn(isize, i32, i32) -> isize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_xor(address: isize, value_low: i32, value_high: i32) -> isize {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_fetch_xor_isize_0(address as usize as *mut atomic_isize, value)
}

impl ExternalReference {
    pub unsafe fn atomic_pair_xor_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(atomic_pair_xor as unsafe fn(isize, i32, i32) -> isize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn atomic_pair_exchange(address: isize, value_low: i32, value_high: i32) -> isize {
    let value = ((value_high as isize) << 32) | (value_low & -1) as u32 as isize;
    atomic_exchange_isize(address as usize as *mut atomic_isize, value)
}

impl ExternalReference {
    pub unsafe fn atomic_pair_exchange_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(atomic_pair_exchange as unsafe fn(isize, i32, i32) -> isize),
            Self::BUILTIN_CALL,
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
    atomic_compare_exchange_strong_usize(address as usize as *mut atomic_usize, &raw mut old_value, new_value);
    old_value
}

impl ExternalReference {
    pub unsafe fn atomic_pair_compare_exchange_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(atomic_pair_compare_exchange as unsafe fn(isize, i32, i32, i32, i32) -> usize),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn EnterContextWrapper(hsi: *mut HandleScopeImplementer, raw_context: usize) -> i32 {
    let context = internal_Cast_Tagged_Object_SourceLocation_520_19179::<NativeContext>(
        Tagged_Object::new_usize(raw_context),
        SourceLocation::CurrentIfDebug(),
    );
    HandleScopeImplementer::EnterContext(hsi, context);
    0
}

impl ExternalReference {
    pub unsafe fn call_enter_context_function() -> Self {
        Self::new_usize(Self::Redirect(
            rt::fn_address(EnterContextWrapper as unsafe fn(*mut HandleScopeImplementer, usize) -> i32),
            Self::BUILTIN_CALL,
        ))
    }
}

pub unsafe fn op_eq(lhs: ExternalReference, rhs: ExternalReference) -> bool { lhs.raw() == rhs.raw() }

pub unsafe fn op_ne(lhs: ExternalReference, rhs: ExternalReference) -> bool { !op_eq(lhs, rhs) }

pub unsafe fn hash_value(reference: ExternalReference) -> usize {
    if (*v8_flags.p()).predictable.to_bool() {
        // Avoid ASLR non-determinism in predictable mode. For this, just take the
        // lowest 12 bit corresponding to a 4K page size.
        return rt::zeroed!(hash<usize>).call_usize_ref(reference.raw() & 0xfff);
    }
    rt::zeroed!(hash<usize>).call_usize_ref(reference.raw())
}

#[inline]
pub unsafe fn GetNameOfIsolateFieldId(id: IsolateFieldId) -> *const i8 {
    match id {
        isolate_field_id::kCageBase => c"cage_base".as_ptr(),
        isolate_field_id::kStackGuard => c"stack_guard".as_ptr(),
        isolate_field_id::kIsMarkingFlag => c"is_marking_flag".as_ptr(),
        isolate_field_id::kIsMarkingFlagPadding => c"is_marking_flag_padding".as_ptr(),
        isolate_field_id::kIsSharedSpaceIsolateFlag => c"is_shared_space_isolate_flag".as_ptr(),
        isolate_field_id::kUsesSharedHeapFlag => c"uses_shared_heap_flag".as_ptr(),
        isolate_field_id::kExecutionMode => c"execution_mode".as_ptr(),
        isolate_field_id::kStackIsIterable => c"stack_is_iterable".as_ptr(),
        isolate_field_id::kErrorMessageParam => c"error_message_param".as_ptr(),
        isolate_field_id::kHasLazyClosures => c"has_lazy_closures".as_ptr(),
        isolate_field_id::kTablesAlignmentPadding => c"tables_alignment_padding".as_ptr(),
        isolate_field_id::kRegExpStaticResultOffsetsVector => c"regexp_static_result_offsets_vector".as_ptr(),
        isolate_field_id::kBuiltinTier0EntryTable => c"builtin_tier0_entry_table".as_ptr(),
        isolate_field_id::kBuiltinsTier0Table => c"builtin_tier0_table".as_ptr(),
        isolate_field_id::kNewAllocationInfo => c"new_allocation_info".as_ptr(),
        isolate_field_id::kOldAllocationInfo => c"old_allocation_info".as_ptr(),
        isolate_field_id::kLastYoungAllocation => c"last_young_allocation".as_ptr(),
        isolate_field_id::kkFastCCallAlignmentPaddingOffset => c"fast_c_call_alignment_padding".as_ptr(),
        isolate_field_id::kFastCCallCallerPC => c"fast_c_call_caller_pc".as_ptr(),
        isolate_field_id::kFastCCallCallerFP => c"fast_c_call_caller_fp".as_ptr(),
        isolate_field_id::kFastApiCallTarget => c"fast_api_call_target".as_ptr(),
        isolate_field_id::kLongTaskStatsCounter => c"long_task_stats_counter".as_ptr(),
        isolate_field_id::kThreadLocalTop => c"thread_local_top".as_ptr(),
        isolate_field_id::kHandleScopeData => c"handle_scope_data".as_ptr(),
        isolate_field_id::kHandleScopeImplementer => c"handle_scope_implementer".as_ptr(),
        isolate_field_id::kEmbedderData => c"embedder_data".as_ptr(),
        isolate_field_id::kExternalPointerTable => c"external_pointer_table".as_ptr(),
        isolate_field_id::kSharedExternalPointerTable => c"shared_external_pointer_table".as_ptr(),
        isolate_field_id::kCppHeapPointerTable => c"cpp_heap_pointer_table".as_ptr(),
        isolate_field_id::kTrustedCageBase => c"trusted_cage_base".as_ptr(),
        isolate_field_id::kTrustedPointerTable => c"trusted_pointer_table".as_ptr(),
        isolate_field_id::kSharedTrustedPointerTable => c"shared_trusted_pointer_table".as_ptr(),
        isolate_field_id::kTrustedPointerPublishingScope => c"trusted_pointer_publishing_scope".as_ptr(),
        isolate_field_id::kJSDispatchTable => c"js_dispatch_table".as_ptr(),
        isolate_field_id::kApiCallbackThunkArgument => c"api_callback_thunk_argument".as_ptr(),
        isolate_field_id::kRegexpExecVectorArgument => c"regexp_exec_vector_argument".as_ptr(),
        isolate_field_id::kContinuationPreservedEmbedderData => c"continuation_preserved_embedder_data".as_ptr(),
        isolate_field_id::kCurrentMicrotaskQueue => c"current_microtask_queue".as_ptr(),
        isolate_field_id::kCurrentMicrotaskNativeContext => c"current_microtask_native_context".as_ptr(),
        isolate_field_id::kAllocationSiteCache => c"allocation_site_cache".as_ptr(),
        isolate_field_id::kRootsTable => c"roots_table".as_ptr(),
        isolate_field_id::kExternalReferenceTable => c"external_reference_table".as_ptr(),
        isolate_field_id::kBuiltinEntryTable => c"builtin_entry_table".as_ptr(),
        isolate_field_id::kBuiltinTable => c"builtin_table".as_ptr(),
        isolate_field_id::kActiveStack => c"active_stack".as_ptr(),
        isolate_field_id::kActiveSuspender => c"active_suspender".as_ptr(),
        isolate_field_id::kDateCacheStamp => c"date_cache_stamp".as_ptr(),
        isolate_field_id::kIsDateCacheUsed => c"is_date_cache_used".as_ptr(),
        isolate_field_id::kDefaultLocaleMayRequireSpecialCaseMapping => {
            c"default_locale_may_require_special_case_mapping".as_ptr()
        }
        isolate_field_id::kRawArgumentsPadding => c"raw_arguments_padding".as_ptr(),
        isolate_field_id::kRawArguments => c"raw_arguments".as_ptr(),
        isolate_field_id::kStressDeoptCount => c"stress_deopt_count".as_ptr(),
        isolate_field_id::kCpuFeatures => c"cpu_features".as_ptr(),
        isolate_field_id::kIsolateAddress => c"isolate_address".as_ptr(),
        isolate_field_id::kContext => c"context".as_ptr(),
        isolate_field_id::kLastEnteredContext => c"last_entered_context".as_ptr(),
        isolate_field_id::kException => c"exception".as_ptr(),
        isolate_field_id::kPendingMessage => c"pending_message".as_ptr(),
        isolate_field_id::kTopmostScriptHavingContext => c"topmost_script_having_context".as_ptr(),
        isolate_field_id::kCEntryFP => c"c_entry_fp".as_ptr(),
        isolate_field_id::kHandler => c"handler".as_ptr(),
        isolate_field_id::kCFunction => c"c_function".as_ptr(),
        isolate_field_id::kPendingHandlerContext => c"pending_handler_context".as_ptr(),
        isolate_field_id::kPendingHandlerEntrypoint => c"pending_handler_entrypoint".as_ptr(),
        isolate_field_id::kPendingHandlerConstantPool => c"pending_handler_constant_pool".as_ptr(),
        isolate_field_id::kPendingHandlerFP => c"pending_handler_fp".as_ptr(),
        isolate_field_id::kPendingHandlerSP => c"pending_handler_sp".as_ptr(),
        isolate_field_id::kNumFramesAbovePendingHandler => c"num_frames_above_pending_handler".as_ptr(),
        isolate_field_id::kIsOnCentralStackFlag => c"is_on_central_stack_flag".as_ptr(),
        isolate_field_id::kCentralStackSP => c"central_stack_sp".as_ptr(),
        isolate_field_id::kCentralStackLimit => c"central_stack_limit".as_ptr(),
        isolate_field_id::kJSEntrySP => c"js_entry_sp".as_ptr(),
        isolate_field_id::kHandleScopeLevel => c"handle_scope_level".as_ptr(),
        isolate_field_id::kHandleScopeNext => c"handle_scope_next".as_ptr(),
        isolate_field_id::kHandleScopeLimit => c"handle_scope_limit".as_ptr(),
        isolate_field_id::kEnteredContextCount => c"entered_context_count".as_ptr(),
        isolate_field_id::kEnteredContextCapacity => c"entered_context_capacity".as_ptr(),
        isolate_field_id::kEnteredContextData => c"entered_context_data".as_ptr(),
        isolate_field_id::kNewAllocationInfoStart => c"new_allocation_info_start".as_ptr(),
        isolate_field_id::kNewAllocationInfoTop => c"new_allocation_info_top".as_ptr(),
        isolate_field_id::kNewAllocationInfoLimit => c"new_allocation_info_limit".as_ptr(),
        isolate_field_id::kOldAllocationInfoStart => c"old_allocation_info_start".as_ptr(),
        isolate_field_id::kOldAllocationInfoTop => c"old_allocation_info_top".as_ptr(),
        isolate_field_id::kOldAllocationInfoLimit => c"old_allocation_info_limit".as_ptr(),
        isolate_field_id::kJsLimit => c"jslimit".as_ptr(),
        isolate_field_id::kRealJsLimit => c"real_jslimit".as_ptr(),
        isolate_field_id::kNoHeapWriteInterruptRequest => c"no_heap_write_interrupt_request".as_ptr(),
        _ => c"unknown".as_ptr(),
    }
}

pub unsafe fn op_shl(os: *mut ostream, reference: ExternalReference) -> *mut ostream {
    ostream::op_shl_void_ptr(os, reference.raw() as *const rt::c_void);
    if reference.IsIsolateFieldId() {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c" <".as_ptr()),
                GetNameOfIsolateFieldId(reference.GetIsolateFieldId()),
            ),
            c">".as_ptr(),
        );
    } else {
        let fn_ = Runtime::FunctionForEntry(ExternalReference::UnwrapRedirection(ExternalReference::address(
            &raw const reference,
        )));
        if !fn_.is_null() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c" <".as_ptr()), (*fn_).name),
                c".entry>".as_ptr(),
            );
        }
    }
    os
}

pub unsafe fn abort_with_reason(reason: i32) {
    if IsValidAbortReason(reason) {
        let message = GetAbortReason(reason as AbortReason);
        OS::PrintError(c"abort: %s\n".as_ptr(), rt::va!(message));
    } else {
        OS::PrintError(c"abort: <unknown reason: %d>\n".as_ptr(), rt::va!(reason));
    }
    OS::Abort()
}

pub unsafe fn abort_with_sandbox_violation() {
    OS::PrintError(c"\n## V8 sandbox violation detected!\n\n".as_ptr(), rt::va!());
    // We're reporting a sandbox violation so we must disable the sandbox crash
    // filter here (if it is enabled). Otherwise it will treat this crash as a
    // controlled/harmless crash and filter it.
    SandboxTesting::Disable();
    // We must also update the abort mode so that OS::Abort() crashes. Otherwise
    // it would do a normal exit if sandbox testing/fuzzing mode is enabled.
    *g_abort_mode.p() = abort_mode::kDefault;
    OS::Abort()
}

/// An ExternalReference represents a C++ address used in the generated
/// code. All references to C++ functions and variables must be encapsulated
/// in an ExternalReference instance. This is done in order to track the
/// origin of all external references in the code so that they can be bound
/// to the correct addresses when deserializing a heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReference {
    pub raw_: usize,
}

/// Used in the simulator to support different native api calls.
pub type ExternalReference_Type = u32;
impl ExternalReference {
    /// Builtin call.
    /// Address f(v8::internal::Arguments).
    /// default
    pub const BUILTIN_CALL: ExternalReference_Type = 0;
    /// Builtin call returning object pair.
    /// ObjectPair f(v8::internal::Arguments).
    pub const BUILTIN_CALL_PAIR: ExternalReference_Type = 1;
    // TODO(mslekova): Once FAST_C_CALL is supported in the simulator,
    // the following four specific types and their special handling
    // can be removed, as the generic call supports them.

    /// Builtin that takes float arguments and returns an int.
    /// int f(double, double).
    pub const BUILTIN_COMPARE_CALL: ExternalReference_Type = 2;
    /// Builtin call that returns floating point.
    /// double f(double, double).
    pub const BUILTIN_FP_FP_CALL: ExternalReference_Type = 3;
    /// Builtin call that returns floating point.
    /// double f(double).
    pub const BUILTIN_FP_CALL: ExternalReference_Type = 4;
    /// Builtin call that returns floating point.
    /// double f(double, int).
    pub const BUILTIN_FP_INT_CALL: ExternalReference_Type = 5;
    /// Builtin call that returns floating point.
    /// double f(Address tagged_ptr).
    pub const BUILTIN_FP_POINTER_CALL: ExternalReference_Type = 6;
    /// Builtin call that takes a double and returns an int.
    /// int f(double).
    pub const BUILTIN_INT_FP_CALL: ExternalReference_Type = 7;
    /// Direct call to API function callback.
    /// void f(v8::FunctionCallbackInfo&)
    pub const DIRECT_API_CALL: ExternalReference_Type = 8;
    /// Direct call to accessor getter callback.
    /// void f(Local<Name>, PropertyCallbackInfo&)
    /// v8::Intercepted f(Local<Name>, PropertyCallbackInfo&)
    pub const DIRECT_GETTER_CALL: ExternalReference_Type = 9;
    /// Direct call to accessor setter callback.
    /// void f(Local<Name>, Local<Value>, PropertyCallbackInfo&)
    /// v8::Intercepted f(Local<Name>, Local<Value>, PropertyCallbackInfo&)
    pub const DIRECT_SETTER_CALL: ExternalReference_Type = 10;
    /// C call, either representing a fast API call or used in tests.
    /// Can have arbitrary signature from the types supported by the fast API.
    pub const FAST_C_CALL: ExternalReference_Type = 11;

    pub const kExternalReferenceCountIsolateIndependent: i32 = 298;

    pub const kExternalReferenceCountIsolateDependent: i32 = 28;

    #[inline]
    pub unsafe fn new() -> Self { Self { raw_: kNullAddress } }

    #[inline]
    pub unsafe fn Create_IsolateFieldId(id: IsolateFieldId) -> Self { Self::new_IsolateFieldId(id) }

    #[inline]
    pub unsafe fn FromRawAddress(address: usize) -> Self {
        // Use unchecked constructor.
        Self::new_usize_mutrtcvoid(address, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn IsIsolateFieldId(self) -> bool { Self::IsIsolateFieldId_usize(self.raw_) }

    #[inline]
    pub unsafe fn GetIsolateFieldId(self) -> IsolateFieldId {
        let field_id = self.raw_.wrapping_sub(Self::kFirstIsolateFieldIdValue) as IsolateFieldId;
        field_id
    }

    #[inline]
    pub unsafe fn raw(self) -> usize { self.raw_ }

    /// Returns the machine code behind a function pointer or a redirection
    /// trampoline: the symbol table has the function's name for that address.
    /// Returns the same address where a function pointer is one of code.
    pub unsafe fn EntrypointOf(function: usize) -> usize { rt::code_of(function) }

    /// IsolateFieldId's are encoded as `id + kFirstIsolateFieldIdValue` in order
    /// to avoid clash between first IsolateFieldId and kNullAddress.
    pub const kFirstIsolateFieldIdValue: usize = 1;

    #[inline]
    pub unsafe fn IsIsolateFieldId_usize(value: usize) -> bool {
        value >= Self::kFirstIsolateFieldIdValue
            && value < Self::kFirstIsolateFieldIdValue + kNumIsolateFieldIds as usize
    }

    #[inline]
    pub unsafe fn new_usize(address: usize) -> Self {
        let this = Self { raw_: address };
        rt::check!(!this.IsIsolateFieldId(), V8_Fatal, c"!IsIsolateFieldId()");
        this
    }

    #[inline]
    pub unsafe fn new_void_ptr(address: *mut rt::c_void) -> Self {
        let this = Self { raw_: address as usize };
        rt::check!(!this.IsIsolateFieldId(), V8_Fatal, c"!IsIsolateFieldId()");
        this
    }

    /// This is an unchecked constructor, used only in FromRawAddress.
    #[inline]
    pub unsafe fn new_usize_mutrtcvoid(address: usize, p2: *mut rt::c_void) -> Self { Self { raw_: address } }

    #[inline]
    pub unsafe fn new_IsolateFieldId(id: IsolateFieldId) -> Self {
        Self { raw_: (id as usize).wrapping_add(Self::kFirstIsolateFieldIdValue) }
    }
}
