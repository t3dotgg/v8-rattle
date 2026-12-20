// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-breakpoints-unittest.cc

use std::marker::PhantomData;
use crate::lib::array::{array, array_0_3};
use crate::lib::memory::allocator;
use crate::lib::utility::__empty;
use crate::lib::vector::vector;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{make_wasm_val, make_wasm_val_isize};

pub unsafe fn wasm_vec(ret: *mut vector<WasmValue, allocator<WasmValue>>) {
    let mut arr = array_0_3::<WasmValue, 20> { __elems: [__empty { _empty: 0 }; 20], _of: PhantomData };
    *ret = vector::with_first_first(
        array_0_3::<WasmValue, 20>::begin(&raw mut arr),
        array_0_3::<WasmValue, 20>::end(&raw mut arr),
    );
}

pub unsafe fn wasm_vec_f64(ret: *mut vector<WasmValue, allocator<WasmValue>>, args: f64, args_2: f64) {
    let mut arr = array::<WasmValue, 2> { __elems: [make_wasm_val(args), make_wasm_val(args_2)] };
    *ret = vector::with_first_first(array::begin_mut(&raw mut arr), array::end_mut(&raw mut arr));
}

pub unsafe fn wasm_vec_i32(
    ret: *mut vector<WasmValue, allocator<WasmValue>>,
    args: i32,
    args_2: isize,
    args_3: f32,
    args_4: f64,
) {
    let mut arr = array::<WasmValue, 4> {
        __elems: [make_wasm_val(args), make_wasm_val_isize(args_2), make_wasm_val(args_3), make_wasm_val(args_4)],
    };
    *ret = vector::with_first_first(array::begin_mut(&raw mut arr), array::end_mut(&raw mut arr));
}

pub unsafe fn wasm_vec_isize(ret: *mut vector<WasmValue, allocator<WasmValue>>, args: isize) {
    let mut arr = array::<WasmValue, 1> { __elems: [make_wasm_val_isize(args)] };
    *ret = vector::with_first_first(array::begin_mut(&raw mut arr), array::end_mut(&raw mut arr));
}
