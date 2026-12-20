// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-external-refs.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{KB, kHeapObjectTag, kNullAddress};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::roots::sqrt;
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::src::base::bounds::{IsInBounds_u32, IsInBounds_usize};
use crate::src::base::float16::Float16;
use crate::src::base::logging::{CmpGEImpl_usize_usize, CmpNEImpl_usize_i32, V8_Fatal, base_CmpEQImpl_T_T_424_cba87};
use crate::src::base::memory::{
    Memory, ReadUnalignedValue_Float16, base_ReadUnalignedValue_usize_28_77a81,
    base_WriteUnalignedValue_usize_T_53_78337, base_WriteUnalignedValue_usize_T_53_e5471,
};
use crate::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType_isize_f32, IsValueInRangeForNumericType_isize_f64,
    IsValueInRangeForNumericType_usize_f32, IsValueInRangeForNumericType_usize_f64,
};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::{kMaxInt16, kMaxUInt16, kMinInt16, kSimd128Size, kSystemPointerSize};
use crate::src::copies::base::overflowing_math::Divide_f32;
use crate::src::execution::frame_constants::{CommonFrameConstants, WasmFrameConstants};
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::numbers::conversions::{ALLOW_TRAILING_JUNK, DoubleToFloat16, FlatStringToDouble};
use crate::src::numbers::ieee754::pow;
use crate::src::objects::casting::{
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::TaggedArrayBase_bb52;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::pod_array::PodArrayBase;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::utils::memcopy::{MemCopy, MemMove};
use crate::src::utils::utils::{JSMax_f32, JSMin_f32, PrintF};
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::effect_handler::EffectHandlerTagIndex;
use crate::src::wasm::leb_helper::LEBHelper;
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, TypeIndex, ValueType, kBottom, kF16, kF32, kF64, kI16, kI32,
    kI64, kI8, kRef, kRefNull, kS128, kTop, kVoid,
};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_module::WireBytesRef;
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmContinuationObject, WasmExceptionTag, WasmSuspenderObject, WasmTrustedInstanceData, WasmTypeInfo,
};

pub unsafe fn f32_trunc_wrapper(data: usize) {
    base_WriteUnalignedValue_usize_T_53_e5471::<f32>(
        data,
        rt::math::truncf(base_ReadUnalignedValue_usize_28_77a81::<f32>(data)),
    );
}

pub unsafe fn f32_floor_wrapper(data: usize) {
    base_WriteUnalignedValue_usize_T_53_e5471::<f32>(
        data,
        rt::math::floorf(base_ReadUnalignedValue_usize_28_77a81::<f32>(data)),
    );
}

pub unsafe fn f32_ceil_wrapper(data: usize) {
    base_WriteUnalignedValue_usize_T_53_e5471::<f32>(
        data,
        rt::math::ceilf(base_ReadUnalignedValue_usize_28_77a81::<f32>(data)),
    );
}

pub unsafe fn f32_nearest_int_wrapper(data: usize) {
    let input = base_ReadUnalignedValue_usize_28_77a81::<f32>(data);
    let value: f32 = rt::math::nearbyintf(input);
    base_WriteUnalignedValue_usize_T_53_e5471::<f32>(data, value);
}

pub unsafe fn f64_trunc_wrapper(data: usize) {
    base_WriteUnalignedValue_usize_T_53_e5471::<f64>(
        data,
        rt::math::trunc(base_ReadUnalignedValue_usize_28_77a81::<f64>(data)),
    );
}

pub unsafe fn f64_floor_wrapper(data: usize) {
    base_WriteUnalignedValue_usize_T_53_e5471::<f64>(
        data,
        rt::math::floor(base_ReadUnalignedValue_usize_28_77a81::<f64>(data)),
    );
}

pub unsafe fn f64_ceil_wrapper(data: usize) {
    base_WriteUnalignedValue_usize_T_53_e5471::<f64>(
        data,
        rt::math::ceil(base_ReadUnalignedValue_usize_28_77a81::<f64>(data)),
    );
}

pub unsafe fn f64_nearest_int_wrapper(data: usize) {
    let input = base_ReadUnalignedValue_usize_28_77a81::<f64>(data);
    let value: f64 = rt::math::nearbyint(input);
    base_WriteUnalignedValue_usize_T_53_e5471::<f64>(data, value);
}

pub unsafe fn int64_to_float32_wrapper(data: usize) {
    let input = base_ReadUnalignedValue_usize_28_77a81::<isize>(data);
    base_WriteUnalignedValue_usize_T_53_e5471::<f32>(data, input as f32);
}

pub unsafe fn uint64_to_float32_wrapper(data: usize) {
    let input = base_ReadUnalignedValue_usize_28_77a81::<usize>(data);
    base_WriteUnalignedValue_usize_T_53_e5471::<f32>(data, input as f32);
}

pub unsafe fn int64_to_float64_wrapper(data: usize) {
    let input = base_ReadUnalignedValue_usize_28_77a81::<isize>(data);
    base_WriteUnalignedValue_usize_T_53_e5471::<f64>(data, input as f64);
}

pub unsafe fn uint64_to_float64_wrapper(data: usize) {
    let input = base_ReadUnalignedValue_usize_28_77a81::<usize>(data);
    let result = input as f64;
    base_WriteUnalignedValue_usize_T_53_e5471::<f64>(data, result);
}

pub unsafe fn float32_to_int64_wrapper(data: usize) -> i32 {
    let input = base_ReadUnalignedValue_usize_28_77a81::<f32>(data);
    if IsValueInRangeForNumericType_isize_f32(input) {
        base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, rt::f32_to_isize(input));
        return 1;
    }
    0
}

pub unsafe fn float32_to_uint64_wrapper(data: usize) -> i32 {
    let input = base_ReadUnalignedValue_usize_28_77a81::<f32>(data);
    if IsValueInRangeForNumericType_usize_f32(input) {
        base_WriteUnalignedValue_usize_T_53_e5471::<usize>(data, rt::f32_to_usize(input));
        return 1;
    }
    0
}

pub unsafe fn float64_to_int64_wrapper(data: usize) -> i32 {
    let input = base_ReadUnalignedValue_usize_28_77a81::<f64>(data);
    if IsValueInRangeForNumericType_isize_f64(input) {
        base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, rt::f64_to_isize(input));
        return 1;
    }
    0
}

pub unsafe fn float64_to_uint64_wrapper(data: usize) -> i32 {
    let input = base_ReadUnalignedValue_usize_28_77a81::<f64>(data);
    if IsValueInRangeForNumericType_usize_f64(input) {
        base_WriteUnalignedValue_usize_T_53_e5471::<usize>(data, rt::f64_to_usize(input));
        return 1;
    }
    0
}

pub unsafe fn float32_to_int64_sat_wrapper(data: usize) {
    let input = base_ReadUnalignedValue_usize_28_77a81::<f32>(data);
    if IsValueInRangeForNumericType_isize_f32(input) {
        base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, rt::f32_to_isize(input));
        return;
    }
    if isnan(input) {
        base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, 0);
        return;
    }
    if (input as f64) < 0.0 {
        base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, isize::MIN);
        return;
    }
    base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, isize::MAX);
}

pub unsafe fn float32_to_uint64_sat_wrapper(data: usize) {
    let input = base_ReadUnalignedValue_usize_28_77a81::<f32>(data);
    if IsValueInRangeForNumericType_usize_f32(input) {
        base_WriteUnalignedValue_usize_T_53_e5471::<usize>(data, rt::f32_to_usize(input));
        return;
    }
    if input >= usize::MAX as f32 {
        base_WriteUnalignedValue_usize_T_53_e5471::<usize>(data, usize::MAX);
        return;
    }
    base_WriteUnalignedValue_usize_T_53_e5471::<usize>(data, 0);
}

pub unsafe fn float64_to_int64_sat_wrapper(data: usize) {
    let input = base_ReadUnalignedValue_usize_28_77a81::<f64>(data);
    if IsValueInRangeForNumericType_isize_f64(input) {
        base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, rt::f64_to_isize(input));
        return;
    }
    if isnan_f64(input) {
        base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, 0);
        return;
    }
    if input < 0.0 {
        base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, isize::MIN);
        return;
    }
    base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, isize::MAX);
}

pub unsafe fn float64_to_uint64_sat_wrapper(data: usize) {
    let input = base_ReadUnalignedValue_usize_28_77a81::<f64>(data);
    if IsValueInRangeForNumericType_usize_f64(input) {
        base_WriteUnalignedValue_usize_T_53_e5471::<usize>(data, rt::f64_to_usize(input));
        return;
    }
    if input >= usize::MAX as f64 {
        base_WriteUnalignedValue_usize_T_53_e5471::<usize>(data, usize::MAX);
        return;
    }
    base_WriteUnalignedValue_usize_T_53_e5471::<usize>(data, 0);
}

pub unsafe fn float16_to_float32_wrapper(data: usize) {
    base_WriteUnalignedValue_usize_T_53_e5471::<f32>(data, Float16::Read(data).ToFloat32());
}

pub unsafe fn float32_to_float16_wrapper(data: usize) {
    Float16::Write(&mut Float16::FromFloat32(base_ReadUnalignedValue_usize_28_77a81::<f32>(data)), data);
}

pub unsafe fn int64_div_wrapper(data: usize) -> i32 {
    let dividend = base_ReadUnalignedValue_usize_28_77a81::<isize>(data);
    let divisor = base_ReadUnalignedValue_usize_28_77a81::<isize>(data.wrapping_add(size_of::<isize>()));
    if divisor == 0 {
        return 0;
    }
    if divisor == -1 && dividend == isize::MIN {
        return -1;
    }
    base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, rt::div(dividend, divisor));
    1
}

pub unsafe fn int64_mod_wrapper(data: usize) -> i32 {
    let dividend = base_ReadUnalignedValue_usize_28_77a81::<isize>(data);
    let divisor = base_ReadUnalignedValue_usize_28_77a81::<isize>(data.wrapping_add(size_of::<isize>()));
    if divisor == 0 {
        return 0;
    }
    if divisor == -1 && dividend == isize::MIN {
        base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, 0);
        return 1;
    }
    base_WriteUnalignedValue_usize_T_53_e5471::<isize>(data, rt::rem(dividend, divisor));
    1
}

pub unsafe fn uint64_div_wrapper(data: usize) -> i32 {
    let dividend = base_ReadUnalignedValue_usize_28_77a81::<usize>(data);
    let divisor = base_ReadUnalignedValue_usize_28_77a81::<usize>(data.wrapping_add(size_of::<usize>()));
    if divisor == 0 {
        return 0;
    }
    base_WriteUnalignedValue_usize_T_53_e5471::<usize>(data, rt::div(dividend, divisor));
    1
}

pub unsafe fn uint64_mod_wrapper(data: usize) -> i32 {
    let dividend = base_ReadUnalignedValue_usize_28_77a81::<usize>(data);
    let divisor = base_ReadUnalignedValue_usize_28_77a81::<usize>(data.wrapping_add(size_of::<usize>()));
    if divisor == 0 {
        return 0;
    }
    base_WriteUnalignedValue_usize_T_53_e5471::<usize>(data, rt::rem(dividend, divisor));
    1
}

pub unsafe fn word32_rol_wrapper(input: u32, shift: u32) -> u32 {
    input.wrapping_shl(shift & 31) | input.wrapping_shr(32u32.wrapping_sub(shift) & 31)
}

pub unsafe fn word32_ror_wrapper(input: u32, shift: u32) -> u32 {
    input.wrapping_shr(shift & 31) | input.wrapping_shl(32u32.wrapping_sub(shift) & 31)
}

pub unsafe fn word64_rol_wrapper(input: usize, shift: u32) -> usize {
    input.wrapping_shl(shift & 63) | input.wrapping_shr(64u32.wrapping_sub(shift) & 63)
}

pub unsafe fn word64_ror_wrapper(input: usize, shift: u32) -> usize {
    input.wrapping_shr(shift & 63) | input.wrapping_shl(64u32.wrapping_sub(shift) & 63)
}

pub unsafe fn wasm_int128_add_wrapper(data: usize) {
    // Implemented for 32-bit platforms, where __uint128_t is not available.
    let ptr = data as *mut usize;
    let bh = *ptr.add(0);
    let bl = *ptr.add(1);
    let ah = *ptr.add(2);
    let al = *ptr.add(3);
    let rl = al.wrapping_add(bl);
    let carry = rl < al;
    let rh = ah.wrapping_add(bh).wrapping_add(if carry { 1i32 } else { 0i32 } as usize);
    // Overwrite slots for Operand A.
    *ptr.add(2) = rh;
    *ptr.add(3) = rl;
}

pub unsafe fn wasm_int128_sub_wrapper(data: usize) {
    // Implemented for 32-bit platforms, where __uint128_t is not available.
    let ptr = data as *mut usize;
    let bh = *ptr.add(0);
    let bl = *ptr.add(1);
    let ah = *ptr.add(2);
    let al = *ptr.add(3);
    let rl = al.wrapping_sub(bl);
    let borrow = al < bl;
    let rh = ah.wrapping_sub(bh).wrapping_sub(if borrow { 1i32 } else { 0i32 } as usize);
    // Overwrite slots for Operand A.
    *ptr.add(2) = rh;
    *ptr.add(3) = rl;
}

pub unsafe fn wasm_int64_mul_wide_s_wrapper(data: usize) { rt::fatal!(V8_Fatal, c"unreachable code") }

pub unsafe fn wasm_int64_mul_wide_u_wrapper(data: usize) { rt::fatal!(V8_Fatal, c"unreachable code") }

pub unsafe fn float64_pow_wrapper(data: usize) {
    let x = base_ReadUnalignedValue_usize_28_77a81::<f64>(data);
    let y = base_ReadUnalignedValue_usize_28_77a81::<f64>(data.wrapping_add(size_of::<f64>()));
    base_WriteUnalignedValue_usize_T_53_e5471::<f64>(data, pow(x, y));
}

pub unsafe fn simd_float_round_wrapper_f64_ceil(data: usize) {
    let n = (kSimd128Size as usize / size_of::<f64>()) as i32;
    for i in 0..n {
        let input = base_ReadUnalignedValue_usize_28_77a81::<f64>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())),
        );
        let value: f64 = rt::math::ceil(input);
        base_WriteUnalignedValue_usize_T_53_e5471::<f64>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_f64_floor(data: usize) {
    let n = (kSimd128Size as usize / size_of::<f64>()) as i32;
    for i in 0..n {
        let input = base_ReadUnalignedValue_usize_28_77a81::<f64>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())),
        );
        let value: f64 = rt::math::floor(input);
        base_WriteUnalignedValue_usize_T_53_e5471::<f64>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_f64_nearbyint(data: usize) {
    let n = (kSimd128Size as usize / size_of::<f64>()) as i32;
    for i in 0..n {
        let input = base_ReadUnalignedValue_usize_28_77a81::<f64>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())),
        );
        let value: f64 = rt::math::nearbyint(input);
        base_WriteUnalignedValue_usize_T_53_e5471::<f64>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_f64_trunc(data: usize) {
    let n = (kSimd128Size as usize / size_of::<f64>()) as i32;
    for i in 0..n {
        let input = base_ReadUnalignedValue_usize_28_77a81::<f64>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())),
        );
        let value: f64 = rt::math::trunc(input);
        base_WriteUnalignedValue_usize_T_53_e5471::<f64>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_f32_ceilf(data: usize) {
    let n = (kSimd128Size as usize / size_of::<f32>()) as i32;
    for i in 0..n {
        let input = base_ReadUnalignedValue_usize_28_77a81::<f32>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())),
        );
        let value: f32 = rt::math::ceilf(input);
        base_WriteUnalignedValue_usize_T_53_e5471::<f32>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_f32_floorf(data: usize) {
    let n = (kSimd128Size as usize / size_of::<f32>()) as i32;
    for i in 0..n {
        let input = base_ReadUnalignedValue_usize_28_77a81::<f32>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())),
        );
        let value: f32 = rt::math::floorf(input);
        base_WriteUnalignedValue_usize_T_53_e5471::<f32>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_f32_nearbyintf(data: usize) {
    let n = (kSimd128Size as usize / size_of::<f32>()) as i32;
    for i in 0..n {
        let input = base_ReadUnalignedValue_usize_28_77a81::<f32>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())),
        );
        let value: f32 = rt::math::nearbyintf(input);
        base_WriteUnalignedValue_usize_T_53_e5471::<f32>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_f32_truncf(data: usize) {
    let n = (kSimd128Size as usize / size_of::<f32>()) as i32;
    for i in 0..n {
        let input = base_ReadUnalignedValue_usize_28_77a81::<f32>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())),
        );
        let value: f32 = rt::math::truncf(input);
        base_WriteUnalignedValue_usize_T_53_e5471::<f32>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_Float16_f16_abs(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input = ReadUnalignedValue_Float16(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_abs(input);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_Float16_f16_ceil(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input = ReadUnalignedValue_Float16(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_ceil(input);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_Float16_f16_floor(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input = ReadUnalignedValue_Float16(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_floor(input);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_Float16_f16_nearest_int(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input = ReadUnalignedValue_Float16(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_nearest_int(input);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_Float16_f16_neg(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input = ReadUnalignedValue_Float16(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_neg(input);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_Float16_f16_sqrt(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input = ReadUnalignedValue_Float16(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_sqrt(input);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float_round_wrapper_Float16_f16_trunc(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input = ReadUnalignedValue_Float16(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = f16_trunc(input);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn f64x2_ceil_wrapper(data: usize) { simd_float_round_wrapper_f64_ceil(data); }

pub unsafe fn f64x2_floor_wrapper(data: usize) { simd_float_round_wrapper_f64_floor(data); }

pub unsafe fn f64x2_trunc_wrapper(data: usize) { simd_float_round_wrapper_f64_trunc(data); }

pub unsafe fn f64x2_nearest_int_wrapper(data: usize) { simd_float_round_wrapper_f64_nearbyint(data); }

pub unsafe fn f32x4_ceil_wrapper(data: usize) { simd_float_round_wrapper_f32_ceilf(data); }

pub unsafe fn f32x4_floor_wrapper(data: usize) { simd_float_round_wrapper_f32_floorf(data); }

pub unsafe fn f32x4_trunc_wrapper(data: usize) { simd_float_round_wrapper_f32_truncf(data); }

pub unsafe fn f32x4_nearest_int_wrapper(data: usize) { simd_float_round_wrapper_f32_nearbyintf(data); }

pub unsafe fn f16_abs(a: Float16) -> Float16 { Float16::FromBits(a.get_bits() & 0x7fff) }

pub unsafe fn f16x8_abs_wrapper(data: usize) { simd_float_round_wrapper_Float16_f16_abs(data); }

pub unsafe fn f16_neg(a: Float16) -> Float16 { Float16::FromBits(a.get_bits() ^ 0x8000) }

pub unsafe fn f16x8_neg_wrapper(data: usize) { simd_float_round_wrapper_Float16_f16_neg(data); }

pub unsafe fn f16_sqrt(a: Float16) -> Float16 { Float16::FromFloat32(sqrt(a.ToFloat32())) }

pub unsafe fn f16x8_sqrt_wrapper(data: usize) { simd_float_round_wrapper_Float16_f16_sqrt(data); }

pub unsafe fn f16_ceil(a: Float16) -> Float16 { Float16::FromFloat32(rt::math::ceilf(a.ToFloat32())) }

pub unsafe fn f16x8_ceil_wrapper(data: usize) { simd_float_round_wrapper_Float16_f16_ceil(data); }

pub unsafe fn f16_floor(a: Float16) -> Float16 { Float16::FromFloat32(rt::math::floorf(a.ToFloat32())) }

pub unsafe fn f16x8_floor_wrapper(data: usize) { simd_float_round_wrapper_Float16_f16_floor(data); }

pub unsafe fn f16_trunc(a: Float16) -> Float16 { Float16::FromFloat32(rt::math::truncf(a.ToFloat32())) }

pub unsafe fn f16x8_trunc_wrapper(data: usize) { simd_float_round_wrapper_Float16_f16_trunc(data); }

pub unsafe fn f16_nearest_int(a: Float16) -> Float16 { Float16::FromFloat32(rt::math::nearbyintf(a.ToFloat32())) }

pub unsafe fn f16x8_nearest_int_wrapper(data: usize) { simd_float_round_wrapper_Float16_f16_nearest_int(data); }

pub unsafe fn simd_float16_bin_wrapper_i16_f16_eq(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::Read(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let rhs = Float16::Read(
            data.wrapping_add(kSimd128Size as usize).wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
        let value = f16_eq(lhs, rhs);
        base_WriteUnalignedValue_usize_T_53_e5471::<i16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<i16>())),
            value,
        );
    }
}

pub unsafe fn simd_float16_bin_wrapper_i16_f16_le(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::Read(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let rhs = Float16::Read(
            data.wrapping_add(kSimd128Size as usize).wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
        let value = f16_le(lhs, rhs);
        base_WriteUnalignedValue_usize_T_53_e5471::<i16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<i16>())),
            value,
        );
    }
}

pub unsafe fn simd_float16_bin_wrapper_i16_f16_lt(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::Read(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let rhs = Float16::Read(
            data.wrapping_add(kSimd128Size as usize).wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
        let value = f16_lt(lhs, rhs);
        base_WriteUnalignedValue_usize_T_53_e5471::<i16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<i16>())),
            value,
        );
    }
}

pub unsafe fn simd_float16_bin_wrapper_i16_f16_ne(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::Read(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let rhs = Float16::Read(
            data.wrapping_add(kSimd128Size as usize).wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
        let value = f16_ne(lhs, rhs);
        base_WriteUnalignedValue_usize_T_53_e5471::<i16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<i16>())),
            value,
        );
    }
}

pub unsafe fn simd_float16_bin_wrapper_Float16_f16_add(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::Read(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let rhs = Float16::Read(
            data.wrapping_add(kSimd128Size as usize).wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
        let value = f16_add(lhs, rhs);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float16_bin_wrapper_Float16_f16_div(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::Read(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let rhs = Float16::Read(
            data.wrapping_add(kSimd128Size as usize).wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
        let value = f16_div(lhs, rhs);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float16_bin_wrapper_Float16_f16_max(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::Read(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let rhs = Float16::Read(
            data.wrapping_add(kSimd128Size as usize).wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
        let value = f16_max(lhs, rhs);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float16_bin_wrapper_Float16_f16_min(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::Read(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let rhs = Float16::Read(
            data.wrapping_add(kSimd128Size as usize).wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
        let value = f16_min(lhs, rhs);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float16_bin_wrapper_Float16_f16_mul(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::Read(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let rhs = Float16::Read(
            data.wrapping_add(kSimd128Size as usize).wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
        let value = f16_mul(lhs, rhs);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float16_bin_wrapper_Float16_f16_pmax(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::Read(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let rhs = Float16::Read(
            data.wrapping_add(kSimd128Size as usize).wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
        let value = f16_pmax(lhs, rhs);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float16_bin_wrapper_Float16_f16_pmin(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::Read(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let rhs = Float16::Read(
            data.wrapping_add(kSimd128Size as usize).wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
        let value = f16_pmin(lhs, rhs);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float16_bin_wrapper_Float16_f16_sub(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let lhs = Float16::Read(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let rhs = Float16::Read(
            data.wrapping_add(kSimd128Size as usize).wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
        let value = f16_sub(lhs, rhs);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn f16_eq(a: Float16, b: Float16) -> i16 {
    (if a.ToFloat32() == b.ToFloat32() { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn f16x8_eq_wrapper(data: usize) { simd_float16_bin_wrapper_i16_f16_eq(data); }

pub unsafe fn f16_ne(a: Float16, b: Float16) -> i16 {
    (if a.ToFloat32() != b.ToFloat32() { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn f16x8_ne_wrapper(data: usize) { simd_float16_bin_wrapper_i16_f16_ne(data); }

pub unsafe fn f16_lt(a: Float16, b: Float16) -> i16 {
    (if a.ToFloat32() < b.ToFloat32() { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn f16x8_lt_wrapper(data: usize) { simd_float16_bin_wrapper_i16_f16_lt(data); }

pub unsafe fn f16_le(a: Float16, b: Float16) -> i16 {
    (if a.ToFloat32() <= b.ToFloat32() { -1i32 } else { 0i32 }) as i16
}

pub unsafe fn f16x8_le_wrapper(data: usize) { simd_float16_bin_wrapper_i16_f16_le(data); }

pub unsafe fn f16_add(a: Float16, b: Float16) -> Float16 { Float16::FromFloat32(a.ToFloat32() + b.ToFloat32()) }

pub unsafe fn f16x8_add_wrapper(data: usize) { simd_float16_bin_wrapper_Float16_f16_add(data); }

pub unsafe fn f16_sub(a: Float16, b: Float16) -> Float16 { Float16::FromFloat32(a.ToFloat32() - b.ToFloat32()) }

pub unsafe fn f16x8_sub_wrapper(data: usize) { simd_float16_bin_wrapper_Float16_f16_sub(data); }

pub unsafe fn f16_mul(a: Float16, b: Float16) -> Float16 { Float16::FromFloat32(a.ToFloat32() * b.ToFloat32()) }

pub unsafe fn f16x8_mul_wrapper(data: usize) { simd_float16_bin_wrapper_Float16_f16_mul(data); }

pub unsafe fn f16_div(a: Float16, b: Float16) -> Float16 {
    Float16::FromFloat32(Divide_f32(a.ToFloat32(), b.ToFloat32()))
}

pub unsafe fn f16x8_div_wrapper(data: usize) { simd_float16_bin_wrapper_Float16_f16_div(data); }

pub unsafe fn f16_min(a: Float16, b: Float16) -> Float16 {
    Float16::FromFloat32(JSMin_f32(a.ToFloat32(), b.ToFloat32()))
}

pub unsafe fn f16x8_min_wrapper(data: usize) { simd_float16_bin_wrapper_Float16_f16_min(data); }

pub unsafe fn f16_max(a: Float16, b: Float16) -> Float16 {
    Float16::FromFloat32(JSMax_f32(a.ToFloat32(), b.ToFloat32()))
}

pub unsafe fn f16x8_max_wrapper(data: usize) { simd_float16_bin_wrapper_Float16_f16_max(data); }

pub unsafe fn f16_pmin(a: Float16, b: Float16) -> Float16 {
    Float16::FromFloat32(rt::min(a.ToFloat32(), b.ToFloat32()))
}

pub unsafe fn f16x8_pmin_wrapper(data: usize) { simd_float16_bin_wrapper_Float16_f16_pmin(data); }

pub unsafe fn f16_pmax(a: Float16, b: Float16) -> Float16 {
    Float16::FromFloat32(rt::max(a.ToFloat32(), b.ToFloat32()))
}

pub unsafe fn f16x8_pmax_wrapper(data: usize) { simd_float16_bin_wrapper_Float16_f16_pmax(data); }

pub unsafe fn simd_float_un_wrapper_i16_Float16_ConvertToF16S(data: usize) {
    let n = (kSimd128Size as usize / size_of::<i16>()) as i32;
    for i in 0..n {
        let input = base_ReadUnalignedValue_usize_28_77a81::<i16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<i16>())),
        );
        let value = ConvertToF16S(input);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<i16>())),
            value,
        );
    }
}

pub unsafe fn simd_float_un_wrapper_u16_Float16_ConvertToF16U(data: usize) {
    let n = (kSimd128Size as usize / size_of::<u16>()) as i32;
    for i in 0..n {
        let input = base_ReadUnalignedValue_usize_28_77a81::<u16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<u16>())),
        );
        let value = ConvertToF16U(input);
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<u16>())),
            value,
        );
    }
}

pub unsafe fn simd_float_un_wrapper_Float16_i16_ConvertToIntS(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input = ReadUnalignedValue_Float16(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = ConvertToIntS(input);
        base_WriteUnalignedValue_usize_T_53_e5471::<i16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn simd_float_un_wrapper_Float16_u16_ConvertToIntU(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let input = ReadUnalignedValue_Float16(data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())));
        let value = ConvertToIntU(input);
        base_WriteUnalignedValue_usize_T_53_e5471::<u16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            value,
        );
    }
}

pub unsafe fn ConvertToIntS(val: Float16) -> i16 {
    let f32_ = val.ToFloat32();
    if isnan(f32_) {
        return 0;
    }
    if f32_ > kMaxInt16 as f32 {
        return kMaxInt16 as i16;
    }
    if f32_ < kMinInt16 as f32 {
        return kMinInt16 as i16;
    }
    rt::f32_to_i16(f32_)
}

pub unsafe fn ConvertToIntU(val: Float16) -> u16 {
    let f32_ = val.ToFloat32();
    if isnan(f32_) {
        return 0;
    }
    if f32_ > kMaxUInt16 as f32 {
        return kMaxUInt16 as u16;
    }
    if f32_ < 0.0 {
        return 0;
    }
    rt::f32_to_u16(f32_)
}

pub unsafe fn i16x8_sconvert_f16x8_wrapper(data: usize) { simd_float_un_wrapper_Float16_i16_ConvertToIntS(data); }

pub unsafe fn i16x8_uconvert_f16x8_wrapper(data: usize) { simd_float_un_wrapper_Float16_u16_ConvertToIntU(data); }

pub unsafe fn ConvertToF16S(val: i16) -> Float16 { Float16::FromFloat32(val as f32) }

pub unsafe fn f16x8_sconvert_i16x8_wrapper(data: usize) { simd_float_un_wrapper_i16_Float16_ConvertToF16S(data); }

pub unsafe fn ConvertToF16U(val: u16) -> Float16 { Float16::FromFloat32(val as f32) }

pub unsafe fn f16x8_uconvert_i16x8_wrapper(data: usize) { simd_float_un_wrapper_u16_Float16_ConvertToF16U(data); }

pub unsafe fn f32x4_promote_low_f16x8_wrapper(data: usize) {
    // Result is stored in the same buffer, so read all values to local
    // stack variables first.
    let a = Float16::Read(data);
    let b = Float16::Read(data.wrapping_add(size_of::<Float16>()));
    let c = Float16::Read(data.wrapping_add(2 * size_of::<Float16>()));
    let d = Float16::Read(data.wrapping_add(3 * size_of::<Float16>()));
    base_WriteUnalignedValue_usize_T_53_e5471::<f32>(data, a.ToFloat32());
    base_WriteUnalignedValue_usize_T_53_e5471::<f32>(data.wrapping_add(size_of::<f32>()), b.ToFloat32());
    base_WriteUnalignedValue_usize_T_53_e5471::<f32>(data.wrapping_add(2 * size_of::<f32>()), c.ToFloat32());
    base_WriteUnalignedValue_usize_T_53_e5471::<f32>(data.wrapping_add(3 * size_of::<f32>()), d.ToFloat32());
}

pub unsafe fn f16x8_demote_f32x4_zero_wrapper(data: usize) {
    for i in 0..4i32 {
        let input = base_ReadUnalignedValue_usize_28_77a81::<f32>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f32>())),
        );
        Float16::Write(
            &mut Float16::FromFloat32(input),
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
        );
    }
    for i in 4..8i32 {
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            Float16::FromFloat32(0.0),
        );
    }
}

pub unsafe fn f16x8_demote_f64x2_zero_wrapper(data: usize) {
    for i in 0..2i32 {
        let input = base_ReadUnalignedValue_usize_28_77a81::<f64>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<f64>())),
        );
        base_WriteUnalignedValue_usize_T_53_e5471::<u16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<u16>())),
            DoubleToFloat16(input),
        );
    }
    for i in 2..8i32 {
        base_WriteUnalignedValue_usize_T_53_78337::<Float16>(
            data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>())),
            Float16::FromFloat32(0.0),
        );
    }
}

pub unsafe fn simd_float16_fma_wrapper_Qfma(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let offset = data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>()));
        let a = Float16::Read(offset);
        let b = Float16::Read(offset.wrapping_add(kSimd128Size as usize));
        let c = Float16::Read(offset.wrapping_add((2 * kSimd128Size) as usize));
        let value = Qfma(a.ToFloat32(), b.ToFloat32(), c.ToFloat32());
        Float16::Write(&mut Float16::FromFloat32(value), offset);
    }
}

pub unsafe fn simd_float16_fma_wrapper_Qfms(data: usize) {
    let n = (kSimd128Size as usize / size_of::<Float16>()) as i32;
    for i in 0..n {
        let offset = data.wrapping_add((i as usize).wrapping_mul(size_of::<Float16>()));
        let a = Float16::Read(offset);
        let b = Float16::Read(offset.wrapping_add(kSimd128Size as usize));
        let c = Float16::Read(offset.wrapping_add((2 * kSimd128Size) as usize));
        let value = Qfms(a.ToFloat32(), b.ToFloat32(), c.ToFloat32());
        Float16::Write(&mut Float16::FromFloat32(value), offset);
    }
}

pub unsafe fn Qfma(a: f32, b: f32, c: f32) -> f32 { a * b + c }

pub unsafe fn f16x8_qfma_wrapper(data: usize) { simd_float16_fma_wrapper_Qfma(data); }

pub unsafe fn Qfms(a: f32, b: f32, c: f32) -> f32 { -(a * b) + c }

pub unsafe fn f16x8_qfms_wrapper(data: usize) { simd_float16_fma_wrapper_Qfms(data); }

#[inline]
pub unsafe fn EffectiveAddress(
    trusted_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    mem_index: u32,
    index: usize,
) -> *mut u8 {
    // `index` was bounds-checked in the caller.
    WasmTrustedInstanceData::memory_base(trusted_data.op_arrow(), mem_index).add(index)
}

pub const kMemOpSuccess: i32 = 1;

pub const kOutOfBounds: i32 = 0;

pub unsafe fn data_drop_wrapper(trusted_data_addr: usize, segment_index: u32) {
    let trusted_data = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmTrustedInstanceData>(
        Tagged_Object::new_usize(trusted_data_addr),
        SourceLocation::CurrentIfDebug(),
    );
    // The segment index was statically validated so we do not need a bounds check
    // here.
    PodArrayBase::<WireBytesRef, TrustedByteArray>::internal_set_u32_T_4b9f5(
        WasmTrustedInstanceData::data_segments(trusted_data.op_arrow()).op_arrow()
            as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
        segment_index,
        &WireBytesRef::new(),
    );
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
    let trusted_data = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmTrustedInstanceData>(
        Tagged_Object::new_usize(trusted_data_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let mem_size = WasmTrustedInstanceData::memory_size(trusted_data.op_arrow(), mem_index);
    if !IsInBounds_usize(dst, size as usize, mem_size) {
        return kOutOfBounds;
    }
    let segment_source = PodArrayBase::<WireBytesRef, TrustedByteArray>::internal_get_u32_7cafc(
        WasmTrustedInstanceData::data_segments(trusted_data.op_arrow()).op_arrow()
            as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
        seg_index,
    );
    if !IsInBounds_u32(src, size, segment_source.length()) {
        return kOutOfBounds;
    }
    let wire_bytes = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(trusted_data.op_arrow()));
    let start = wire_bytes.data().offset(segment_source.offset() as isize).offset(src as isize);
    rt::memcpy(
        EffectiveAddress(trusted_data, mem_index, dst) as *mut rt::c_void,
        start as *const rt::c_void,
        size as usize,
    );
    kMemOpSuccess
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
    let trusted_data = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmTrustedInstanceData>(
        Tagged_Object::new_usize(trusted_data_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let dst_mem_size = WasmTrustedInstanceData::memory_size(trusted_data.op_arrow(), dst_mem_index);
    let src_mem_size = WasmTrustedInstanceData::memory_size(trusted_data.op_arrow(), src_mem_index);
    if !IsInBounds_usize(dst, size, dst_mem_size) {
        return kOutOfBounds;
    }
    if !IsInBounds_usize(src, size, src_mem_size) {
        return kOutOfBounds;
    }
    // Use std::memmove, because the ranges can overlap.
    rt::memmove(
        EffectiveAddress(trusted_data, dst_mem_index, dst) as *mut rt::c_void,
        EffectiveAddress(trusted_data, src_mem_index, src) as *const rt::c_void,
        size,
    );
    kMemOpSuccess
}

/// The return type is {int32_t} instead of {bool} to enforce the compiler to
/// zero-extend the result in the return register.
pub unsafe fn memory_fill_wrapper(trusted_data_addr: usize, mem_index: u32, dst: usize, value: u8, size: usize) -> i32 {
    let trusted_data = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmTrustedInstanceData>(
        Tagged_Object::new_usize(trusted_data_addr),
        SourceLocation::CurrentIfDebug(),
    );
    let mem_size = WasmTrustedInstanceData::memory_size(trusted_data.op_arrow(), mem_index);
    if !IsInBounds_usize(dst, size, mem_size) {
        return kOutOfBounds;
    }
    rt::memset(EffectiveAddress(trusted_data, mem_index, dst) as *mut rt::c_void, value as i32, size);
    kMemOpSuccess
}

#[inline]
pub unsafe fn ArrayElementAddress(
    array: internal_Tagged_c3d49<WasmArray, Tagged_HeapObject>,
    index: u32,
    element_size_bytes: i32,
) -> *mut rt::c_void {
    array
        .base
        .base
        .ptr()
        .wrapping_add(WasmArray::header_size(array.op_arrow()) as usize)
        .wrapping_sub(kHeapObjectTag as usize)
        .wrapping_add(index.wrapping_mul(element_size_bytes as u32) as usize) as *mut rt::c_void
}

/// Assumes copy ranges are in-bounds and length > 0.
pub unsafe fn array_copy_wrapper(
    raw_dst_array: usize,
    dst_index: u32,
    raw_src_array: usize,
    src_index: u32,
    length: u32,
) {
    let dst_array = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmArray>(
        Tagged_Object::new_usize(raw_dst_array),
        SourceLocation::CurrentIfDebug(),
    );
    let src_array = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmArray>(
        Tagged_Object::new_usize(raw_src_array),
        SourceLocation::CurrentIfDebug(),
    );
    let overlapping_ranges = dst_array.base.base.ptr() == src_array.base.base.ptr()
        && if dst_index < src_index {
            dst_index.wrapping_add(length) > src_index
        } else {
            src_index.wrapping_add(length) > dst_index
        };
    let element_type = WasmTypeInfo::element_type(
        Map::wasm_type_info(HeapObject::map(src_array.op_arrow() as *const HeapObject).op_arrow()).op_arrow(),
    );
    if element_type.base.is_ref() {
        let dst_slot = WasmArray::ElementSlot(dst_array.op_arrow(), dst_index);
        let src_slot = WasmArray::ElementSlot(src_array.op_arrow(), src_index);
        let heap = Isolate::heap(Isolate::Current());
        if overlapping_ranges {
            Heap::MoveRange_CompressedObjectSlot(
                heap,
                dst_array.base,
                dst_slot,
                src_slot,
                length,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Heap::CopyRange_CompressedObjectSlot(
                heap,
                dst_array.base,
                dst_slot,
                src_slot,
                length,
                UPDATE_WRITE_BARRIER,
            );
        }
    } else {
        let element_size_bytes = element_type.base.value_kind_size() as i32;
        let dst = ArrayElementAddress(dst_array, dst_index, element_size_bytes);
        let src = ArrayElementAddress(src_array, src_index, element_size_bytes);
        let copy_size = length.wrapping_mul(element_size_bytes as u32) as usize;
        if overlapping_ranges {
            MemMove(dst, src, copy_size);
        } else {
            MemCopy(dst, src, copy_size);
        }
    }
}

/// The initial value is passed as an int64_t on the stack. Cannot handle s128
/// other than 0.
pub unsafe fn array_fill_wrapper(
    raw_array: usize,
    index: u32,
    length: u32,
    emit_write_barrier: u32,
    raw_type: u32,
    initial_value_addr: usize,
) {
    let array = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmArray>(
        Tagged_Object::new_usize(raw_array),
        SourceLocation::CurrentIfDebug(),
    );
    let type_ = ValueType::FromRawBitField(raw_type);
    let initial_element_address = ArrayElementAddress(array, index, type_.base.value_kind_size() as i32) as *mut i8;
    let bytes_to_set = length.wrapping_mul(type_.base.value_kind_size() as u32) as i32;
    // We implement the general case by setting the first 8 bytes manually, then
    // filling the rest by exponentially growing {memcpy}s.

    let _cmp = CmpGEImpl_usize_usize(bytes_to_set as usize, size_of::<isize>());
    rt::check!(_cmp, V8_Fatal, c"static_cast<size_t>(bytes_to_set) >= sizeof(int64_t)");
    match type_.base.kind() {
        kI64 | kF64 => {
            // Stack pointers are only aligned to 4 bytes.
            let initial_value = base_ReadUnalignedValue_usize_28_77a81::<isize>(initial_value_addr);
            if initial_value == 0 {
                rt::memset(initial_element_address as *mut rt::c_void, 0i32, bytes_to_set as usize);
                return;
            }
            // Array elements are only aligned to 4 bytes, therefore
            // `initial_element_address` may be misaligned as a 64-bit pointer.
            base_WriteUnalignedValue_usize_T_53_e5471::<isize>(initial_element_address as usize, initial_value);
        }
        kI32 | kF32 => {
            let initial_value = *(initial_value_addr as *mut i32);
            if initial_value == 0 {
                rt::memset(initial_element_address as *mut rt::c_void, 0i32, bytes_to_set as usize);
                return;
            }
            let base = initial_element_address as *mut i32;
            let p_1 = base.add(1);
            *p_1 = initial_value;
            *base.add(0) = *p_1;
        }
        kF16 | kI16 => {
            // The array.fill input is an i32!
            let initial_value = *(initial_value_addr as *mut i32) as i16;
            if initial_value == 0 {
                rt::memset(initial_element_address as *mut rt::c_void, 0i32, bytes_to_set as usize);
                return;
            }
            let base = initial_element_address as *mut i16;
            let p_4 = base.add(1);
            let p_3 = base.add(2);
            let p_2 = base.add(3);
            *p_2 = initial_value;
            *p_3 = *p_2;
            *p_4 = *p_3;
            *base.add(0) = *p_4;
        }
        kI8 => {
            // The array.fill input is an i32!
            let initial_value = *(initial_value_addr as *mut i32) as i8;
            if initial_value == 0 {
                rt::memset(initial_element_address as *mut rt::c_void, 0i32, bytes_to_set as usize);
                return;
            }
            let base = initial_element_address;
            for i in 0..size_of::<isize>() {
                *base.add(i) = initial_value;
            }
        }
        kRefNull | kRef => {
            let uncompressed_pointer = base_ReadUnalignedValue_usize_28_77a81::<isize>(initial_value_addr);
            let base = initial_element_address as *mut i32;
            let p_5 = base.add(1);
            *p_5 = uncompressed_pointer as i32;
            *base.add(0) = *p_5;
        }
        kS128 => {
            // S128 can only be filled with zeros.
            rt::memset(initial_element_address as *mut rt::c_void, 0i32, bytes_to_set as usize);
            return;
        }
        kVoid | kTop | kBottom => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    let mut bytes_already_set = size_of::<isize>() as i32;
    while bytes_already_set.wrapping_mul(2) <= bytes_to_set {
        rt::memcpy(
            initial_element_address.offset(bytes_already_set as isize) as *mut rt::c_void,
            initial_element_address as *const rt::c_void,
            bytes_already_set as usize,
        );
        bytes_already_set = bytes_already_set.wrapping_mul(2);
    }
    if bytes_already_set < bytes_to_set {
        rt::memcpy(
            initial_element_address.offset(bytes_already_set as isize) as *mut rt::c_void,
            initial_element_address as *const rt::c_void,
            bytes_to_set.wrapping_sub(bytes_already_set) as usize,
        );
    }
    if emit_write_barrier != 0 {
        let isolate = Isolate::Current();
        let start = CompressedObjectSlot::new(initial_element_address as usize);
        let end = CompressedObjectSlot::new(initial_element_address.offset(bytes_to_set as isize) as usize);
        WriteBarrier::ForRange_CompressedObjectSlot(Isolate::heap(isolate), array.base, start, end);
    }
}

pub unsafe fn flat_string_to_f64(string_address: usize) -> f64 {
    let s = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
        Tagged_Object::new_usize(string_address),
        SourceLocation::CurrentIfDebug(),
    );
    FlatStringToDouble(s, ALLOW_TRAILING_JUNK, f64::NAN)
}

#[inline(always)]
pub unsafe fn ResumeStack(
    isolate: *mut Isolate,
    from: *mut StackMemory,
    to: *mut StackMemory,
    sp: usize,
    fp: usize,
    pc: usize,
) {
    Isolate::SwitchStacks_2_1(isolate, from, to, sp, fp, pc);
}

#[inline(always)]
pub unsafe fn SuspendStack(
    isolate: *mut Isolate,
    from: *mut StackMemory,
    to: *mut StackMemory,
    sp: usize,
    fp: usize,
    pc: usize,
) {
    Isolate::SwitchStacks_1_2(isolate, from, to, sp, fp, pc);
}

#[inline(always)]
pub unsafe fn ReturnStack(isolate: *mut Isolate, from: *mut StackMemory, to: *mut StackMemory) {
    Isolate::SwitchStacks_3_2(isolate, from, to, kNullAddress, kNullAddress, kNullAddress);
}

/// Called from the stack switching builtins to handle some of the
/// platform-independent stack switching logic: updating the stack limit,
/// validating the switch, debug traces, managing the stack memory, etc.
pub unsafe fn start_stack(isolate: *mut Isolate, to: *mut StackMemory, sp: usize, fp: usize, pc: usize) {
    let from = IsolateData::active_stack(Isolate::isolate_data(isolate));
    if FlagValues::trace_wasm_stack_switching.to_bool() {
        PrintF(c"Switch from stack %d to %d (start)\n".as_ptr(), rt::va!(StackMemory::id(from), StackMemory::id(to)));
    }
    WasmSuspenderObject::set_stack(
        IsolateData::active_suspender(Isolate::isolate_data(isolate)).op_arrow(),
        std::ptr::null_mut::<StackMemory>(),
    );
    ResumeStack(isolate, from, to, sp, fp, pc);
}

/// The active stack is checked inline in the wasm-to-js wrapper. This only
/// checks the inactive stacks.
pub unsafe fn suspender_has_js_frames(isolate: *mut Isolate) -> i32 {
    let from_stack = IsolateData::active_stack(Isolate::isolate_data(isolate));
    let suspender = IsolateData::active_suspender(Isolate::isolate_data(isolate));
    if !WasmSuspenderObject::has_parent(suspender.op_arrow()) {
        // This is the sentinel suspender. It only exists to represent the parent of
        // the first actual suspender, but it is not suspendable.
        return true as i32;
    }
    let parent = WasmSuspenderObject::parent(suspender.op_arrow());
    let to_stack = WasmSuspenderObject::stack(parent.op_arrow());
    let mut stack = from_stack;
    while stack != to_stack {
        if (*StackMemory::jmpbuf(stack)).is_on_central_stack {
            return true as i32;
        }
        stack = (*StackMemory::jmpbuf(stack)).parent;
    }
    false as i32
}

pub unsafe fn suspend_stack(isolate: *mut Isolate, to: *mut StackMemory, sp: usize, fp: usize, pc: usize) {
    let from = IsolateData::active_stack(Isolate::isolate_data(isolate));
    let suspender = IsolateData::active_suspender(Isolate::isolate_data(isolate));
    WasmSuspenderObject::set_stack(suspender.op_arrow(), from);
    WasmSuspenderObject::set_stack(
        WasmSuspenderObject::parent(suspender.op_arrow()).op_arrow(),
        std::ptr::null_mut::<StackMemory>(),
    );
    WasmSuspenderObject::clear_parent(suspender.op_arrow());
    if FlagValues::trace_wasm_stack_switching.to_bool() {
        PrintF(c"Switch from stack %d to %d (suspend)\n".as_ptr(), rt::va!(StackMemory::id(from), StackMemory::id(to)));
    }
    SuspendStack(isolate, from, to, sp, fp, pc);
}

pub unsafe fn resume_jspi_stack(
    isolate: *mut Isolate,
    to: *mut StackMemory,
    sp: usize,
    fp: usize,
    pc: usize,
    suspender_raw: usize,
) {
    let suspender_obj = Tagged_Object::new_usize(suspender_raw);
    let suspender = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmSuspenderObject>(
        suspender_obj,
        SourceLocation::CurrentIfDebug(),
    );
    let active_suspender = IsolateData::active_suspender(Isolate::isolate_data(isolate));
    let from = IsolateData::active_stack(Isolate::isolate_data(isolate));
    WasmSuspenderObject::set_stack(active_suspender.op_arrow(), from);
    WasmSuspenderObject::set_parent(suspender.op_arrow(), active_suspender, UPDATE_WRITE_BARRIER);
    WasmSuspenderObject::set_stack(suspender.op_arrow(), std::ptr::null_mut::<StackMemory>());
    if FlagValues::trace_wasm_stack_switching.to_bool() {
        PrintF(c"Switch from stack %d to %d (resume)\n".as_ptr(), rt::va!(StackMemory::id(from), StackMemory::id(to)));
    }
    IsolateData::set_active_suspender(Isolate::isolate_data(isolate), suspender);
    ResumeStack(isolate, from, to, sp, fp, pc);
}

pub unsafe fn resume_wasmfx_stack(isolate: *mut Isolate, to: *mut StackMemory, sp: usize, fp: usize, pc: usize) {
    let from = IsolateData::active_stack(Isolate::isolate_data(isolate));
    StackMemory::set_current_continuation(
        to,
        internal_Tagged_c3d49::<WasmContinuationObject, Tagged_HeapObject>::new(),
    );
    // We must not visit bound arguments after the stack has been resumed.
    StackMemory::clear_bound_args(to);
    if FlagValues::trace_wasm_stack_switching.to_bool() {
        PrintF(c"Switch from stack %d to %d (resume)\n".as_ptr(), rt::va!(StackMemory::id(from), StackMemory::id(to)));
    }
    ResumeStack(isolate, from, to, sp, fp, pc);
}

pub unsafe fn find_wasmfx_handler_stack(
    isolate: *mut Isolate,
    wanted_tag_raw: usize,
    is_switch: bool,
    target_sp: *mut usize,
    target_fp: *mut usize,
    target_pc: *mut usize,
    sig: *mut CanonicalTypeIndex,
) -> *mut StackMemory {
    let tag_obj = Tagged_Object::new_usize(wanted_tag_raw);
    let wanted_tag = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmExceptionTag>(
        tag_obj,
        SourceLocation::CurrentIfDebug(),
    );
    let from = IsolateData::active_stack(Isolate::isolate_data(isolate));
    let mut to = (*StackMemory::jmpbuf(from)).parent;
    // Search the innermost effect handler with a matching tag.
    // Unlike exception handling, we don't need to look at each frame. Only the
    // top frame of each stack can have an effect handler.
    loop {
        // The first frame must be the WasmFXResume, WasmFXResumeThrow or
        // WasmFXResumeThrowRef builtin with type WASM_STACK_EXIT.
        *target_fp = (*StackMemory::jmpbuf(to)).fp;
        let mut type_ = StackFrame::MarkerToType(*Memory::<isize>(
            (*target_fp).wrapping_add(CommonFrameConstants::kContextOrFrameTypeOffset as usize),
        ));
        if type_ != StackFrame::WASM_STACK_EXIT {
            // Only a WasmFX or JSPI builtin frame can appear at the top of a stack.
            // If this is a JSPI frame, we are about to suspend past JS frames which
            // is not allowed, stop the search.
            let _cmp = base_CmpEQImpl_T_T_424_cba87(type_, StackFrame::WASM_JSPI);
            rt::check!(_cmp, V8_Fatal, c"type == StackFrame::WASM_JSPI");
            break;
        }
        // The caller frame is the WASM frame that contains the handler table.
        *target_pc =
            StackFrame::ReadPC((*target_fp).wrapping_add(CommonFrameConstants::kCallerPCOffset as usize) as *mut usize);
        *target_sp = (*target_fp).wrapping_add(CommonFrameConstants::kCallerSPOffset as usize);
        *target_fp = *Memory::<usize>((*target_fp).wrapping_add(CommonFrameConstants::kCallerFPOffset as usize));
        type_ = StackFrame::MarkerToType(*Memory::<isize>(
            (*target_fp).wrapping_add(CommonFrameConstants::kContextOrFrameTypeOffset as usize),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_cba87(type_, StackFrame::WASM);
        rt::check!(_cmp, V8_Fatal, c"type == StackFrame::WASM");
        // Get the handler table and search for a matching tag.
        let wasm_code = StackMemory::wasm_code(to);
        // Establish a release-acquire relationship with
        // NativeModule::PublishCodeLocked. Although hardware synchronization is
        // guaranteed transitively via the instruction cache flushing barriers (or
        // x64 TSO) when publishing JIT code, C++ compilers and TSan do not
        // understand this JIT-to-C++ data flow and report a false positive data
        // race.
        let effect_handlers = WasmCode::effect_handlers(wasm_code);
        let trusted_instance_data_obj = Tagged_Object::new_usize(*Memory::<usize>(
            (*target_fp).wrapping_add(WasmFrameConstants::kWasmInstanceDataOffset as usize),
        ));
        let trusted_instance_data = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<
            WasmTrustedInstanceData,
        >(trusted_instance_data_obj, SourceLocation::CurrentIfDebug());
        let mut effect_handlers_ptr = effect_handlers.data();
        while effect_handlers_ptr != effect_handlers.end() {
            let call_offset = LEBHelper::read_u32v(&raw mut effect_handlers_ptr);
            let tag_index: EffectHandlerTagIndex = {
                let mut v_1 = rt::room!(EffectHandlerTagIndex);
                *v_1.tag_and_kind() = LEBHelper::read_u32v(&raw mut effect_handlers_ptr);
                v_1
            };
            if !tag_index.is_switch() {
                let handler_offset = LEBHelper::read_u32v(&raw mut effect_handlers_ptr);
                let sig_index = CanonicalTypeIndex {
                    base: TypeIndex { index: LEBHelper::read_u32v(&raw mut effect_handlers_ptr) },
                };
                let tag = TaggedArrayBase_bb52::internal_get_u32_const_83419(
                    WasmTrustedInstanceData::tags_table(trusted_instance_data.op_arrow()).op_arrow()
                        as *const TaggedArrayBase_bb52,
                    tag_index.index(),
                );
                if WasmCode::instruction_start(wasm_code).wrapping_add(call_offset as usize) == *target_pc
                    && tag.base.op_eq::<1>(wanted_tag.base.base)
                    && !is_switch
                {
                    (*StackMemory::jmpbuf(to)).pc =
                        WasmCode::instruction_start(wasm_code).wrapping_add(handler_offset as usize);
                    (*StackMemory::jmpbuf(to)).sp = *target_sp;
                    (*StackMemory::jmpbuf(to)).fp = *target_fp;
                    *sig = sig_index;
                    return to;
                }
            } else if tag_index.is_switch() && is_switch {
                let tag = TaggedArrayBase_bb52::internal_get_u32_const_83419(
                    WasmTrustedInstanceData::tags_table(trusted_instance_data.op_arrow()).op_arrow()
                        as *const TaggedArrayBase_bb52,
                    tag_index.index(),
                );
                if WasmCode::instruction_start(wasm_code).wrapping_add(call_offset as usize) == *target_pc
                    && tag.base.op_eq::<1>(wanted_tag.base.base)
                {
                    return to;
                }
            }
        }
        if (*StackMemory::jmpbuf(to)).is_on_central_stack {
            // We are about to skip JS/C++ frames.
            break;
        }
        to = (*StackMemory::jmpbuf(to)).parent;
    }
    std::ptr::null_mut::<StackMemory>()
}

pub unsafe fn suspend_wasmfx_stack(
    isolate: *mut Isolate,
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
    let cont_obj = Tagged_Object::new_usize(cont_raw);
    let cont = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmContinuationObject>(
        cont_obj,
        SourceLocation::CurrentIfDebug(),
    );
    let from = IsolateData::active_stack(Isolate::isolate_data(isolate));
    WasmContinuationObject::set_stack_obj(cont.op_arrow(), StackMemory::stack_obj(from), UPDATE_WRITE_BARRIER);
    let mut cont_sig_index = rt::room!(CanonicalTypeIndex);
    let to = find_wasmfx_handler_stack(
        isolate,
        wanted_tag_raw,
        false,
        &raw mut target_sp,
        &raw mut target_fp,
        &raw mut target_pc,
        &raw mut cont_sig_index,
    );
    if to.is_null() {
        return kNullAddress;
    }
    StackMemory::set_arg_buffer(from, arg_buffer);
    StackMemory::set_current_continuation(from, cont);
    let tag_sig = TypeCanonicalizer::LookupFunctionSignature(
        GetTypeCanonicalizer(),
        CanonicalTypeIndex { base: TypeIndex { index: tag_sig_index } },
    );
    StackMemory::set_param_types(
        from,
        Signature::<CanonicalValueType>::returns(tag_sig as *const Signature<CanonicalValueType>),
    );
    StackMemory::set_signature_id(from, cont_sig_index);
    StackMemory::set_wasm_code(to, std::ptr::null_mut::<WasmCode>());
    if FlagValues::trace_wasm_stack_switching.to_bool() {
        PrintF(c"Switch from stack %d to %d (suspend)\n".as_ptr(), rt::va!(StackMemory::id(from), StackMemory::id(to)));
    }
    SuspendStack(isolate, from, to, sp, fp, pc);
    to as usize
}

pub unsafe fn switch_wasmfx_stack(
    isolate: *mut Isolate,
    sp: usize,
    fp: usize,
    pc: usize,
    wanted_tag_raw: usize,
    cont_raw: usize,
    target_stack: *mut StackMemory,
    arg_buffer: usize,
    sig_index: u32,
) -> usize {
    let mut target_sp: usize = 0;
    let mut target_fp: usize = 0;
    let mut target_pc: usize = 0;
    let cont_obj = Tagged_Object::new_usize(cont_raw);
    let cont = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmContinuationObject>(
        cont_obj,
        SourceLocation::CurrentIfDebug(),
    );
    let from = IsolateData::active_stack(Isolate::isolate_data(isolate));
    WasmContinuationObject::set_stack_obj(cont.op_arrow(), StackMemory::stack_obj(from), UPDATE_WRITE_BARRIER);
    let parent = find_wasmfx_handler_stack(
        isolate,
        wanted_tag_raw,
        true,
        &raw mut target_sp,
        &raw mut target_fp,
        &raw mut target_pc,
        std::ptr::null_mut::<CanonicalTypeIndex>(),
    );
    if parent.is_null() {
        return kNullAddress;
    }
    if FlagValues::trace_wasm_stack_switching.to_bool() {
        PrintF(
            c"Switch from stack %d to %d, parent %d\n".as_ptr(),
            rt::va!(StackMemory::id(from), StackMemory::id(target_stack), StackMemory::id(parent)),
        );
    }
    let return_sig = TypeCanonicalizer::LookupFunctionSignature(
        GetTypeCanonicalizer(),
        CanonicalTypeIndex { base: TypeIndex { index: sig_index } },
    );
    StackMemory::set_current_continuation(
        target_stack,
        internal_Tagged_c3d49::<WasmContinuationObject, Tagged_HeapObject>::new(),
    );
    StackMemory::clear_bound_args(target_stack);
    StackMemory::set_arg_buffer(from, arg_buffer);
    StackMemory::set_current_continuation(from, cont);
    StackMemory::set_param_types(
        from,
        Signature::<CanonicalValueType>::parameters(return_sig as *const Signature<CanonicalValueType>),
    );
    StackMemory::set_signature_id(from, CanonicalSig::index(return_sig));
    SuspendStack(isolate, from, parent, sp, fp, pc);
    ResumeStack(
        isolate,
        parent,
        target_stack,
        (*StackMemory::jmpbuf(parent)).sp,
        (*StackMemory::jmpbuf(parent)).fp,
        (*StackMemory::jmpbuf(parent)).pc,
    );
    target_stack as usize
}

pub unsafe fn return_stack(isolate: *mut Isolate, to: *mut StackMemory) {
    // The active stack was already updated by the builtin.
    let from = IsolateData::active_stack(Isolate::isolate_data(isolate));
    if FlagValues::trace_wasm_stack_switching.to_bool() {
        PrintF(c"Switch from stack %d to %d (return)\n".as_ptr(), rt::va!(StackMemory::id(from), StackMemory::id(to)));
    }
    ReturnStack(isolate, from, to);
    Isolate::RetireWasmStack(isolate, from);
}

pub unsafe fn return_jspi_stack(isolate: *mut Isolate, to: *mut StackMemory) {
    let suspender = IsolateData::active_suspender(Isolate::isolate_data(isolate));
    WasmSuspenderObject::set_stack(
        WasmSuspenderObject::parent(suspender.op_arrow()).op_arrow(),
        std::ptr::null_mut::<StackMemory>(),
    );
    return_stack(isolate, to);
}

pub unsafe fn return_wasmfx_stack(isolate: *mut Isolate, to: *mut StackMemory) {
    StackMemory::set_wasm_code(to, std::ptr::null_mut::<WasmCode>());
    return_stack(isolate, to);
}

pub unsafe fn retire_stack(isolate: *mut Isolate, stack: *mut StackMemory) { Isolate::RetireWasmStack(isolate, stack); }

pub unsafe fn wasmfx_set_wasm_code(stack: *mut StackMemory, code: *mut WasmCode) {
    StackMemory::set_wasm_code(stack, code);
}

pub unsafe fn cont_bind(cont_raw: usize, stack: *mut StackMemory, num_args: i32, new_sig: u32) {
    let cont = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmContinuationObject>(
        Tagged_Object::new_usize(cont_raw),
        SourceLocation::CurrentIfDebug(),
    );
    StackMemory::bind_arguments(stack, num_args);
    StackMemory::set_signature_id(stack, CanonicalTypeIndex { base: TypeIndex { index: new_sig } });
    StackMemory::set_current_continuation(stack, cont);
    StackMemory::set_contains_only_old_pointers(stack, false);
}

pub unsafe fn switch_to_the_central_stack(isolate: *mut Isolate, current_sp: usize) -> isize {
    let thread_local_top = Isolate::thread_local_top(isolate);
    let stack_guard = Isolate::stack_guard(isolate);
    StackGuard::SetStackLimitForStackSwitching(stack_guard, (*thread_local_top).central_stack_limit_);
    (*thread_local_top).is_on_central_stack_flag_ = true as u8;
    let counter = Isolate::wasm_switch_to_the_central_stack_counter(isolate);
    Isolate::set_wasm_switch_to_the_central_stack_counter(isolate, counter.wrapping_add(1));
    (*thread_local_top).central_stack_sp_ as isize
}

pub unsafe fn switch_from_the_central_stack(isolate: *mut Isolate) {
    let thread_local_top = Isolate::thread_local_top(isolate);
    let active_stack = IsolateData::active_stack(Isolate::isolate_data(isolate));
    let _cmp = CmpNEImpl_usize_i32((*thread_local_top).c_entry_fp_, 0);
    rt::check!(_cmp, V8_Fatal, c"thread_local_top->c_entry_fp_ != 0");
    let secondary_stack_limit = StackMemory::jslimit(active_stack) as usize;
    (*thread_local_top).is_on_central_stack_flag_ = false as u8;
    let stack_guard = Isolate::stack_guard(isolate);
    StackGuard::SetStackLimitForStackSwitching(stack_guard, secondary_stack_limit);
}

pub unsafe fn switch_to_the_central_stack_for_js(isolate: *mut Isolate, fp: usize) -> isize {
    let thread_local_top = Isolate::thread_local_top(isolate);
    let stack_guard = Isolate::stack_guard(isolate);
    let stack = IsolateData::active_stack(Isolate::isolate_data(isolate));
    let central_stack_sp = (*thread_local_top).central_stack_sp_;
    StackMemory::set_stack_switch_info(stack, fp, central_stack_sp);
    StackGuard::SetStackLimitForStackSwitching(stack_guard, (*thread_local_top).central_stack_limit_);
    (*thread_local_top).is_on_central_stack_flag_ = true as u8;
    central_stack_sp as isize
}

pub unsafe fn switch_from_the_central_stack_for_js(isolate: *mut Isolate) {
    // The stack only contains wasm frames after this JS call.
    let stack = IsolateData::active_stack(Isolate::isolate_data(isolate));
    StackMemory::clear_stack_switch_info(stack);
    let thread_local_top = Isolate::thread_local_top(isolate);
    (*thread_local_top).is_on_central_stack_flag_ = false as u8;
    let stack_guard = Isolate::stack_guard(isolate);
    StackGuard::SetStackLimitForStackSwitching(stack_guard, StackMemory::jslimit(stack) as usize);
}

/// frame_size includes param slots area, return values and frame size.
pub unsafe fn grow_stack(
    isolate: *mut Isolate,
    current_sp: *mut rt::c_void,
    frame_size: usize,
    gap: usize,
    current_fp: usize,
    parameter_slots_size: usize,
) -> usize {
    if Isolate::IsOnCentralStack(isolate) {
        // Should not grow the central stack.
        return 0;
    }
    // Check if this is a real stack overflow.
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::WasmGrowableStackHasOverflowed(&raw const check, gap) {
        let active_stack = IsolateData::active_stack(Isolate::isolate_data(isolate));
        // Grow by at least the new frame size plus the stack limit margin.
        let min = gap
            .wrapping_add(frame_size)
            .wrapping_add(StackMemory::JSGrowableStackLimitMarginKB().wrapping_mul(KB) as usize);
        let relocated_fp = current_fp.wrapping_add(parameter_slots_size);
        if !StackMemory::Grow(active_stack, relocated_fp, min) {
            return 0;
        }
        let new_sp = StackMemory::base(active_stack).wrapping_sub(frame_size);
        let sp_to_fp = current_fp.wrapping_sub(current_sp as usize);
        let copy_size = sp_to_fp
            .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp as usize)
            .wrapping_add(parameter_slots_size);
        // Here we assume stack values don't refer other moved stack slots.
        // A stack grow event happens right in the beginning of the function
        // call so moved slots contain only incoming params and frame header.
        // So, it is reasonable to assume no self references.
        rt::memcpy(new_sp as *mut rt::c_void, current_sp, copy_size);
        let new_fp = new_sp.wrapping_add(sp_to_fp);
        let new_pc_address = new_fp.wrapping_add(CommonFrameConstants::kCallerPCOffset as usize);
        let trampoline_entry = Builtins::EntryOf(builtin::WasmReturnFromSegment, isolate);
        let signed_trampoline = PointerAuthentication::SignAndCheckPC(
            isolate,
            trampoline_entry,
            new_pc_address.wrapping_add(kSystemPointerSize as usize),
        );
        base_WriteUnalignedValue_usize_T_53_e5471::<usize>(new_pc_address, signed_trampoline);
        // Relocate the partial frame linkage on the parent stack to just below the
        // return slots. This facilitates the return from the stack shrinking
        // trampoline: it can assume that the only thing it has to manage is the
        // region allocated for return slots. The original parameters were copied to
        // the new stack segment during this stack growth.
        if parameter_slots_size > 0 {
            let old_pc_address = current_fp.wrapping_add(CommonFrameConstants::kCallerPCOffset as usize);
            let new_parent_pc_address = relocated_fp.wrapping_add(CommonFrameConstants::kCallerPCOffset as usize);
            let caller_pc = *(old_pc_address as *mut usize);
            let caller_fp = *(current_fp.wrapping_add(CommonFrameConstants::kCallerFPOffset as usize) as *mut usize);
            let signed_caller_pc = PointerAuthentication::MoveSignedPC(
                isolate,
                caller_pc,
                new_parent_pc_address.wrapping_add(kSystemPointerSize as usize),
                old_pc_address.wrapping_add(kSystemPointerSize as usize),
            );
            base_WriteUnalignedValue_usize_T_53_e5471::<usize>(new_parent_pc_address, signed_caller_pc);
            base_WriteUnalignedValue_usize_T_53_e5471::<usize>(
                relocated_fp.wrapping_add(CommonFrameConstants::kCallerFPOffset as usize),
                caller_fp,
            );
        }
        StackGuard::SetStackLimitForStackSwitching(
            Isolate::stack_guard(isolate),
            StackMemory::jslimit(active_stack) as usize,
        );
        return new_sp;
    }
    0
}

/// Drop top-most segment in the stack.
pub unsafe fn shrink_stack(isolate: *mut Isolate, current_sp: *mut rt::c_void) -> usize {
    rt::check!(!Isolate::IsOnCentralStack(isolate), V8_Fatal, c"!isolate->IsOnCentralStack()");
    let active_stack = IsolateData::active_stack(Isolate::isolate_data(isolate));
    let _cmp = CmpNEImpl_usize_i32(StackMemory::parent_frame_fp(active_stack), 0);
    rt::check!(_cmp, V8_Fatal, c"active_stack->parent_frame_fp() != 0");
    let current_sp_addr = current_sp as usize;
    let active_segment_base = StackMemory::base(active_stack);
    let slots_size = active_segment_base.wrapping_sub(current_sp_addr);
    // The parent_frame is the partially constructed frame in the parent segment
    // that originated the stack growth, relocated to just below the return slots.
    let parent_frame_fp = StackMemory::Shrink(active_stack);
    // Return slots on the parent stack are at a fixed offset above
    // parent_frame_fp.
    let dest = parent_frame_fp.wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp as usize);
    if slots_size > 0 {
        rt::memcpy(dest as *mut rt::c_void, current_sp, slots_size);
    }
    StackGuard::SetStackLimitForStackSwitching(
        Isolate::stack_guard(isolate),
        StackMemory::jslimit(active_stack) as usize,
    );
    parent_frame_fp
}
