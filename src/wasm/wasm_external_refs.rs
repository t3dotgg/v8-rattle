// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-external-refs.cc, src/wasm/wasm-external-refs.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, KB, NULL_ADDRESS};
use crate::lib::math::{isnan, isnan_f64, sqrt};
use crate::src::base::bounds::{is_in_bounds_u32, is_in_bounds_usize};
use crate::src::base::float16::Float16;
use crate::src::base::logging::{check, check_eq, check_ge, cmp_ne_impl_usize, unreachable, v8_fatal};
use crate::src::base::memory::{
    memory, read_unaligned_value, read_unaligned_value_2, write_unaligned_value, write_unaligned_value_2,
};
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
use crate::src::base::numerics::safe_conversions_impl::{
    DstRangeRelationToSrcRangeImpl, DstRangeRelationToSrcRangeImplUnsigned,
};
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{MAX_INT16, MAX_UINT16, MIN_INT16, SIMD128_SIZE, SYSTEM_POINTER_SIZE};
use crate::src::copies::base::overflowing_math::divide_f32;
use crate::src::execution::frame_constants::{CommonFrameConstants, WasmFrameConstants};
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::numbers::conversions::{ConversionFlag, double_to_float16, flat_string_to_double};
use crate::src::numbers::ieee754::pow;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::utils::memcopy::{mem_copy, mem_move};
use crate::src::utils::utils::{js_max_f32, js_min_f32, printf};
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::effect_handler::EffectHandlerTagIndex;
use crate::src::wasm::leb_helper::LEBHelper;
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::value_type::{CanonicalTypeIndex, TypeIndex, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_module::WireBytesRef;
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmContinuationObject, WasmExceptionTag, WasmSuspenderObject, WasmTrustedInstanceData,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn start_stack_plain(p0: *mut Isolate, p1: *mut StackMemory, p2: usize, p3: usize, p4: usize) {
    start_stack(Ptr::new(p0), Ptr::new(p1), p2, p3, p4)
}

pub unsafe fn suspender_has_js_frames_plain(p0: *mut Isolate) -> i32 { suspender_has_js_frames(Ptr::new(p0)) }

pub unsafe fn suspend_stack_plain(p0: *mut Isolate, p1: *mut StackMemory, p2: usize, p3: usize, p4: usize) {
    suspend_stack(Ptr::new(p0), Ptr::new(p1), p2, p3, p4)
}

pub unsafe fn resume_jspi_stack_plain(
    p0: *mut Isolate,
    p1: *mut StackMemory,
    p2: usize,
    p3: usize,
    p4: usize,
    p5: usize,
) {
    resume_jspi_stack(Ptr::new(p0), Ptr::new(p1), p2, p3, p4, p5)
}

pub unsafe fn resume_wasmfx_stack_plain(p0: *mut Isolate, p1: *mut StackMemory, p2: usize, p3: usize, p4: usize) {
    resume_wasmfx_stack(Ptr::new(p0), Ptr::new(p1), p2, p3, p4)
}

pub unsafe fn suspend_wasmfx_stack_plain(
    p0: *mut Isolate,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
    p5: usize,
    p6: usize,
    p7: u32,
) -> usize {
    suspend_wasmfx_stack(Ptr::new(p0), p1, p2, p3, p4, p5, p6, p7)
}

pub unsafe fn switch_wasmfx_stack_plain(
    p0: *mut Isolate,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
    p5: usize,
    p6: *mut StackMemory,
    p7: usize,
    p8: u32,
) -> usize {
    switch_wasmfx_stack(Ptr::new(p0), p1, p2, p3, p4, p5, Ptr::new(p6), p7, p8)
}

pub unsafe fn return_jspi_stack_plain(p0: *mut Isolate, p1: *mut StackMemory) {
    return_jspi_stack(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn return_wasmfx_stack_plain(p0: *mut Isolate, p1: *mut StackMemory) {
    return_wasmfx_stack(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn retire_stack_plain(p0: *mut Isolate, p1: *mut StackMemory) { retire_stack(Ptr::new(p0), Ptr::new(p1)) }

pub unsafe fn wasmfx_set_wasm_code_plain(p0: *mut StackMemory, p1: *mut WasmCode) {
    wasmfx_set_wasm_code(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn cont_bind_plain(p0: usize, p1: *mut StackMemory, p2: i32, p3: u32) { cont_bind(p0, Ptr::new(p1), p2, p3) }

pub unsafe fn switch_to_the_central_stack_plain(p0: *mut Isolate, p1: usize) -> isize {
    switch_to_the_central_stack(Ptr::new(p0), p1)
}

pub unsafe fn switch_from_the_central_stack_plain(p0: *mut Isolate) { switch_from_the_central_stack(Ptr::new(p0)) }

pub unsafe fn switch_to_the_central_stack_for_js_plain(p0: *mut Isolate, p1: usize) -> isize {
    switch_to_the_central_stack_for_js(Ptr::new(p0), p1)
}

pub unsafe fn switch_from_the_central_stack_for_js_plain(p0: *mut Isolate) {
    switch_from_the_central_stack_for_js(Ptr::new(p0))
}

pub unsafe fn grow_stack_plain(
    p0: *mut Isolate,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: usize,
    p5: usize,
) -> usize {
    grow_stack(Ptr::new(p0), Ptr::new(p1), p2, p3, p4, p5)
}

pub unsafe fn shrink_stack_plain(p0: *mut Isolate, p1: *mut rt::c_void) -> usize {
    shrink_stack(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn f32_trunc_wrapper(data: usize) {
    write_unaligned_value::<f32>(data, rt::math::truncf(read_unaligned_value::<f32>(data)));
}

pub unsafe fn f32_floor_wrapper(data: usize) {
    write_unaligned_value::<f32>(data, rt::math::floorf(read_unaligned_value::<f32>(data)));
}

pub unsafe fn f32_ceil_wrapper(data: usize) {
    write_unaligned_value::<f32>(data, rt::math::ceilf(read_unaligned_value::<f32>(data)));
}

pub unsafe fn f32_nearest_int_wrapper(data: usize) {
    let input = read_unaligned_value::<f32>(data);
    let value: f32 = rt::math::nearbyintf(input);
    write_unaligned_value(data, value);
}

pub unsafe fn f64_trunc_wrapper(data: usize) {
    write_unaligned_value::<f64>(data, rt::math::trunc(read_unaligned_value::<f64>(data)));
}

pub unsafe fn f64_floor_wrapper(data: usize) {
    write_unaligned_value::<f64>(data, rt::math::floor(read_unaligned_value::<f64>(data)));
}

pub unsafe fn f64_ceil_wrapper(data: usize) {
    write_unaligned_value::<f64>(data, rt::math::ceil(read_unaligned_value::<f64>(data)));
}

pub unsafe fn f64_nearest_int_wrapper(data: usize) {
    let input = read_unaligned_value::<f64>(data);
    let value: f64 = rt::math::nearbyint(input);
    write_unaligned_value(data, value);
}

pub unsafe fn int64_to_float32_wrapper(data: usize) {
    let input = read_unaligned_value::<isize>(data);
    write_unaligned_value(data, input as f32);
}

pub unsafe fn uint64_to_float32_wrapper(data: usize) {
    let input = read_unaligned_value::<usize>(data);
    write_unaligned_value(data, input as f32);
}

pub unsafe fn int64_to_float64_wrapper(data: usize) {
    let input = read_unaligned_value::<isize>(data);
    write_unaligned_value(data, input as f64);
}

pub unsafe fn uint64_to_float64_wrapper(data: usize) {
    let input = read_unaligned_value::<usize>(data);
    let result = input as f64;
    write_unaligned_value(data, result);
}

pub unsafe fn float32_to_int64_wrapper(data: usize) -> i32 {
    let input = read_unaligned_value::<f32>(data);
    if is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<isize, f32>,
        _,
        DstRangeRelationToSrcRangeImpl<isize, f32>,
    >(input)
    {
        write_unaligned_value::<isize>(data, rt::f32_to_isize(input));
        return 1;
    }
    0
}

pub unsafe fn float32_to_uint64_wrapper(data: usize) -> i32 {
    let input = read_unaligned_value::<f32>(data);
    if is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<usize, f32>,
        _,
        DstRangeRelationToSrcRangeImplUnsigned<usize, f32>,
    >(input)
    {
        write_unaligned_value::<usize>(data, rt::f32_to_usize(input));
        return 1;
    }
    0
}

pub unsafe fn float64_to_int64_wrapper(data: usize) -> i32 {
    let input = read_unaligned_value::<f64>(data);
    if is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<isize, f64>,
        _,
        DstRangeRelationToSrcRangeImpl<isize, f64>,
    >(input)
    {
        write_unaligned_value::<isize>(data, rt::f64_to_isize(input));
        return 1;
    }
    0
}

pub unsafe fn float64_to_uint64_wrapper(data: usize) -> i32 {
    let input = read_unaligned_value::<f64>(data);
    if is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<usize, f64>,
        _,
        DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
    >(input)
    {
        write_unaligned_value::<usize>(data, rt::f64_to_usize(input));
        return 1;
    }
    0
}

pub unsafe fn float32_to_int64_sat_wrapper(data: usize) {
    let input = read_unaligned_value::<f32>(data);
    if is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<isize, f32>,
        _,
        DstRangeRelationToSrcRangeImpl<isize, f32>,
    >(input)
    {
        write_unaligned_value::<isize>(data, rt::f32_to_isize(input));
        return;
    }
    if isnan(input) {
        write_unaligned_value::<isize>(data, 0);
        return;
    }
    if (input as f64) < 0.0 {
        write_unaligned_value::<isize>(data, isize::MIN);
        return;
    }
    write_unaligned_value::<isize>(data, isize::MAX);
}

pub unsafe fn float32_to_uint64_sat_wrapper(data: usize) {
    let input = read_unaligned_value::<f32>(data);
    if is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<usize, f32>,
        _,
        DstRangeRelationToSrcRangeImplUnsigned<usize, f32>,
    >(input)
    {
        write_unaligned_value::<usize>(data, rt::f32_to_usize(input));
        return;
    }
    if input >= usize::MAX as f32 {
        write_unaligned_value::<usize>(data, usize::MAX);
        return;
    }
    write_unaligned_value::<usize>(data, 0);
}

pub unsafe fn float64_to_int64_sat_wrapper(data: usize) {
    let input = read_unaligned_value::<f64>(data);
    if is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<isize, f64>,
        _,
        DstRangeRelationToSrcRangeImpl<isize, f64>,
    >(input)
    {
        write_unaligned_value::<isize>(data, rt::f64_to_isize(input));
        return;
    }
    if isnan_f64(input) {
        write_unaligned_value::<isize>(data, 0);
        return;
    }
    if input < 0.0 {
        write_unaligned_value::<isize>(data, isize::MIN);
        return;
    }
    write_unaligned_value::<isize>(data, isize::MAX);
}

pub unsafe fn float64_to_uint64_sat_wrapper(data: usize) {
    let input = read_unaligned_value::<f64>(data);
    if is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<usize, f64>,
        _,
        DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
    >(input)
    {
        write_unaligned_value::<usize>(data, rt::f64_to_usize(input));
        return;
    }
    if input >= usize::MAX as f64 {
        write_unaligned_value::<usize>(data, usize::MAX);
        return;
    }
    write_unaligned_value::<usize>(data, 0);
}

pub unsafe fn float16_to_float32_wrapper(data: usize) { write_unaligned_value(data, Float16::read(data).to_float32()); }

pub unsafe fn float32_to_float16_wrapper(data: usize) {
    Ptr::to(&mut Float16::from_float32(read_unaligned_value::<f32>(data))).write(data);
}

pub unsafe fn int64_div_wrapper(data: usize) -> i32 {
    let dividend = read_unaligned_value::<isize>(data);
    let divisor = read_unaligned_value::<isize>(data.wrapping_add(size_of::<isize>()));
    if divisor == 0 {
        return 0;
    }
    if divisor == -1 && dividend == isize::MIN {
        return -1;
    }
    write_unaligned_value::<isize>(data, rt::div(dividend, divisor));
    1
}

pub unsafe fn int64_mod_wrapper(data: usize) -> i32 {
    let dividend = read_unaligned_value::<isize>(data);
    let divisor = read_unaligned_value::<isize>(data.wrapping_add(size_of::<isize>()));
    if divisor == 0 {
        return 0;
    }
    if divisor == -1 && dividend == isize::MIN {
        write_unaligned_value::<isize>(data, 0);
        return 1;
    }
    write_unaligned_value::<isize>(data, rt::rem(dividend, divisor));
    1
}

pub unsafe fn uint64_div_wrapper(data: usize) -> i32 {
    let dividend = read_unaligned_value::<usize>(data);
    let divisor = read_unaligned_value::<usize>(data.wrapping_add(size_of::<usize>()));
    if divisor == 0 {
        return 0;
    }
    write_unaligned_value(data, dividend / divisor);
    1
}

pub unsafe fn uint64_mod_wrapper(data: usize) -> i32 {
    let dividend = read_unaligned_value::<usize>(data);
    let divisor = read_unaligned_value::<usize>(data.wrapping_add(size_of::<usize>()));
    if divisor == 0 {
        return 0;
    }
    write_unaligned_value(data, dividend % divisor);
    1
}

pub unsafe fn word32_rol_wrapper(input: u32, shift: u32) -> u32 {
    (input << (shift & 31)) | input.wrapping_shr(32u32.wrapping_sub(shift) & 31)
}

pub unsafe fn word32_ror_wrapper(input: u32, shift: u32) -> u32 {
    (input >> (shift & 31)) | input.wrapping_shl(32u32.wrapping_sub(shift) & 31)
}

pub unsafe fn word64_rol_wrapper(input: usize, shift: u32) -> usize {
    (input << (shift & 63)) | input.wrapping_shr(64u32.wrapping_sub(shift) & 63)
}

pub unsafe fn word64_ror_wrapper(input: usize, shift: u32) -> usize {
    (input >> (shift & 63)) | input.wrapping_shl(64u32.wrapping_sub(shift) & 63)
}

pub unsafe fn wasm_int128_add_wrapper(data: usize) {
    // Implemented for 32-bit platforms, where __uint128_t is not available.
    let ptr = Ptr::new(data as *mut usize);
    let bh = *ptr.add(0);
    let bl = *ptr.add(1);
    let ah = *ptr.add(2);
    let al = *ptr.add(3);
    let rl = al.wrapping_add(bl);
    let carry = rl < al;
    let rh = ah.wrapping_add(bh).wrapping_add(if carry { 1i32 } else { 0i32 } as usize);
    // Overwrite slots for Operand A.
    *ptr.add(2).m() = rh;
    *ptr.add(3).m() = rl;
}

pub unsafe fn wasm_int128_sub_wrapper(data: usize) {
    // Implemented for 32-bit platforms, where __uint128_t is not available.
    let ptr = Ptr::new(data as *mut usize);
    let bh = *ptr.add(0);
    let bl = *ptr.add(1);
    let ah = *ptr.add(2);
    let al = *ptr.add(3);
    let rl = al.wrapping_sub(bl);
    let borrow = al < bl;
    let rh = ah.wrapping_sub(bh).wrapping_sub(if borrow { 1i32 } else { 0i32 } as usize);
    // Overwrite slots for Operand A.
    *ptr.add(2).m() = rh;
    *ptr.add(3).m() = rl;
}

pub unsafe fn wasm_int64_mul_wide_s_wrapper(data: usize) { unreachable!() }

pub unsafe fn wasm_int64_mul_wide_u_wrapper(data: usize) { unreachable!() }

pub unsafe fn float64_pow_wrapper(data: usize) {
    let x = read_unaligned_value::<f64>(data);
    let y = read_unaligned_value::<f64>(data.wrapping_add(size_of::<f64>()));
    write_unaligned_value(data, pow(x, y));
}

pub unsafe fn simd_float_round_wrapper_ceil(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<f64>()) as i32;
    for i in 0..n {
        let input = read_unaligned_value::<f64>(data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())));
        let value: f64 = rt::math::ceil(input);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_floor(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<f64>()) as i32;
    for i in 0..n {
        let input = read_unaligned_value::<f64>(data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())));
        let value: f64 = rt::math::floor(input);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_nearbyint(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<f64>()) as i32;
    for i in 0..n {
        let input = read_unaligned_value::<f64>(data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())));
        let value: f64 = rt::math::nearbyint(input);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_trunc(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<f64>()) as i32;
    for i in 0..n {
        let input = read_unaligned_value::<f64>(data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())));
        let value: f64 = rt::math::trunc(input);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_ceilf(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<f32>()) as i32;
    for i in 0..n {
        let input = read_unaligned_value::<f32>(data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())));
        let value: f32 = rt::math::ceilf(input);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_floorf(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<f32>()) as i32;
    for i in 0..n {
        let input = read_unaligned_value::<f32>(data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())));
        let value: f32 = rt::math::floorf(input);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_nearbyintf(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<f32>()) as i32;
    for i in 0..n {
        let input = read_unaligned_value::<f32>(data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())));
        let value: f32 = rt::math::nearbyintf(input);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_truncf(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<f32>()) as i32;
    for i in 0..n {
        let input = read_unaligned_value::<f32>(data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())));
        let value: f32 = rt::math::truncf(input);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_f16_abs(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input =
            read_unaligned_value_2::<Float16>(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_abs(input);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_f16_ceil(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input =
            read_unaligned_value_2::<Float16>(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_ceil(input);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_f16_floor(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input =
            read_unaligned_value_2::<Float16>(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_floor(input);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_f16_nearest_int(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input =
            read_unaligned_value_2::<Float16>(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_nearest_int(input);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_f16_neg(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input =
            read_unaligned_value_2::<Float16>(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_neg(input);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_f16_sqrt(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input =
            read_unaligned_value_2::<Float16>(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_sqrt(input);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float_round_wrapper_f16_trunc(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input =
            read_unaligned_value_2::<Float16>(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_trunc(input);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn f64x2_ceil_wrapper(data: usize) { simd_float_round_wrapper_ceil(data); }

pub unsafe fn f64x2_floor_wrapper(data: usize) { simd_float_round_wrapper_floor(data); }

pub unsafe fn f64x2_trunc_wrapper(data: usize) { simd_float_round_wrapper_trunc(data); }

pub unsafe fn f64x2_nearest_int_wrapper(data: usize) { simd_float_round_wrapper_nearbyint(data); }

pub unsafe fn f32x4_ceil_wrapper(data: usize) { simd_float_round_wrapper_ceilf(data); }

pub unsafe fn f32x4_floor_wrapper(data: usize) { simd_float_round_wrapper_floorf(data); }

pub unsafe fn f32x4_trunc_wrapper(data: usize) { simd_float_round_wrapper_truncf(data); }

pub unsafe fn f32x4_nearest_int_wrapper(data: usize) { simd_float_round_wrapper_nearbyintf(data); }

pub unsafe fn f16_abs(a: Float16) -> Float16 { Float16::from_bits(a.get_bits() & 0x7fff) }

pub unsafe fn f16x8_abs_wrapper(data: usize) { simd_float_round_wrapper_f16_abs(data); }

pub unsafe fn f16_neg(a: Float16) -> Float16 { Float16::from_bits(a.get_bits() ^ 0x8000) }

pub unsafe fn f16x8_neg_wrapper(data: usize) { simd_float_round_wrapper_f16_neg(data); }

pub unsafe fn f16_sqrt(a: Float16) -> Float16 { Float16::from_float32(sqrt(a.to_float32())) }

pub unsafe fn f16x8_sqrt_wrapper(data: usize) { simd_float_round_wrapper_f16_sqrt(data); }

pub unsafe fn f16_ceil(a: Float16) -> Float16 { Float16::from_float32(rt::math::ceilf(a.to_float32())) }

pub unsafe fn f16x8_ceil_wrapper(data: usize) { simd_float_round_wrapper_f16_ceil(data); }

pub unsafe fn f16_floor(a: Float16) -> Float16 { Float16::from_float32(rt::math::floorf(a.to_float32())) }

pub unsafe fn f16x8_floor_wrapper(data: usize) { simd_float_round_wrapper_f16_floor(data); }

pub unsafe fn f16_trunc(a: Float16) -> Float16 { Float16::from_float32(rt::math::truncf(a.to_float32())) }

pub unsafe fn f16x8_trunc_wrapper(data: usize) { simd_float_round_wrapper_f16_trunc(data); }

pub unsafe fn f16_nearest_int(a: Float16) -> Float16 { Float16::from_float32(rt::math::nearbyintf(a.to_float32())) }

pub unsafe fn f16x8_nearest_int_wrapper(data: usize) { simd_float_round_wrapper_f16_nearest_int(data); }

pub unsafe fn simd_float16_bin_wrapper_f16_eq(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::read(data.wrapping_add(i as usize * size_of::<Float16>()));
        let rhs =
            Float16::read(data.wrapping_add(SIMD128_SIZE as usize).wrapping_add(i as usize * size_of::<Float16>()));
        let value = f16_eq(lhs, rhs);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<i16>())), value);
    }
}

pub unsafe fn simd_float16_bin_wrapper_f16_le(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::read(data.wrapping_add(i as usize * size_of::<Float16>()));
        let rhs =
            Float16::read(data.wrapping_add(SIMD128_SIZE as usize).wrapping_add(i as usize * size_of::<Float16>()));
        let value = f16_le(lhs, rhs);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<i16>())), value);
    }
}

pub unsafe fn simd_float16_bin_wrapper_f16_lt(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::read(data.wrapping_add(i as usize * size_of::<Float16>()));
        let rhs =
            Float16::read(data.wrapping_add(SIMD128_SIZE as usize).wrapping_add(i as usize * size_of::<Float16>()));
        let value = f16_lt(lhs, rhs);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<i16>())), value);
    }
}

pub unsafe fn simd_float16_bin_wrapper_f16_ne(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::read(data.wrapping_add(i as usize * size_of::<Float16>()));
        let rhs =
            Float16::read(data.wrapping_add(SIMD128_SIZE as usize).wrapping_add(i as usize * size_of::<Float16>()));
        let value = f16_ne(lhs, rhs);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<i16>())), value);
    }
}

pub unsafe fn simd_float16_bin_wrapper_f16_add(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::read(data.wrapping_add(i as usize * size_of::<Float16>()));
        let rhs =
            Float16::read(data.wrapping_add(SIMD128_SIZE as usize).wrapping_add(i as usize * size_of::<Float16>()));
        let value = f16_add(lhs, rhs);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float16_bin_wrapper_f16_div(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::read(data.wrapping_add(i as usize * size_of::<Float16>()));
        let rhs =
            Float16::read(data.wrapping_add(SIMD128_SIZE as usize).wrapping_add(i as usize * size_of::<Float16>()));
        let value = f16_div(lhs, rhs);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float16_bin_wrapper_f16_max(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::read(data.wrapping_add(i as usize * size_of::<Float16>()));
        let rhs =
            Float16::read(data.wrapping_add(SIMD128_SIZE as usize).wrapping_add(i as usize * size_of::<Float16>()));
        let value = f16_max(lhs, rhs);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float16_bin_wrapper_f16_min(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::read(data.wrapping_add(i as usize * size_of::<Float16>()));
        let rhs =
            Float16::read(data.wrapping_add(SIMD128_SIZE as usize).wrapping_add(i as usize * size_of::<Float16>()));
        let value = f16_min(lhs, rhs);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float16_bin_wrapper_f16_mul(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::read(data.wrapping_add(i as usize * size_of::<Float16>()));
        let rhs =
            Float16::read(data.wrapping_add(SIMD128_SIZE as usize).wrapping_add(i as usize * size_of::<Float16>()));
        let value = f16_mul(lhs, rhs);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float16_bin_wrapper_f16_pmax(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::read(data.wrapping_add(i as usize * size_of::<Float16>()));
        let rhs =
            Float16::read(data.wrapping_add(SIMD128_SIZE as usize).wrapping_add(i as usize * size_of::<Float16>()));
        let value = f16_pmax(lhs, rhs);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float16_bin_wrapper_f16_pmin(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::read(data.wrapping_add(i as usize * size_of::<Float16>()));
        let rhs =
            Float16::read(data.wrapping_add(SIMD128_SIZE as usize).wrapping_add(i as usize * size_of::<Float16>()));
        let value = f16_pmin(lhs, rhs);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float16_bin_wrapper_f16_sub(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::read(data.wrapping_add(i as usize * size_of::<Float16>()));
        let rhs =
            Float16::read(data.wrapping_add(SIMD128_SIZE as usize).wrapping_add(i as usize * size_of::<Float16>()));
        let value = f16_sub(lhs, rhs);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn f16_eq(a: Float16, b: Float16) -> i16 {
    (if a.to_float32() == b.to_float32() { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn f16x8_eq_wrapper(data: usize) { simd_float16_bin_wrapper_f16_eq(data); }

pub unsafe fn f16_ne(a: Float16, b: Float16) -> i16 {
    (if a.to_float32() != b.to_float32() { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn f16x8_ne_wrapper(data: usize) { simd_float16_bin_wrapper_f16_ne(data); }

pub unsafe fn f16_lt(a: Float16, b: Float16) -> i16 {
    (if a.to_float32() < b.to_float32() { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn f16x8_lt_wrapper(data: usize) { simd_float16_bin_wrapper_f16_lt(data); }

pub unsafe fn f16_le(a: Float16, b: Float16) -> i16 {
    (if a.to_float32() <= b.to_float32() { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn f16x8_le_wrapper(data: usize) { simd_float16_bin_wrapper_f16_le(data); }

pub unsafe fn f16_add(a: Float16, b: Float16) -> Float16 { Float16::from_float32(a.to_float32() + b.to_float32()) }

pub unsafe fn f16x8_add_wrapper(data: usize) { simd_float16_bin_wrapper_f16_add(data); }

pub unsafe fn f16_sub(a: Float16, b: Float16) -> Float16 { Float16::from_float32(a.to_float32() - b.to_float32()) }

pub unsafe fn f16x8_sub_wrapper(data: usize) { simd_float16_bin_wrapper_f16_sub(data); }

pub unsafe fn f16_mul(a: Float16, b: Float16) -> Float16 { Float16::from_float32(a.to_float32() * b.to_float32()) }

pub unsafe fn f16x8_mul_wrapper(data: usize) { simd_float16_bin_wrapper_f16_mul(data); }

pub unsafe fn f16_div(a: Float16, b: Float16) -> Float16 {
    Float16::from_float32(divide_f32(a.to_float32(), b.to_float32()))
}

pub unsafe fn f16x8_div_wrapper(data: usize) { simd_float16_bin_wrapper_f16_div(data); }

pub unsafe fn f16_min(a: Float16, b: Float16) -> Float16 {
    Float16::from_float32(js_min_f32(a.to_float32(), b.to_float32()))
}

pub unsafe fn f16x8_min_wrapper(data: usize) { simd_float16_bin_wrapper_f16_min(data); }

pub unsafe fn f16_max(a: Float16, b: Float16) -> Float16 {
    Float16::from_float32(js_max_f32(a.to_float32(), b.to_float32()))
}

pub unsafe fn f16x8_max_wrapper(data: usize) { simd_float16_bin_wrapper_f16_max(data); }

pub unsafe fn f16_pmin(a: Float16, b: Float16) -> Float16 {
    Float16::from_float32(rt::min(a.to_float32(), b.to_float32()))
}

pub unsafe fn f16x8_pmin_wrapper(data: usize) { simd_float16_bin_wrapper_f16_pmin(data); }

pub unsafe fn f16_pmax(a: Float16, b: Float16) -> Float16 {
    Float16::from_float32(rt::max(a.to_float32(), b.to_float32()))
}

pub unsafe fn f16x8_pmax_wrapper(data: usize) { simd_float16_bin_wrapper_f16_pmax(data); }

pub unsafe fn simd_float_un_wrapper_convert_to_f16_s(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<i16>()) as i32;
    for i in 0..n {
        let input = read_unaligned_value::<i16>(data.wrapping_add((i as usize).wrapping_mul(size_of::<i16>())));
        let value = convert_to_f16_s(input);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<i16>())), value);
    }
}

pub unsafe fn simd_float_un_wrapper_convert_to_f16_u(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<u16>()) as i32;
    for i in 0..n {
        let input = read_unaligned_value::<u16>(data.wrapping_add((i as usize).wrapping_mul(size_of::<u16>())));
        let value = convert_to_f16_u(input);
        write_unaligned_value_2(data.wrapping_add((i as usize).wrapping_mul(size_of::<u16>())), value);
    }
}

pub unsafe fn simd_float_un_wrapper_convert_to_int_s(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input =
            read_unaligned_value_2::<Float16>(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = convert_to_int_s(input);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn simd_float_un_wrapper_convert_to_int_u(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input =
            read_unaligned_value_2::<Float16>(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = convert_to_int_u(input);
        write_unaligned_value(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())), value);
    }
}

pub unsafe fn convert_to_int_s(val: Float16) -> i16 {
    let f32_ = val.to_float32();
    if isnan(f32_) {
        return 0;
    }
    if f32_ > MAX_INT16 as f32 {
        return MAX_INT16 as i16;
    }
    if f32_ < MIN_INT16 as f32 {
        return MIN_INT16 as i16;
    }
    rt::f32_to_i16(f32_)
}

pub unsafe fn convert_to_int_u(val: Float16) -> u16 {
    let f32_ = val.to_float32();
    if isnan(f32_) {
        return 0;
    }
    if f32_ > MAX_UINT16 as f32 {
        return MAX_UINT16 as u16;
    }
    if f32_ < 0.0 {
        return 0;
    }
    rt::f32_to_u16(f32_)
}

pub unsafe fn i16x8_sconvert_f16x8_wrapper(data: usize) { simd_float_un_wrapper_convert_to_int_s(data); }

pub unsafe fn i16x8_uconvert_f16x8_wrapper(data: usize) { simd_float_un_wrapper_convert_to_int_u(data); }

pub unsafe fn convert_to_f16_s(val: i16) -> Float16 { Float16::from_float32(val as f32) }

pub unsafe fn f16x8_sconvert_i16x8_wrapper(data: usize) { simd_float_un_wrapper_convert_to_f16_s(data); }

pub unsafe fn convert_to_f16_u(val: u16) -> Float16 { Float16::from_float32(val as f32) }

pub unsafe fn f16x8_uconvert_i16x8_wrapper(data: usize) { simd_float_un_wrapper_convert_to_f16_u(data); }

pub unsafe fn f32x4_promote_low_f16x8_wrapper(data: usize) {
    // Result is stored in the same buffer, so read all values to local
    // stack variables first.
    let a = Float16::read(data);
    let b = Float16::read(data.wrapping_add(size_of::<Float16>()));
    let c = Float16::read(data.wrapping_add(2 * size_of::<Float16>()));
    let d = Float16::read(data.wrapping_add(3 * size_of::<Float16>()));
    write_unaligned_value(data, a.to_float32());
    write_unaligned_value(data.wrapping_add(size_of::<f32>()), b.to_float32());
    write_unaligned_value(data.wrapping_add(2 * size_of::<f32>()), c.to_float32());
    write_unaligned_value(data.wrapping_add(3 * size_of::<f32>()), d.to_float32());
}

pub unsafe fn f16x8_demote_f32x4_zero_wrapper(data: usize) {
    for i in 0..4i32 {
        let input = read_unaligned_value::<f32>(data.wrapping_add(i as usize * size_of::<f32>()));
        Ptr::to(&mut Float16::from_float32(input)).write(data.wrapping_add(i as usize * size_of::<Float16>()));
    }
    for i in 4..8i32 {
        write_unaligned_value_2(data.wrapping_add(i as usize * size_of::<Float16>()), Float16::from_float32(0.0));
    }
}

pub unsafe fn f16x8_demote_f64x2_zero_wrapper(data: usize) {
    for i in 0..2i32 {
        let input = read_unaligned_value::<f64>(data.wrapping_add(i as usize * size_of::<f64>()));
        write_unaligned_value(data.wrapping_add(i as usize * size_of::<u16>()), double_to_float16(input));
    }
    for i in 2..8i32 {
        write_unaligned_value_2(data.wrapping_add(i as usize * size_of::<Float16>()), Float16::from_float32(0.0));
    }
}

pub unsafe fn simd_float16_fma_wrapper_qfma(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let offset = data.wrapping_add(i as usize * size_of::<Float16>());
        let a = Float16::read(offset);
        let b = Float16::read(offset.wrapping_add(SIMD128_SIZE as usize));
        let c = Float16::read(offset.wrapping_add((2 * SIMD128_SIZE) as usize));
        let value = qfma(a.to_float32(), b.to_float32(), c.to_float32());
        Ptr::to(&mut Float16::from_float32(value)).write(offset);
    }
}

pub unsafe fn simd_float16_fma_wrapper_qfms(data: usize) {
    let n = (SIMD128_SIZE as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let offset = data.wrapping_add(i as usize * size_of::<Float16>());
        let a = Float16::read(offset);
        let b = Float16::read(offset.wrapping_add(SIMD128_SIZE as usize));
        let c = Float16::read(offset.wrapping_add((2 * SIMD128_SIZE) as usize));
        let value = qfms(a.to_float32(), b.to_float32(), c.to_float32());
        Ptr::to(&mut Float16::from_float32(value)).write(offset);
    }
}

pub unsafe fn qfma(a: f32, b: f32, c: f32) -> f32 { a * b + c }

pub unsafe fn f16x8_qfma_wrapper(data: usize) { simd_float16_fma_wrapper_qfma(data); }

pub unsafe fn qfms(a: f32, b: f32, c: f32) -> f32 { -(a * b) + c }

pub unsafe fn f16x8_qfms_wrapper(data: usize) { simd_float16_fma_wrapper_qfms(data); }

#[inline]
pub unsafe fn effective_address(
    trusted_data: Tagged<WasmTrustedInstanceData>,
    mem_index: u32,
    index: usize,
) -> Ptr<u8> {
    // `index` was bounds-checked in the caller.
    // DCHECK_LE(index, trusted_data->memory_size(mem_index));
    trusted_data.memory_base(mem_index).add(index)
}

pub const MEM_OP_SUCCESS: i32 = 1;

pub const OUT_OF_BOUNDS: i32 = 0;

pub unsafe fn data_drop_wrapper(trusted_data_addr: usize, segment_index: u32) {
    let trusted_data = trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(
        TaggedObject::with_usize(trusted_data_addr),
    );
    // The segment index was statically validated so we do not need a bounds check
    // here.
    trusted_data.data_segments().set(segment_index, Ptr::to(&mut WireBytesRef::new()));
}

/// The return type is {int32_t} instead of {bool} to enforce the compiler to
/// zero-extend the result in the return register.
pub unsafe fn memory_init_wrapper(
    trusted_data_addr: usize,
    mem_index: u32,
    dst: usize,
    src: u32,
    seg_index: u32,
    size: u32,
) -> i32 {
    let trusted_data = trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(
        TaggedObject::with_usize(trusted_data_addr),
    );
    let mem_size = trusted_data.memory_size(mem_index);
    if !is_in_bounds_usize(dst, size as usize, mem_size) {
        return OUT_OF_BOUNDS;
    }
    let segment_source = trusted_data.data_segments().get(seg_index);
    if !is_in_bounds_u32(src, size, segment_source.length()) {
        return OUT_OF_BOUNDS;
    }
    let wire_bytes = trusted_data.native_module().wire_bytes();
    let start = wire_bytes.data().offset(segment_source.offset() as isize).offset(src as isize);
    rt::memcpy(
        effective_address(trusted_data, mem_index, dst).cast::<rt::c_void>(),
        start.cast::<rt::c_void>(),
        size as usize,
    );
    MEM_OP_SUCCESS
}

/// The return type is {int32_t} instead of {bool} to enforce the compiler to
/// zero-extend the result in the return register.
pub unsafe fn memory_copy_wrapper(
    trusted_data_addr: usize,
    dst_mem_index: u32,
    src_mem_index: u32,
    dst: usize,
    src: usize,
    size: usize,
) -> i32 {
    let trusted_data = trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(
        TaggedObject::with_usize(trusted_data_addr),
    );
    let dst_mem_size = trusted_data.memory_size(dst_mem_index);
    let src_mem_size = trusted_data.memory_size(src_mem_index);
    if !is_in_bounds_usize(dst, size, dst_mem_size) {
        return OUT_OF_BOUNDS;
    }
    if !is_in_bounds_usize(src, size, src_mem_size) {
        return OUT_OF_BOUNDS;
    }
    // Use std::memmove, because the ranges can overlap.
    rt::memmove(
        effective_address(trusted_data, dst_mem_index, dst).cast::<rt::c_void>(),
        effective_address(trusted_data, src_mem_index, src).cast::<rt::c_void>(),
        size,
    );
    MEM_OP_SUCCESS
}

/// The return type is {int32_t} instead of {bool} to enforce the compiler to
/// zero-extend the result in the return register.
pub unsafe fn memory_fill_wrapper(trusted_data_addr: usize, mem_index: u32, dst: usize, value: u8, size: usize) -> i32 {
    let trusted_data = trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(
        TaggedObject::with_usize(trusted_data_addr),
    );
    let mem_size = trusted_data.memory_size(mem_index);
    if !is_in_bounds_usize(dst, size, mem_size) {
        return OUT_OF_BOUNDS;
    }
    rt::memset(effective_address(trusted_data, mem_index, dst).cast::<rt::c_void>(), value as i32, size);
    MEM_OP_SUCCESS
}

#[inline]
pub unsafe fn array_element_address(array: Tagged<WasmArray>, index: u32, element_size_bytes: i32) -> Ptr<rt::c_void> {
    Ptr::new(
        array
            .base
            .base
            .ptr()
            .wrapping_add(array.header_size() as usize)
            .wrapping_sub(HEAP_OBJECT_TAG as usize)
            .wrapping_add(index.wrapping_mul(element_size_bytes as u32) as usize) as *mut rt::c_void,
    )
}

/// Assumes copy ranges are in-bounds and length > 0.
#[cfg_attr(sanitizer, sanitize(thread = "off"))]
pub unsafe fn array_copy_wrapper(
    raw_dst_array: usize,
    dst_index: u32,
    raw_src_array: usize,
    src_index: u32,
    length: u32,
) {
    rt::dcheck!(length > 0);
    let dst_array = cast::<WasmArray, Object, _, Tagged<WasmArray>>(TaggedObject::with_usize(raw_dst_array));
    let src_array = cast::<WasmArray, Object, _, Tagged<WasmArray>>(TaggedObject::with_usize(raw_src_array));
    let overlapping_ranges = dst_array.base.base.ptr() == src_array.base.base.ptr()
        && if dst_index < src_index {
            dst_index.wrapping_add(length) > src_index
        } else {
            src_index.wrapping_add(length) > dst_index
        };
    let element_type = src_array.map().wasm_type_info().element_type();
    if element_type.is_ref() {
        let dst_slot = dst_array.element_slot(dst_index);
        let src_slot = src_array.element_slot(src_index);
        let heap = Isolate::Current().heap_mut();
        if overlapping_ranges {
            heap.move_range_compressed_object_slot(
                dst_array.base,
                dst_slot,
                src_slot,
                length,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            heap.copy_range_compressed_object_slot(
                dst_array.base,
                dst_slot,
                src_slot,
                length,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    } else {
        let element_size_bytes = element_type.value_kind_size() as i32;
        let dst = array_element_address(dst_array, dst_index, element_size_bytes);
        let src = array_element_address(src_array, src_index, element_size_bytes);
        let copy_size = length.wrapping_mul(element_size_bytes as u32) as usize;
        if overlapping_ranges {
            mem_move(dst, src, copy_size);
        } else {
            mem_copy(dst, src, copy_size);
        }
    }
}

/// The initial value is passed as an int64_t on the stack. Cannot handle s128
/// other than 0.
#[cfg_attr(sanitizer, sanitize(thread = "off"))]
pub unsafe fn array_fill_wrapper(
    raw_array: usize,
    index: u32,
    length: u32,
    emit_write_barrier: u32,
    raw_type: u32,
    initial_value_addr: usize,
) {
    let array = cast::<WasmArray, Object, _, Tagged<WasmArray>>(TaggedObject::with_usize(raw_array));
    let type_ = ValueType::from_raw_bit_field(raw_type);
    let initial_element_address = array_element_address(array, index, type_.value_kind_size() as i32).cast::<i8>();
    let bytes_to_set = length.wrapping_mul(type_.value_kind_size() as u32) as i32;
    // We implement the general case by setting the first 8 bytes manually, then
    // filling the rest by exponentially growing {memcpy}s.

    check_ge!(bytes_to_set as usize, size_of::<isize>(), c"static_cast<size_t>(bytes_to_set) >= sizeof(int64_t)");
    match type_.kind() {
        ValueKind::I64 | ValueKind::F64 => {
            // Stack pointers are only aligned to 4 bytes.
            let initial_value = read_unaligned_value::<isize>(initial_value_addr);
            if initial_value == 0 {
                rt::memset(initial_element_address.cast::<rt::c_void>(), 0i32, bytes_to_set as usize);
                return;
            }
            // Array elements are only aligned to 4 bytes, therefore
            // `initial_element_address` may be misaligned as a 64-bit pointer.
            write_unaligned_value(initial_element_address.raw() as usize, initial_value);
        }
        ValueKind::I32 | ValueKind::F32 => {
            let initial_value = *Ptr::new(initial_value_addr as *mut i32);
            if initial_value == 0 {
                rt::memset(initial_element_address.cast::<rt::c_void>(), 0i32, bytes_to_set as usize);
                return;
            }
            let base = initial_element_address.cast::<i32>();
            let p = base.add(1);
            *p.m() = initial_value;
            *base.add(0).m() = *p;
        }
        ValueKind::F16 | ValueKind::I16 => {
            // The array.fill input is an i32!
            let initial_value = *Ptr::new(initial_value_addr as *mut i32) as i16;
            if initial_value == 0 {
                rt::memset(initial_element_address.cast::<rt::c_void>(), 0i32, bytes_to_set as usize);
                return;
            }
            let base = initial_element_address.cast::<i16>();
            let p = base.add(1);
            let p_3 = base.add(2);
            let p_2 = base.add(3);
            *p_2.m() = initial_value;
            *p_3.m() = *p_2;
            *p.m() = *p_3;
            *base.add(0).m() = *p;
        }
        ValueKind::I8 => {
            // The array.fill input is an i32!
            let initial_value = *Ptr::new(initial_value_addr as *mut i32) as i8;
            if initial_value == 0 {
                rt::memset(initial_element_address.cast::<rt::c_void>(), 0i32, bytes_to_set as usize);
                return;
            }
            let base = initial_element_address;
            for i in 0..size_of::<isize>() {
                *base.add(i).m() = initial_value;
            }
        }
        ValueKind::RefNull | ValueKind::Ref => {
            let uncompressed_pointer = read_unaligned_value::<isize>(initial_value_addr);
            let base = initial_element_address.cast::<i32>();
            let p = base.add(1);
            *p.m() = uncompressed_pointer as i32;
            *base.add(0).m() = *p;
        }
        ValueKind::S128 => {
            // S128 can only be filled with zeros.
            // DCHECK_EQ(base::ReadUnalignedValue<int64_t>(initial_value_addr), 0);
            rt::memset(initial_element_address.cast::<rt::c_void>(), 0i32, bytes_to_set as usize);
            return;
        }
        ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
            unreachable!();
        }
    }
    let mut bytes_already_set = size_of::<isize>() as i32;
    while bytes_already_set.wrapping_mul(2) <= bytes_to_set {
        rt::memcpy(
            initial_element_address.offset(bytes_already_set as isize).cast::<rt::c_void>(),
            initial_element_address.cast::<rt::c_void>(),
            bytes_already_set as usize,
        );
        bytes_already_set = bytes_already_set.wrapping_mul(2);
    }
    if bytes_already_set < bytes_to_set {
        rt::memcpy(
            initial_element_address.offset(bytes_already_set as isize).cast::<rt::c_void>(),
            initial_element_address.cast::<rt::c_void>(),
            bytes_to_set.wrapping_sub(bytes_already_set) as usize,
        );
    }
    if emit_write_barrier != 0 {
        rt::dcheck!(type_.base.is_ref());
        let isolate = Isolate::Current();
        let start = CompressedObjectSlot::new(initial_element_address.raw() as usize);
        let end = CompressedObjectSlot::new(initial_element_address.offset(bytes_to_set as isize).raw() as usize);
        WriteBarrier::for_range(isolate.heap_mut(), array.base, start, end);
    }
}

pub unsafe fn flat_string_to_f64(string_address: usize) -> f64 {
    let s = cast::<String, Object, _, Tagged<String>>(TaggedObject::with_usize(string_address));
    flat_string_to_double(s, ConversionFlag::ALLOW_TRAILING_JUNK, f64::NAN)
}

#[inline(always)]
pub unsafe fn resume_stack(
    isolate: Ptr<Isolate>,
    from: Ptr<StackMemory>,
    to: Ptr<StackMemory>,
    sp: usize,
    fp: usize,
    pc: usize,
) {
    isolate.switch_stacks_inactive(from, to, sp, fp, pc);
    rt::dcheck!(!to.jmpbuf().is_on_central_stack);
}

#[inline(always)]
pub unsafe fn suspend_stack_stack_memory(
    isolate: Ptr<Isolate>,
    from: Ptr<StackMemory>,
    to: Ptr<StackMemory>,
    sp: usize,
    fp: usize,
    pc: usize,
) {
    isolate.switch_stacks_suspended(from, to, sp, fp, pc);
    rt::dcheck!(!from.jmpbuf().is_on_central_stack);
}

#[inline(always)]
pub unsafe fn return_stack_with_to(isolate: Ptr<Isolate>, from: Ptr<StackMemory>, to: Ptr<StackMemory>) {
    isolate.switch_stacks_retired(from, to, NULL_ADDRESS, NULL_ADDRESS, NULL_ADDRESS);
}

/// Called from the stack switching builtins to handle some of the
/// platform-independent stack switching logic: updating the stack limit,
/// validating the switch, debug traces, managing the stack memory, etc.
pub unsafe fn start_stack(isolate: Ptr<Isolate>, to: Ptr<StackMemory>, sp: usize, fp: usize, pc: usize) {
    let from = isolate.isolate_data_mut().active_stack();
    if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
        printf(c"Switch from stack %d to %d (start)\n".p(), rt::va!(from.id(), to.id()));
    }
    isolate.isolate_data_mut().active_suspender().set_stack(Ptr::null());
    resume_stack(isolate, from, to, sp, fp, pc);
}

/// The active stack is checked inline in the wasm-to-js wrapper. This only
/// checks the inactive stacks.
pub unsafe fn suspender_has_js_frames(isolate: Ptr<Isolate>) -> i32 {
    let from_stack = isolate.isolate_data_mut().active_stack();
    let suspender = isolate.isolate_data_mut().active_suspender();
    if !suspender.has_parent() {
        // This is the sentinel suspender. It only exists to represent the parent of
        // the first actual suspender, but it is not suspendable.
        return true as i32;
    }
    let parent = suspender.parent();
    let to_stack = parent.stack();
    let mut stack = from_stack;
    while stack != to_stack {
        if stack.jmpbuf().is_on_central_stack {
            return true as i32;
        }
        stack = stack.jmpbuf().parent;
    }
    false as i32
}

pub unsafe fn suspend_stack(isolate: Ptr<Isolate>, to: Ptr<StackMemory>, sp: usize, fp: usize, pc: usize) {
    let from = isolate.isolate_data_mut().active_stack();
    let suspender = isolate.isolate_data_mut().active_suspender();
    // DCHECK_NULL(suspender->stack());
    suspender.set_stack(from);
    suspender.parent().set_stack(Ptr::null());
    suspender.clear_parent();
    if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
        printf(c"Switch from stack %d to %d (suspend)\n".p(), rt::va!(from.id(), to.id()));
    }
    suspend_stack_stack_memory(isolate, from, to, sp, fp, pc);
}

pub unsafe fn resume_jspi_stack(
    isolate: Ptr<Isolate>,
    to: Ptr<StackMemory>,
    sp: usize,
    fp: usize,
    pc: usize,
    suspender_raw: usize,
) {
    let suspender_obj = TaggedObject::with_usize(suspender_raw);
    let suspender = trusted_cast::<WasmSuspenderObject, Object, _, Tagged<WasmSuspenderObject>>(suspender_obj);
    let active_suspender = isolate.isolate_data_mut().active_suspender();
    let from = isolate.isolate_data_mut().active_stack();
    // DCHECK_NULL(active_suspender->stack());
    active_suspender.set_stack(from);
    suspender.set_parent(active_suspender, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    suspender.set_stack(Ptr::null());
    if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
        printf(c"Switch from stack %d to %d (resume)\n".p(), rt::va!(from.id(), to.id()));
    }
    isolate.isolate_data_mut().set_active_suspender(suspender);
    resume_stack(isolate, from, to, sp, fp, pc);
}

pub unsafe fn resume_wasmfx_stack(isolate: Ptr<Isolate>, to: Ptr<StackMemory>, sp: usize, fp: usize, pc: usize) {
    let from = isolate.isolate_data_mut().active_stack();
    to.set_current_continuation(Tagged::new());
    // We must not visit bound arguments after the stack has been resumed.
    to.clear_bound_args();
    if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
        printf(c"Switch from stack %d to %d (resume)\n".p(), rt::va!(from.id(), to.id()));
    }
    resume_stack(isolate, from, to, sp, fp, pc);
}

pub unsafe fn find_wasmfx_handler_stack(
    isolate: Ptr<Isolate>,
    wanted_tag_raw: usize,
    is_switch: bool,
    target_sp: Ptr<usize>,
    target_fp: Ptr<usize>,
    target_pc: Ptr<usize>,
    sig: Ptr<CanonicalTypeIndex>,
) -> Ptr<StackMemory> {
    let tag_obj = TaggedObject::with_usize(wanted_tag_raw);
    let wanted_tag = cast::<WasmExceptionTag, Object, _, Tagged<WasmExceptionTag>>(tag_obj);
    let from = isolate.isolate_data_mut().active_stack();
    let mut to = from.jmpbuf().parent;
    // Search the innermost effect handler with a matching tag.
    // Unlike exception handling, we don't need to look at each frame. Only the
    // top frame of each stack can have an effect handler.
    loop {
        // The first frame must be the WasmFXResume, WasmFXResumeThrow or
        // WasmFXResumeThrowRef builtin with type WASM_STACK_EXIT.
        *target_fp.m() = to.jmpbuf().fp;
        let mut type_ = StackFrame::marker_to_type(*memory::<isize>(
            (*target_fp).wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize),
        ));
        if type_ != StackFrame::WASM_STACK_EXIT {
            // Only a WasmFX or JSPI builtin frame can appear at the top of a stack.
            // If this is a JSPI frame, we are about to suspend past JS frames which
            // is not allowed, stop the search.
            check_eq!(type_, StackFrame::WASM_JSPI, c"type == StackFrame::WASM_JSPI");
            break;
        }
        // The caller frame is the WASM frame that contains the handler table.
        *target_pc.m() = StackFrame::read_pc(Ptr::new(
            (*target_fp).wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize,
        ));
        *target_sp.m() = (*target_fp).wrapping_add(CommonFrameConstants::CALLER_SP_OFFSET as usize);
        *target_fp.m() = *memory::<usize>(*target_fp + CommonFrameConstants::CALLER_FP_OFFSET as usize);
        type_ = StackFrame::marker_to_type(*memory::<isize>(
            (*target_fp).wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize),
        ));
        check_eq!(type_, StackFrame::WASM, c"type == StackFrame::WASM");
        // Get the handler table and search for a matching tag.
        let wasm_code = to.wasm_code();
        rt::dcheck!(!wasm_code.is_null());
        // Establish a release-acquire relationship with
        // NativeModule::publish_code_locked. Although hardware synchronization is
        // guaranteed transitively via the instruction cache flushing barriers (or
        // x64 TSO) when publishing JIT code, C++ compilers and TSan do not
        // understand this JIT-to-C++ data flow and report a false positive data
        // race.
        let effect_handlers = wasm_code.effect_handlers();
        let trusted_instance_data_obj = TaggedObject::with_usize(*memory::<usize>(
            (*target_fp).wrapping_add(WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET as usize),
        ));
        let trusted_instance_data = trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(
            trusted_instance_data_obj,
        );
        let mut effect_handlers_ptr = effect_handlers.data();
        while effect_handlers_ptr != effect_handlers.end() {
            let call_offset = LEBHelper::read_u32v(effect_handlers_ptr.p());
            let tag_index: EffectHandlerTagIndex = {
                let v = rt::room!(EffectHandlerTagIndex);
                *v.tag_and_kind().m() = LEBHelper::read_u32v(effect_handlers_ptr.p());
                v
            };
            if !tag_index.is_switch() {
                let handler_offset = LEBHelper::read_u32v(effect_handlers_ptr.p());
                let sig_index =
                    CanonicalTypeIndex { base: TypeIndex { index: LEBHelper::read_u32v(effect_handlers_ptr.p()) } };
                let tag = trusted_instance_data.tags_table().get(tag_index.index());
                if wasm_code.instruction_start().wrapping_add(call_offset as usize) == *target_pc
                    && tag.eq(wanted_tag.base.base)
                    && !is_switch
                {
                    to.jmpbuf().m().pc = wasm_code.instruction_start().wrapping_add(handler_offset as usize);
                    to.jmpbuf().m().sp = *target_sp;
                    to.jmpbuf().m().fp = *target_fp;
                    *sig.m() = sig_index;
                    return to;
                }
            } else if tag_index.is_switch() && is_switch {
                let tag = trusted_instance_data.tags_table().get(tag_index.index());
                if wasm_code.instruction_start().wrapping_add(call_offset as usize) == *target_pc
                    && tag.eq(wanted_tag.base.base)
                {
                    return to;
                }
            }
        }
        if to.jmpbuf().is_on_central_stack {
            // We are about to skip JS/C++ frames.
            break;
        }
        to = to.jmpbuf().parent;
    }
    Ptr::null()
}

pub unsafe fn suspend_wasmfx_stack(
    isolate: Ptr<Isolate>,
    sp: usize,
    fp: usize,
    pc: usize,
    wanted_tag_raw: usize,
    cont_raw: usize,
    arg_buffer: usize,
    tag_sig_index: u32,
) -> usize {
    let mut target_sp: usize = 0;
    let mut target_fp: usize = 0;
    let mut target_pc: usize = 0;
    let cont_obj = TaggedObject::with_usize(cont_raw);
    let cont = cast::<WasmContinuationObject, Object, _, Tagged<WasmContinuationObject>>(cont_obj);
    let from = isolate.isolate_data_mut().active_stack();
    cont.set_stack_obj(from.stack_obj(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    let mut cont_sig_index = rt::room!(CanonicalTypeIndex);
    let to = find_wasmfx_handler_stack(
        isolate,
        wanted_tag_raw,
        false,
        target_sp.p(),
        target_fp.p(),
        target_pc.p(),
        cont_sig_index.p(),
    );
    if to.is_null() {
        return NULL_ADDRESS;
    }
    rt::dcheck!(from.contains(arg_buffer));
    from.set_arg_buffer(arg_buffer);
    from.set_current_continuation(cont);
    let tag_sig = get_type_canonicalizer()
        .lookup_function_signature(CanonicalTypeIndex { base: TypeIndex { index: tag_sig_index } });
    from.set_param_types(tag_sig.returns());
    from.set_signature_id(cont_sig_index);
    to.set_wasm_code(Ptr::null());
    if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
        printf(c"Switch from stack %d to %d (suspend)\n".p(), rt::va!(from.id(), to.id()));
    }
    suspend_stack_stack_memory(isolate, from, to, sp, fp, pc);
    to.raw() as usize
}

pub unsafe fn switch_wasmfx_stack(
    isolate: Ptr<Isolate>,
    sp: usize,
    fp: usize,
    pc: usize,
    wanted_tag_raw: usize,
    cont_raw: usize,
    target_stack: Ptr<StackMemory>,
    arg_buffer: usize,
    sig_index: u32,
) -> usize {
    let mut target_sp: usize = 0;
    let mut target_fp: usize = 0;
    let mut target_pc: usize = 0;
    let cont_obj = TaggedObject::with_usize(cont_raw);
    let cont = cast::<WasmContinuationObject, Object, _, Tagged<WasmContinuationObject>>(cont_obj);
    let from = isolate.isolate_data_mut().active_stack();
    cont.set_stack_obj(from.stack_obj(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    let parent = find_wasmfx_handler_stack(
        isolate,
        wanted_tag_raw,
        true,
        target_sp.p(),
        target_fp.p(),
        target_pc.p(),
        Ptr::null(),
    );
    if parent.is_null() {
        return NULL_ADDRESS;
    }
    if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
        printf(c"Switch from stack %d to %d, parent %d\n".p(), rt::va!(from.id(), target_stack.id(), parent.id()));
    }
    let return_sig =
        get_type_canonicalizer().lookup_function_signature(CanonicalTypeIndex { base: TypeIndex { index: sig_index } });
    target_stack.set_current_continuation(Tagged::new());
    target_stack.clear_bound_args();
    from.set_arg_buffer(arg_buffer);
    from.set_current_continuation(cont);
    from.set_param_types(return_sig.parameters());
    from.set_signature_id(return_sig.index());
    suspend_stack_stack_memory(isolate, from, parent, sp, fp, pc);
    resume_stack(isolate, parent, target_stack, parent.jmpbuf().sp, parent.jmpbuf().fp, parent.jmpbuf().pc);
    target_stack.raw() as usize
}

pub unsafe fn return_stack(isolate: Ptr<Isolate>, to: Ptr<StackMemory>) {
    // The active stack was already updated by the builtin.
    let from = isolate.isolate_data_mut().active_stack();
    if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
        printf(c"Switch from stack %d to %d (return)\n".p(), rt::va!(from.id(), to.id()));
    }
    return_stack_with_to(isolate, from, to);
    isolate.retire_wasm_stack(from);
}

pub unsafe fn return_jspi_stack(isolate: Ptr<Isolate>, to: Ptr<StackMemory>) {
    let suspender = isolate.isolate_data_mut().active_suspender();
    // DCHECK_NULL(suspender->stack());
    suspender.parent().set_stack(Ptr::null());
    return_stack(isolate, to);
}

pub unsafe fn return_wasmfx_stack(isolate: Ptr<Isolate>, to: Ptr<StackMemory>) {
    to.set_wasm_code(Ptr::null());
    return_stack(isolate, to);
}

pub unsafe fn retire_stack(isolate: Ptr<Isolate>, stack: Ptr<StackMemory>) { isolate.retire_wasm_stack(stack); }

pub unsafe fn wasmfx_set_wasm_code(stack: Ptr<StackMemory>, code: Ptr<WasmCode>) { stack.set_wasm_code(code); }

pub unsafe fn cont_bind(cont_raw: usize, stack: Ptr<StackMemory>, num_args: i32, new_sig: u32) {
    let cont =
        cast::<WasmContinuationObject, Object, _, Tagged<WasmContinuationObject>>(TaggedObject::with_usize(cont_raw));
    stack.bind_arguments(num_args);
    stack.set_signature_id(CanonicalTypeIndex { base: TypeIndex { index: new_sig } });
    stack.set_current_continuation(cont);
    stack.set_contains_only_old_pointers(false);
}

pub unsafe fn switch_to_the_central_stack(isolate: Ptr<Isolate>, current_sp: usize) -> isize {
    let thread_local_top = isolate.thread_local_top_mut();
    let stack_guard = isolate.stack_guard();
    stack_guard.set_stack_limit_for_stack_switching(thread_local_top.central_stack_limit);
    thread_local_top.m().is_on_central_stack_flag = true as u8;
    let counter = isolate.wasm_switch_to_the_central_stack_counter();
    isolate.set_wasm_switch_to_the_central_stack_counter(counter.wrapping_add(1));
    rt::dcheck!(thread_local_top.central_stack_sp != NULL_ADDRESS);
    thread_local_top.central_stack_sp as isize
}

pub unsafe fn switch_from_the_central_stack(isolate: Ptr<Isolate>) {
    let thread_local_top = isolate.thread_local_top_mut();
    let active_stack = isolate.isolate_data_mut().active_stack();
    let _cmp = cmp_ne_impl_usize(thread_local_top.c_entry_fp, 0);
    rt::check!(_cmp, v8_fatal, c"thread_local_top->c_entry_fp_ != 0");
    let secondary_stack_limit = active_stack.jslimit().raw() as usize;
    thread_local_top.m().is_on_central_stack_flag = false as u8;
    let stack_guard = isolate.stack_guard();
    stack_guard.set_stack_limit_for_stack_switching(secondary_stack_limit);
}

pub unsafe fn switch_to_the_central_stack_for_js(isolate: Ptr<Isolate>, fp: usize) -> isize {
    let thread_local_top = isolate.thread_local_top_mut();
    let stack_guard = isolate.stack_guard();
    let stack = isolate.isolate_data_mut().active_stack();
    let central_stack_sp = thread_local_top.central_stack_sp;
    rt::dcheck!(central_stack_sp != NULL_ADDRESS);
    stack.set_stack_switch_info(fp, central_stack_sp);
    stack_guard.set_stack_limit_for_stack_switching(thread_local_top.central_stack_limit);
    thread_local_top.m().is_on_central_stack_flag = true as u8;
    central_stack_sp as isize
}

pub unsafe fn switch_from_the_central_stack_for_js(isolate: Ptr<Isolate>) {
    // The stack only contains wasm frames after this JS call.
    let stack = isolate.isolate_data_mut().active_stack();
    stack.clear_stack_switch_info();
    let thread_local_top = isolate.thread_local_top_mut();
    thread_local_top.m().is_on_central_stack_flag = false as u8;
    let stack_guard = isolate.stack_guard();
    stack_guard.set_stack_limit_for_stack_switching(stack.jslimit().raw() as usize);
}

/// frame_size includes param slots area, return values and frame size.
pub unsafe fn grow_stack(
    isolate: Ptr<Isolate>,
    current_sp: Ptr<rt::c_void>,
    frame_size: usize,
    gap: usize,
    current_fp: usize,
    parameter_slots_size: usize,
) -> usize {
    if isolate.is_on_central_stack() {
        // Should not grow the central stack.
        return 0;
    }
    // Check if this is a real stack overflow.
    let check = StackLimitCheck::new(isolate);
    if check.wasm_growable_stack_has_overflowed(gap) {
        let active_stack = isolate.isolate_data_mut().active_stack();
        rt::dcheck!(active_stack.is_active());
        // Grow by at least the new frame size plus the stack limit margin.
        let min = gap
            .wrapping_add(frame_size)
            .wrapping_add(StackMemory::js_growable_stack_limit_margin_kb().wrapping_mul(KB) as usize);
        let relocated_fp = current_fp.wrapping_add(parameter_slots_size);
        if !active_stack.grow(relocated_fp, min) {
            return 0;
        }
        let new_sp = active_stack.base().wrapping_sub(frame_size);
        let sp_to_fp = current_fp.wrapping_sub(current_sp.raw() as usize);
        let copy_size = sp_to_fp
            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
            .wrapping_add(parameter_slots_size);
        // Here we assume stack values don't refer other moved stack slots.
        // A stack grow event happens right in the beginning of the function
        // call so moved slots contain only incoming params and frame header.
        // So, it is reasonable to assume no self references.
        rt::memcpy(Ptr::new(new_sp as *mut rt::c_void), current_sp, copy_size);
        let new_fp = new_sp.wrapping_add(sp_to_fp);
        let new_pc_address = new_fp.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize);
        let trampoline_entry = Builtins::EntryOf(builtin::WasmReturnFromSegment, isolate);
        let signed_trampoline = PointerAuthentication::sign_and_check_pc(
            isolate,
            trampoline_entry,
            new_pc_address.wrapping_add(SYSTEM_POINTER_SIZE as usize),
        );
        write_unaligned_value(new_pc_address, signed_trampoline);
        // Relocate the partial frame linkage on the parent stack to just below the
        // return slots. This facilitates the return from the stack shrinking
        // trampoline: it can assume that the only thing it has to manage is the
        // region allocated for return slots. The original parameters were copied to
        // the new stack segment during this stack growth.
        if parameter_slots_size > 0 {
            let old_pc_address = current_fp.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize);
            let new_parent_pc_address = relocated_fp.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize);
            let caller_pc = *Ptr::new(old_pc_address as *mut usize);
            let caller_fp = *Ptr::new((current_fp + CommonFrameConstants::CALLER_FP_OFFSET as usize) as *mut usize);
            let signed_caller_pc = PointerAuthentication::move_signed_pc(
                isolate,
                caller_pc,
                new_parent_pc_address.wrapping_add(SYSTEM_POINTER_SIZE as usize),
                old_pc_address.wrapping_add(SYSTEM_POINTER_SIZE as usize),
            );
            write_unaligned_value(new_parent_pc_address, signed_caller_pc);
            write_unaligned_value(relocated_fp + CommonFrameConstants::CALLER_FP_OFFSET as usize, caller_fp);
        }
        isolate.stack_guard().set_stack_limit_for_stack_switching(active_stack.jslimit().raw() as usize);
        return new_sp;
    }
    0
}

/// Drop top-most segment in the stack.
pub unsafe fn shrink_stack(isolate: Ptr<Isolate>, current_sp: Ptr<rt::c_void>) -> usize {
    check!(!isolate.is_on_central_stack(), c"!isolate->IsOnCentralStack()");
    let active_stack = isolate.isolate_data_mut().active_stack();
    let _cmp = cmp_ne_impl_usize(active_stack.parent_frame_fp(), 0);
    rt::check!(_cmp, v8_fatal, c"active_stack->parent_frame_fp() != 0");
    rt::dcheck!(active_stack.is_active());
    let current_sp_addr = current_sp.raw() as usize;
    let active_segment_base = active_stack.base();
    rt::dcheck!(active_segment_base >= current_sp_addr);
    let slots_size = active_segment_base.wrapping_sub(current_sp_addr);
    // The parent_frame is the partially constructed frame in the parent segment
    // that originated the stack growth, relocated to just below the return slots.
    let parent_frame_fp = active_stack.shrink();
    // Return slots on the parent stack are at a fixed offset above
    // parent_frame_fp.
    let dest = parent_frame_fp.wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize);
    if slots_size > 0 {
        rt::memcpy(Ptr::new(dest as *mut rt::c_void), current_sp, slots_size);
    }
    isolate.stack_guard().set_stack_limit_for_stack_switching(active_stack.jslimit().raw() as usize);
    parent_frame_fp
}
