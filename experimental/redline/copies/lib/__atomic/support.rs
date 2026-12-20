//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support.h

pub mod c11;

use crate::experimental::redline::copies::lib::__atomic::support::c11::{
    __cxx_atomic_base_impl_Fuzzer_ptr, __cxx_atomic_base_impl_const_FeatureWeights_ptr,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_const_FeatureWeights_ptr {
    pub base: __cxx_atomic_base_impl_const_FeatureWeights_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_Fuzzer_ptr {
    pub base: __cxx_atomic_base_impl_Fuzzer_ptr,
}
