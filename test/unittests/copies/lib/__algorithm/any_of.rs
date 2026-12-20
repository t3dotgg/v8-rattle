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

use crate::lib::__functional::identity::__identity;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_WasmCode_ptr_ptr;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::function_body_decoder_impl::CatchCase;
use crate::test_::unittests::compiler::code_generator_unittest::TestEnvironment_AddStackSlots_Lambda;
use crate::test_::unittests::copies::lib::__algorithm::all_of::{
    __all_of_5414_Lambda, __all_of_5988_Lambda, __all_of_9121_Lambda, __all_of_9998_Lambda,
    __all_of_Regexp_ptr_ptr_6527_Lambda, __all_of_const_i32_ptr_e180_Lambda, __all_of_f1f7_Lambda,
};
use crate::test_::unittests::copies::lib::__algorithm::find_if::{
    __find_if_0472, __find_if_1b21, __find_if_331d, __find_if_5c17, __find_if_8119, __find_if_CatchCase_ptr_bbbe,
    __find_if_Regexp_ptr_ptr_8421, __find_if_const_i32_ptr_b916, __find_if_ed4a,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_WasmCode_ptr_ptr_ref;
use crate::test_::unittests::copies::lib::map::{__map_const_iterator_d578, op_ne___map_const_iterator_d578_ref};
use crate::test_::unittests::copies::src::wasm::function_body_decoder_impl::WasmFullDecoder_c1a8_HasCatchAll_Lambda;
use crate::third_party::re2::src::re2::regexp::Regexp;

#[inline]
pub unsafe fn __any_of_const_i32_ptr_79d9(
    __first: *const i32,
    __last: *const i32,
    __pred: *mut __all_of_const_i32_ptr_e180_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_i32_ptr_b916(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_ce96(
    __first: *const Float32,
    __last: *const Float32,
    __pred: *mut __all_of_9998_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_331d(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_d6e2(
    __first: *const Simd128,
    __last: *const Simd128,
    __pred: *mut __all_of_f1f7_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_1b21(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_210e(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_9121_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_5c17(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_eb20(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_5414_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_ed4a(__first, __last, __pred, __proj) != __last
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
    __first: __map_const_iterator_d578,
    __last: __map_const_iterator_d578,
    __pred: *mut TestEnvironment_AddStackSlots_Lambda,
    __proj: __identity,
) -> bool {
    op_ne___map_const_iterator_d578_ref(__find_if_8119(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_93b4(
    __first: __wrap_iter_WasmCode_ptr_ptr,
    __last: __wrap_iter_WasmCode_ptr_ptr,
    __pred: *mut __all_of_5988_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_WasmCode_ptr_ptr_ref(__find_if_0472(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_CatchCase_ptr_064e(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    __pred: *mut WasmFullDecoder_c1a8_HasCatchAll_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_CatchCase_ptr_bbbe(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn any_of_be3e(
    __first: __map_const_iterator_d578,
    __last: __map_const_iterator_d578,
    mut __pred: TestEnvironment_AddStackSlots_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_e885(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn any_of_CatchCase_ptr_Lambda(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    mut __pred: WasmFullDecoder_c1a8_HasCatchAll_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_CatchCase_ptr_064e(__first, __last, &raw mut __pred, &raw mut proj)
}
