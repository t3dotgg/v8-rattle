// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/erase_if_container.h

use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator_c6d5};
use crate::lib::unordered_set::unordered_set_WasmCode_ptr;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_engine::WasmEngine_FreeNativeModule_Lambda;

pub unsafe fn __libcpp_erase_if_container_b090(
    __c: *mut unordered_set_WasmCode_ptr,
    __pred: *mut WasmEngine_FreeNativeModule_Lambda,
) -> usize {
    let old_size = unordered_set_WasmCode_ptr::__Cr_size_const_25261(__c);
    let last = unordered_set_WasmCode_ptr::__Cr_end_58833(__c);
    let mut iter = unordered_set_WasmCode_ptr::__Cr_begin_aca29(__c);
    while __Cr_op_ne_T_T_abc4b::<*mut WasmCode, *mut WasmCode>(iter, last) {
        if WasmEngine_FreeNativeModule_Lambda::call(__pred, *iter.op_deref()) {
            iter = unordered_set_WasmCode_ptr::__Cr_erase_T_f9d75(__c, iter);
        } else {
            __hash_const_iterator_c6d5::op_inc(&raw mut iter);
        }
    }
    old_size.wrapping_sub(unordered_set_WasmCode_ptr::__Cr_size_const_25261(__c))
}
