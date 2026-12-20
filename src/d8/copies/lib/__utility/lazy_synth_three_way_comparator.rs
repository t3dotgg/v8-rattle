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
use crate::src::d8::copies::lib::__functional::operations::less_pair_string_ModuleType;
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_Worker;
use crate::src::d8::copies::lib::__utility::default_three_way_comparator::{
    __default_three_way_comparator_763b, __default_three_way_comparator_8d86, __default_three_way_comparator_dbb8,
};
use crate::src::d8::copies::lib::__utility::pair::{pair_string_ModuleType, pair_string_ScriptType};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_c1d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_bf62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_e1a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_9a70 {
    pub _empty: u8,
}

impl __lazy_synth_three_way_comparator_c1d4 {
    #[inline]
    pub unsafe fn new(p1: less_pair_string_ModuleType) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_bf62 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_e1a3 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_9a70 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_c1d4 {
    #[inline]
    pub unsafe fn call(
        __lhs: *const pair_string_ModuleType,
        __rhs: *const pair_string_ModuleType,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_dbb8::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_bf62 {
    #[inline]
    pub unsafe fn call(
        __lhs: *const pair_string_ModuleType,
        __rhs: *const pair_string_ModuleType,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_dbb8::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_e1a3 {
    #[inline]
    pub unsafe fn call(
        __lhs: *const pair_string_ScriptType,
        __rhs: *const pair_string_ScriptType,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_8d86::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_9a70 {
    #[inline]
    pub unsafe fn call(__lhs: shared_ptr_Worker, __rhs: shared_ptr_Worker) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_763b::call(__lhs, __rhs))
    }
}
