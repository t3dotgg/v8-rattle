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

use crate::lib::__functional::identity::__identity;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_WasmCode_ptr_ptr;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::test_::unittests::copies::lib::__algorithm::any_of::{
    __any_of_210e, __any_of_93b4, __any_of_Regexp_ptr_ptr_6914, __any_of_ce96, __any_of_const_i32_ptr_79d9,
    __any_of_d6e2, __any_of_eb20,
};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_c1511,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_0ffa3,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_26576,
    __Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_3ae89,
    __Cr___invoke_Lambda_ref_WasmCode_ptr_ref_Lambda_ref_WasmCode_ptr_ref_88_aa746,
    __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_86c8b, __invoke_fn_ref_Regexp_ptr_ref,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer_9b84_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_c419_TryMatchHeapObject_Lambda,
};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    AllResultsEqual_Simd128_Lambda, AllResultsEqual_i32_Lambda,
};
use crate::test_::unittests::wasm::streaming_compilation_unittest::GetValidCompiledModuleBytes_Lambda;
use crate::third_party::re2::src::re2::regexp::Regexp;

#[inline]
pub unsafe fn __all_of_const_i32_ptr_e180(
    __first: *const i32,
    __last: *const i32,
    __pred: *mut AllResultsEqual_i32_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_i32_ptr_e180_Lambda { __pred };
    !__any_of_const_i32_ptr_79d9(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_9998(
    __first: *const Float32,
    __last: *const Float32,
    __pred: *mut AllResultsEqual_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_9998_Lambda { __pred };
    !__any_of_ce96(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_f1f7(
    __first: *const Simd128,
    __last: *const Simd128,
    __pred: *mut AllResultsEqual_Simd128_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_f1f7_Lambda { __pred };
    !__any_of_d6e2(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_9121(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_9b84_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_9121_Lambda { __pred };
    !__any_of_210e(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_5414(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_c419_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_5414_Lambda { __pred };
    !__any_of_eb20(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_Regexp_ptr_ptr_6527(
    __first: *mut *mut Regexp,
    __last: *mut *mut Regexp,
    __pred: *mut Option<unsafe fn(*mut Regexp) -> bool>,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_Regexp_ptr_ptr_6527_Lambda { __pred };
    !__any_of_Regexp_ptr_ptr_6914(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_5988(
    __first: __wrap_iter_WasmCode_ptr_ptr,
    __last: __wrap_iter_WasmCode_ptr_ptr,
    __pred: *mut GetValidCompiledModuleBytes_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_5988_Lambda { __pred };
    !__any_of_93b4(__first, __last, &raw mut negated_pred, __proj)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_9121_Lambda {
    pub __pred: *mut MachineOptimizationReducer_9b84_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_5988_Lambda {
    pub __pred: *mut GetValidCompiledModuleBytes_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_i32_ptr_e180_Lambda {
    pub __pred: *mut AllResultsEqual_i32_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_5414_Lambda {
    pub __pred: *mut MachineOptimizationReducer_c419_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_9998_Lambda {
    pub __pred: *mut AllResultsEqual_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_f1f7_Lambda {
    pub __pred: *mut AllResultsEqual_Simd128_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_Regexp_ptr_ptr_6527_Lambda {
    pub __pred: *mut Option<unsafe fn(*mut Regexp) -> bool>,
}

impl __all_of_const_i32_ptr_e180_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: i32) -> bool {
        !__Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_86c8b((*this).__pred, __arg)
    }
}

impl __all_of_9998_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: Float32) -> bool {
        !__Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_c1511((*this).__pred, __arg)
    }
}

impl __all_of_f1f7_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: Simd128) -> bool {
        !__Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_3ae89((*this).__pred, __arg)
    }
}

impl __all_of_9121_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_26576((*this).__pred, __arg)
    }
}

impl __all_of_5414_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_0ffa3((*this).__pred, __arg)
    }
}

impl __all_of_Regexp_ptr_ptr_6527_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: *mut Regexp) -> bool {
        !__invoke_fn_ref_Regexp_ptr_ref(*(*this).__pred, __arg)
    }
}

impl __all_of_5988_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: *mut WasmCode) -> bool {
        !__Cr___invoke_Lambda_ref_WasmCode_ptr_ref_Lambda_ref_WasmCode_ptr_ref_88_aa746((*this).__pred, __arg)
    }
}

#[inline]
pub unsafe fn all_of_const_i32_ptr_Lambda(
    __first: *const i32,
    __last: *const i32,
    mut __pred: AllResultsEqual_i32_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_i32_ptr_e180(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of_const_Float32_ptr_Lambda(
    __first: *const Float32,
    __last: *const Float32,
    mut __pred: AllResultsEqual_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_9998(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of_const_Simd128_ptr_Lambda(
    __first: *const Simd128,
    __last: *const Simd128,
    mut __pred: AllResultsEqual_Simd128_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_f1f7(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_4855d(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_9b84_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_9121(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_3181c(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_c419_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_5414(__first, __last, &raw mut __pred, &raw mut proj)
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
    __first: __wrap_iter_WasmCode_ptr_ptr,
    __last: __wrap_iter_WasmCode_ptr_ptr,
    mut __pred: GetValidCompiledModuleBytes_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_5988(__first, __last, &raw mut __pred, &raw mut proj)
}
