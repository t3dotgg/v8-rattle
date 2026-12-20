// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/algorithm.h

use crate::lib::__iterator::distance::{
    __Cr_distance_const_u16_ptr_u16_ptr_u16_ptr_73_9f463, distance_const_OpIndex_ptr, distance_const_WasmCodeRange_ptr,
    distance_const_i32_ptr, distance_const_i8_ptr, distance_const_u32_ptr, distance_const_u8_ptr,
};
use crate::src::base::memcopy::MemCopy;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__memory::pointer_traits::{
    to_address_OpIndex, to_address_WasmCodeRange, to_address_const_OpIndex, to_address_const_WasmCodeRange,
    to_address_const_i32, to_address_const_i8, to_address_const_u16, to_address_const_u32, to_address_const_u8,
    to_address_i32, to_address_i8, to_address_u16, to_address_u32, to_address_u8,
};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;

// Version of `std::copy()` that delegates to `base::MemCopy()` when possible.
// Unlike `std::copy()` we don't allow any overlaps as our implementation
// assumes `std::execution::par_unseq` execution policy under the hood.
pub unsafe fn Copy__const_i8_ptr_i8_ptr(first: *const i8, last: *const i8, d_first: *mut i8) -> *mut i8 {
    let count = distance_const_i8_ptr(first, last);
    let src_ptr = to_address_const_i8(first);
    let dest_ptr = to_address_i8(d_first);
    MemCopy(dest_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, (count as usize).wrapping_mul(size_of::<i8>()));
    d_first.offset(count)
}

pub unsafe fn Copy__const_i32_ptr_i32_ptr(first: *const i32, last: *const i32, d_first: *mut i32) -> *mut i32 {
    let count = distance_const_i32_ptr(first, last);
    let src_ptr = to_address_const_i32(first);
    let dest_ptr = to_address_i32(d_first);
    MemCopy(dest_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, (count as usize).wrapping_mul(size_of::<i32>()));
    d_first.offset(count)
}

pub unsafe fn Copy__const_u8_ptr_u8_ptr(first: *const u8, last: *const u8, d_first: *mut u8) -> *mut u8 {
    let count = distance_const_u8_ptr(first, last);
    let src_ptr = to_address_const_u8(first);
    let dest_ptr = to_address_u8(d_first);
    MemCopy(dest_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, (count as usize).wrapping_mul(size_of::<u8>()));
    d_first.offset(count)
}

pub unsafe fn Copy__const_u32_ptr_u32_ptr(first: *const u32, last: *const u32, d_first: *mut u32) -> *mut u32 {
    let count = distance_const_u32_ptr(first, last);
    let src_ptr = to_address_const_u32(first);
    let dest_ptr = to_address_u32(d_first);
    MemCopy(dest_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, (count as usize).wrapping_mul(size_of::<u32>()));
    d_first.offset(count)
}

pub unsafe fn Copy__const_u16_ptr_u16_ptr(first: *const u16, last: *const u16, d_first: *mut u16) -> *mut u16 {
    let count = __Cr_distance_const_u16_ptr_u16_ptr_u16_ptr_73_9f463(first, last);
    let src_ptr = to_address_const_u16(first);
    let dest_ptr = to_address_u16(d_first);
    MemCopy(dest_ptr as *mut rt::c_void, src_ptr as *const rt::c_void, (count as usize).wrapping_mul(size_of::<u16>()));
    d_first.offset(count)
}

pub unsafe fn Copy__const_OpIndex_ptr_OpIndex_ptr(
    first: *const OpIndex,
    last: *const OpIndex,
    d_first: *mut OpIndex,
) -> *mut OpIndex {
    let count = distance_const_OpIndex_ptr(first, last);
    let src_ptr = to_address_const_OpIndex(first);
    let dest_ptr = to_address_OpIndex(d_first);
    MemCopy(
        dest_ptr as *mut rt::c_void,
        src_ptr as *const rt::c_void,
        (count as usize).wrapping_mul(size_of::<OpIndex>()),
    );
    d_first.offset(count)
}

pub unsafe fn Copy__2426(
    first: *const WasmCodeRange,
    last: *const WasmCodeRange,
    d_first: *mut WasmCodeRange,
) -> *mut WasmCodeRange {
    let count = distance_const_WasmCodeRange_ptr(first, last);
    let src_ptr = to_address_const_WasmCodeRange(first);
    let dest_ptr = to_address_WasmCodeRange(d_first);
    MemCopy(
        dest_ptr as *mut rt::c_void,
        src_ptr as *const rt::c_void,
        (count as usize).wrapping_mul(size_of::<WasmCodeRange>()),
    );
    d_first.offset(count)
}
