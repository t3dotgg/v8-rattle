//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h

use crate::lib::__functional::operations::less;
use crate::lib::__utility::lazy_synth_three_way_comparator::__eager_compare_result;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::copies::lib::__functional::operations::less_const_void_ptr;
use crate::test_::common::copies::lib::__utility::default_three_way_comparator::__default_three_way_comparator_vector_u16_vector_u16;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, Expectation_Less, UntypedFunctionMockerBase,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_9e62 {
    pub __comp_: *const less_const_void_ptr,
    pub __lhs_: *const *const rt::c_void,
    pub __rhs_: *const *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_f322 {
    pub __comp_: *const less,
    pub __lhs_: *const *const rt::c_void,
    pub __rhs_: *const *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_9560 {
    pub __comp_: *const less,
    pub __lhs_: *const *mut UntypedFunctionMockerBase,
    pub __rhs_: *const *mut UntypedFunctionMockerBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_WasmOpcode_WasmOpcode {
    pub __comp_: *const less,
    pub __lhs_: *const WasmOpcode,
    pub __rhs_: *const WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_Less_Expectation_Expectation {
    pub __comp_: *const Expectation_Less,
    pub __lhs_: *const Expectation,
    pub __rhs_: *const Expectation,
}

impl __lazy_compare_result_9e62 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less_const_void_ptr,
        __lhs: *const *const rt::c_void,
        __rhs: *const *const rt::c_void,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_f322 {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *const rt::c_void, __rhs: *const *const rt::c_void) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_9560 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *mut UntypedFunctionMockerBase,
        __rhs: *const *mut UntypedFunctionMockerBase,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_WasmOpcode_WasmOpcode {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const WasmOpcode, __rhs: *const WasmOpcode) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_Less_Expectation_Expectation {
    #[inline]
    pub unsafe fn new(__comp: *const Expectation_Less, __lhs: *const Expectation, __rhs: *const Expectation) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_9e62 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_f322 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_void_ptr_ref_void_ptr_ref_void_ptr_ref_void_ptr_ref_const_374_1998c(
                *(*this).__lhs_,
                *(*this).__rhs_,
            );
        result
    }
}

impl __lazy_compare_result_less_9560 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_e06a(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_WasmOpcode_WasmOpcode {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_WasmOpcode_ref_WasmOpcode_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_Less_Expectation_Expectation {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call((*this).__lhs_, (*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_9e62 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_f322 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_void_ptr_ref_void_ptr_ref_void_ptr_ref_void_ptr_ref_const_374_1998c(
                *(*this).__rhs_,
                *(*this).__lhs_,
            );
        result
    }
}

impl __lazy_compare_result_less_9560 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_e06a(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_WasmOpcode_WasmOpcode {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_WasmOpcode_ref_WasmOpcode_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_Less_Expectation_Expectation {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call((*this).__rhs_, (*this).__lhs_);
        result
    }
}

// This class provides three way comparison between _LHS and _RHS as efficiently as possible. This can be specialized if
// a comparator only compares part of the object, potentially allowing an efficient three way comparison between the
// subobjects. The specialization should use the __lazy_synth_three_way_comparator for the subobjects to achieve this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_ce5a {
    pub __comp_: *const less_const_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_fafd {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_3c24 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_WasmOpcode_WasmOpcode {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_Less_Expectation_Expectation {
    pub __comp_: *const Expectation_Less,
}

impl __lazy_synth_three_way_comparator_ce5a {
    #[inline]
    pub unsafe fn new(__comp: *const less_const_void_ptr) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_fafd {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_3c24 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_WasmOpcode_WasmOpcode {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_Less_Expectation_Expectation {
    #[inline]
    pub unsafe fn new(__comp: *const Expectation_Less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_ce5a {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const rt::c_void,
        __rhs: *const *const rt::c_void,
    ) -> __lazy_compare_result_9e62 {
        __lazy_compare_result_9e62::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_fafd {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const rt::c_void,
        __rhs: *const *const rt::c_void,
    ) -> __lazy_compare_result_less_f322 {
        __lazy_compare_result_less_f322::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_3c24 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut UntypedFunctionMockerBase,
        __rhs: *const *mut UntypedFunctionMockerBase,
    ) -> __lazy_compare_result_less_9560 {
        __lazy_compare_result_less_9560::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_WasmOpcode_WasmOpcode {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const WasmOpcode,
        __rhs: *const WasmOpcode,
    ) -> __lazy_compare_result_less_WasmOpcode_WasmOpcode {
        __lazy_compare_result_less_WasmOpcode_WasmOpcode::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_Less_Expectation_Expectation {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Expectation,
        __rhs: *const Expectation,
    ) -> __lazy_compare_result_Less_Expectation_Expectation {
        __lazy_compare_result_Less_Expectation_Expectation::new((*this).__comp_, __lhs, __rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_vector_u16_vector_u16 {
    pub _empty: u8,
}

impl __lazy_synth_three_way_comparator_less_vector_u16_vector_u16 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn call(
        __lhs: *const __Cr_vector_u16_afb8d,
        __rhs: *const __Cr_vector_u16_afb8d,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_vector_u16_vector_u16::call(
            __lhs, __rhs,
        ))
    }
}
