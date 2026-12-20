// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/any_of.h

use crate::lib::__algorithm::all_of::{
    __all_of_5988_Lambda, __all_of_Lambda, __all_of_Regexp_ptr_ptr_6527_Lambda, __all_of_const_i32_ptr_e180_Lambda,
    __all_of_f1f7_Lambda,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__tree::{__tree_const_iterator_f0c6, __tree_node_1bd3};
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::test_::unittests::compiler::code_generator_unittest::TestEnvironment_AddStackSlots_Lambda;
use crate::test_::unittests::copies::lib::__algorithm::find_if::{
    __find_if_0472, __find_if_1b21, __find_if_331d, __find_if_8119, __find_if_Regexp_ptr_ptr_8421,
    __find_if_const_i32_ptr_b916,
};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda;
use crate::third_party::re2::src::re2::regexp::Regexp;

#[inline]
pub unsafe fn __any_of_const_i32_ptr_79d9(
    __first: *const i32,
    __last: *const i32,
    __pred: *mut __all_of_const_i32_ptr_e180_Lambda,
    __proj: __identity,
) -> bool {
    __find_if_const_i32_ptr_b916(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_ce96(
    __first: *const Float32,
    __last: *const Float32,
    __pred: *mut __all_of_Lambda<*const Float32, AllResultsEqual_Lambda>,
    __proj: __identity,
) -> bool {
    __find_if_331d(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_d6e2(
    __first: *const Simd128,
    __last: *const Simd128,
    __pred: *mut __all_of_f1f7_Lambda,
    __proj: __identity,
) -> bool {
    __find_if_1b21(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_Regexp_ptr_ptr_6914(
    __first: *mut *mut Regexp,
    __last: *mut *mut Regexp,
    __pred: *mut __all_of_Regexp_ptr_ptr_6527_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_Regexp_ptr_ptr_8421(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_e885(
    __first: __map_const_iterator<__tree_const_iterator_f0c6>,
    __last: __map_const_iterator<__tree_const_iterator_f0c6>,
    __pred: *mut TestEnvironment_AddStackSlots_Lambda,
    __proj: __identity,
) -> bool {
    __Cr_op_ne_T_T_02a41::<MachineRepresentation, i32, __tree_node_1bd3>(
        __find_if_8119(__first, __last, __pred, __proj),
        __last,
    )
}

#[inline]
pub unsafe fn __any_of_93b4(
    __first: __wrap_iter<*mut *mut WasmCode>,
    __last: __wrap_iter<*mut *mut WasmCode>,
    __pred: *mut __all_of_5988_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_bc68b::<*mut WasmCode>(__find_if_0472(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn any_of_be3e(
    __first: __map_const_iterator<__tree_const_iterator_f0c6>,
    __last: __map_const_iterator<__tree_const_iterator_f0c6>,
    mut __pred: TestEnvironment_AddStackSlots_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_e885(__first, __last, &raw mut __pred, proj)
}
