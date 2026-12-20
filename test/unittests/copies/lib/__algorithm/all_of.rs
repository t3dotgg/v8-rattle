// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/all_of.h

use crate::lib::__algorithm::all_of::{
    __all_of_5988_Lambda, __all_of_Lambda, __all_of_Regexp_ptr_ptr_6527_Lambda, __all_of_const_i32_ptr_e180_Lambda,
    __all_of_f1f7_Lambda,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__type_traits::invoke::__Cr___invoke_fn_ref_T_88_92789;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::test_::unittests::copies::lib::__algorithm::any_of::{
    __any_of_93b4, __any_of_Regexp_ptr_ptr_6914, __any_of_ce96, __any_of_const_i32_ptr_79d9, __any_of_d6e2,
};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_c1511,
    __Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_3ae89,
    __Cr___invoke_Lambda_ref_WasmCode_ptr_ref_Lambda_ref_WasmCode_ptr_ref_88_aa746,
    __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_86c8b,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda;
use crate::test_::unittests::wasm::streaming_compilation_unittest::GetValidCompiledModuleBytes_Lambda;
use crate::third_party::re2::src::re2::regexp::Regexp;

#[inline]
pub unsafe fn __all_of_const_i32_ptr_e180(
    __first: *const i32,
    __last: *const i32,
    __pred: *mut AllResultsEqual_Lambda<i32>,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_const_i32_ptr_e180_Lambda { __pred, _of: std::marker::PhantomData };
    !__any_of_const_i32_ptr_79d9(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_9998(
    __first: *const Float32,
    __last: *const Float32,
    __pred: *mut crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_Lambda::<
        *const Float32,
        crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda,
    > {
        __pred,
        _of: std::marker::PhantomData,
    };
    !__any_of_ce96(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_f1f7(
    __first: *const Simd128,
    __last: *const Simd128,
    __pred: *mut AllResultsEqual_Lambda<Simd128>,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_f1f7_Lambda { __pred, _of: std::marker::PhantomData };
    !__any_of_d6e2(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_Regexp_ptr_ptr_6527(
    __first: *mut *mut Regexp,
    __last: *mut *mut Regexp,
    __pred: *mut Option<unsafe fn(*mut Regexp) -> bool>,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_Regexp_ptr_ptr_6527_Lambda { __pred, _of: std::marker::PhantomData };
    !__any_of_Regexp_ptr_ptr_6914(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_5988(
    __first: __wrap_iter<*mut *mut WasmCode>,
    __last: __wrap_iter<*mut *mut WasmCode>,
    __pred: *mut GetValidCompiledModuleBytes_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_5988_Lambda { __pred, _of: std::marker::PhantomData };
    !__any_of_93b4(__first, __last, &raw mut negated_pred, __proj)
}

impl __all_of_const_i32_ptr_e180_Lambda {
    #[inline]
    pub unsafe fn call_i32_ref(this: *const Self, __arg: i32) -> bool {
        !__Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_86c8b((*this).__pred, __arg)
    }
}

impl
    __all_of_Lambda<
        *const Float32,
        crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda,
    >
{
    #[inline]
    pub unsafe fn call_Float32_ref(this: *const Self, __arg: Float32) -> bool {
        !__Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_c1511((*this).__pred, __arg)
    }
}

impl __all_of_f1f7_Lambda {
    #[inline]
    pub unsafe fn call_Simd128_ref(this: *const Self, __arg: Simd128) -> bool {
        !__Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_3ae89((*this).__pred, __arg)
    }
}

impl __all_of_Regexp_ptr_ptr_6527_Lambda {
    #[inline]
    pub unsafe fn call_Regexp_ptr_ref(this: *const Self, __arg: *mut Regexp) -> bool {
        !__Cr___invoke_fn_ref_T_88_92789::<*mut Regexp>(*(*this).__pred, __arg)
    }
}

impl __all_of_5988_Lambda {
    #[inline]
    pub unsafe fn call_WasmCode_ptr_ref(this: *const Self, __arg: *mut WasmCode) -> bool {
        !__Cr___invoke_Lambda_ref_WasmCode_ptr_ref_Lambda_ref_WasmCode_ptr_ref_88_aa746((*this).__pred, __arg)
    }
}

#[inline]
pub unsafe fn all_of_const_i32_ptr_Lambda(
    __first: *const i32,
    __last: *const i32,
    mut __pred: AllResultsEqual_Lambda<i32>,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_const_i32_ptr_e180(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_const_Float32_ptr_Lambda(
    __first: *const Float32,
    __last: *const Float32,
    mut __pred: crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_9998(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_const_Simd128_ptr_Lambda(
    __first: *const Simd128,
    __last: *const Simd128,
    mut __pred: AllResultsEqual_Lambda<Simd128>,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_f1f7(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_Regexp_ptr_ptr_fn(
    __first: *mut *mut Regexp,
    __last: *mut *mut Regexp,
    mut __pred: Option<unsafe fn(*mut Regexp) -> bool>,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_Regexp_ptr_ptr_6527(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of_bbb5(
    __first: __wrap_iter<*mut *mut WasmCode>,
    __last: __wrap_iter<*mut *mut WasmCode>,
    mut __pred: GetValidCompiledModuleBytes_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_5988(__first, __last, &raw mut __pred, proj)
}
