// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/pointer_traits.h

use crate::lib::__memory::pointer_traits::{pointer_traits___tree_node_base_void_ptr_ptr, pointer_traits_ee1e};
use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::{__wrap_iter_Run_ptr, __wrap_iter_const_Run_ptr};
use crate::test_::benchmarks::cpp::copies::lib::__tree::{
    __tree_node_1bea, __tree_node_3459, __tree_node_8d61, __tree_node_d867,
};
use crate::test_::benchmarks::cpp::copies::lib::__utility::pair::{
    pair_6126, pair_const_i32_PerFamilyRunReports, pair_const_string_Counter, pair_const_string_CounterStat,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bee3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_d3d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_e052 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_796d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fb9f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_55b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6d06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_bea7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_string_Counter_ptr {
    pub _empty: u8,
}

impl pointer_traits_bee3 {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_const_string_Counter) -> *const pair_const_string_Counter { __r }
}

impl pointer_traits_d3d1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_1bea) -> *mut __tree_node_1bea { __r }
}

impl pointer_traits_e052 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_d867) -> *mut __tree_node_d867 { __r }
}

impl pointer_traits_796d {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_3459) -> *mut __tree_node_3459 { __r }
}

impl pointer_traits_fb9f {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8d61) -> *mut __tree_node_8d61 { __r }
}

impl pointer_traits_55b4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_6126) -> *mut pair_6126 { __r }
}

impl pointer_traits_6d06 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_PerFamilyRunReports) -> *mut pair_const_i32_PerFamilyRunReports {
        __r
    }
}

impl pointer_traits_bea7 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_CounterStat) -> *mut pair_const_string_CounterStat { __r }
}

impl pointer_traits_pair_const_string_Counter_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_Counter) -> *mut pair_const_string_Counter { __r }
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Run_ptr_0(__p: __wrap_iter_Run_ptr) -> *mut BenchmarkReporter_Run {
    __p.op_arrow()
}

#[inline]
pub unsafe fn __to_address___wrap_iter_const_Run_ptr_0(__p: __wrap_iter_const_Run_ptr) -> *const BenchmarkReporter_Run {
    __p.op_arrow()
}

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_751a(
    __p: *mut __tree_node_1bea,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3b1d(
    __p: *mut __tree_node_d867,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_819e(
    __p: *mut __tree_node_3459,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e21b(
    __p: *mut __tree_node_8d61,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0831(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_1bea {
    if !__p.is_null() {
        pointer_traits_d3d1::pointer_to(__p as *mut __tree_node_1bea)
    } else {
        std::ptr::null_mut::<__tree_node_1bea>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2e4e(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_1bea {
    if !__p.is_null() {
        pointer_traits_d3d1::pointer_to(__p as *mut __tree_node_1bea)
    } else {
        std::ptr::null_mut::<__tree_node_1bea>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8687(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_d867 {
    if !__p.is_null() {
        pointer_traits_e052::pointer_to(__p as *mut __tree_node_d867)
    } else {
        std::ptr::null_mut::<__tree_node_d867>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_34b0(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_d867 {
    if !__p.is_null() {
        pointer_traits_e052::pointer_to(__p as *mut __tree_node_d867)
    } else {
        std::ptr::null_mut::<__tree_node_d867>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7a65(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_3459 {
    if !__p.is_null() {
        pointer_traits_796d::pointer_to(__p as *mut __tree_node_3459)
    } else {
        std::ptr::null_mut::<__tree_node_3459>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_7d25(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_3459 {
    if !__p.is_null() {
        pointer_traits_796d::pointer_to(__p as *mut __tree_node_3459)
    } else {
        std::ptr::null_mut::<__tree_node_3459>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1743(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8d61 {
    if !__p.is_null() {
        pointer_traits_fb9f::pointer_to(__p as *mut __tree_node_8d61)
    } else {
        std::ptr::null_mut::<__tree_node_8d61>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_adbf(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8d61 {
    if !__p.is_null() {
        pointer_traits_fb9f::pointer_to(__p as *mut __tree_node_8d61)
    } else {
        std::ptr::null_mut::<__tree_node_8d61>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_64e0(__p: *mut __tree_node_1bea) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a999(__p: *mut __tree_node_d867) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_925e(__p: *mut __tree_node_3459) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3b6c(__p: *mut __tree_node_8d61) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}
