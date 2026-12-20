//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use crate::experimental::redline::copies::lib::__atomic::support::{
    __cxx_atomic_impl_Fuzzer_ptr, __cxx_atomic_impl_const_FeatureWeights_ptr,
};
use crate::experimental::redline::copies::lib::__atomic::support::c11::{
    __cxx_atomic_base_impl_Fuzzer_ptr, __cxx_atomic_base_impl_const_FeatureWeights_ptr, __cxx_atomic_load_Fuzzer_ptr,
    __cxx_atomic_load_const_FeatureWeights_ptr, __cxx_atomic_store_Fuzzer_ptr,
    __cxx_atomic_store_const_FeatureWeights_ptr,
};
use crate::experimental::redline::corpus::feature_weights::FeatureWeights;
use crate::experimental::redline::engine::fuzzer::Fuzzer;
use crate::lib::__atomic::atomic::__atomic_base_i32_1;
use crate::lib::__atomic::memory_order::{memory_order, memory_order_seq_cst};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_const_FeatureWeights_ptr_0 {
    pub __a_: __cxx_atomic_impl_const_FeatureWeights_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __atomic_base_Fuzzer_ptr_0 {
    pub __a_: __cxx_atomic_impl_Fuzzer_ptr,
}

impl __atomic_base_const_FeatureWeights_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *const FeatureWeights, __m: memory_order) {
        __cxx_atomic_store_const_FeatureWeights_ptr(
            &raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_const_FeatureWeights_ptr,
            __d,
            __m,
        );
    }
}

impl __atomic_base_Fuzzer_ptr_0 {
    #[inline]
    pub unsafe fn store(this: *mut Self, __d: *mut Fuzzer, __m: memory_order) {
        __cxx_atomic_store_Fuzzer_ptr(&raw mut (*this).__a_ as *mut __cxx_atomic_base_impl_Fuzzer_ptr, __d, __m);
    }
}

impl __atomic_base_const_FeatureWeights_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *const FeatureWeights {
        __cxx_atomic_load_const_FeatureWeights_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_const_FeatureWeights_ptr,
            __m,
        )
    }
}

impl __atomic_base_Fuzzer_ptr_0 {
    #[inline]
    pub unsafe fn load(this: *const Self, __m: memory_order) -> *mut Fuzzer {
        __cxx_atomic_load_Fuzzer_ptr(
            &raw mut (*(this as *mut Self)).__a_ as *const __cxx_atomic_base_impl_Fuzzer_ptr,
            __m,
        )
    }
}

impl __atomic_base_i32_1 {
    #[inline]
    pub unsafe fn op_post_dec(this: *mut Self, p1: i32) -> i32 { Self::fetch_sub(this, 1, memory_order_seq_cst) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_const_FeatureWeights_ptr {
    pub base: __atomic_base_const_FeatureWeights_ptr_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atomic_Fuzzer_ptr {
    pub base: __atomic_base_Fuzzer_ptr_0,
}
