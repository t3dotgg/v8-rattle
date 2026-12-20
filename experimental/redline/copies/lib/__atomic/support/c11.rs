//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support/c11.h

use crate::experimental::redline::corpus::feature_weights::FeatureWeights;
use crate::experimental::redline::engine::fuzzer::Fuzzer;
use crate::lib::__atomic::memory_order::memory_order;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_const_FeatureWeights_ptr {
    pub __a_value: *const FeatureWeights,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_base_impl_Fuzzer_ptr {
    pub __a_value: *mut Fuzzer,
}

pub unsafe fn __cxx_atomic_store_const_FeatureWeights_ptr(
    __a: *mut __cxx_atomic_base_impl_const_FeatureWeights_ptr,
    __val: *const FeatureWeights,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_store_Fuzzer_ptr(
    __a: *mut __cxx_atomic_base_impl_Fuzzer_ptr,
    __val: *mut Fuzzer,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_load_const_FeatureWeights_ptr(
    __a: *const __cxx_atomic_base_impl_const_FeatureWeights_ptr,
    __order: memory_order,
) -> *const FeatureWeights {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_load_Fuzzer_ptr(
    __a: *const __cxx_atomic_base_impl_Fuzzer_ptr,
    __order: memory_order,
) -> *mut Fuzzer {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}
