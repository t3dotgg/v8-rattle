//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/valid_range.h

use crate::include::v8_unwinder::MemoryRange;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_MemoryRange_ptr, __wrap_iter_WasmCode_ptr_ptr, __wrap_iter_pair_i32_i32_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d, __to_address_BasePage_ptr, __to_address_MemoryRange,
    __to_address___wrap_iter_MemoryRange_ptr_0, __to_address___wrap_iter_WasmCode_ptr_ptr_0, __to_address_const_i32,
    __to_address_i32, __to_address_void_ptr,
};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::utils::boxed_float::Float32;
use crate::test_::common::copies::lib::__memory::pointer_traits::__to_address___wrap_iter_pair_i32_i32_ptr_0;
use crate::test_::unittests::copies::include::cppgc::member::BasicMember_GCed_50b4;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_cf9f, __wrap_iter_const_AllocatedOperand_ptr,
};
use crate::test_::unittests::copies::lib::__memory::pointer_traits::{
    __to_address_42ef, __to_address_4b08, __to_address_OldSignalHandler, __to_address_Regexp_ptr,
    __to_address_const_Float32, __to_address_const_HeapBase_ptr, __to_address_const_Simd128, __to_address_eff0,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::OldSignalHandler;
use crate::third_party::re2::src::re2::regexp::Regexp;

// This function allows the compiler to assume that [__first, __last) is a valid range as defined above.
//
// In practice, we only add explicit assumptions for bullets (1) and (3). These assumptions allow (currently only
// clang-based compilers) to auto-vectorize algorithms that contain early returns.
#[inline]
pub unsafe fn __assume_valid_range_72b5(
    __first: *mut *const BasicMember_GCed_50b4,
    __last: *mut *const BasicMember_GCed_50b4,
) {
    std::convert::identity(__to_address_4b08(*__first));
    std::convert::identity(__to_address_4b08(*__last));
}

#[inline]
pub unsafe fn __Cr___assume_valid_range_i32_ptr_ref_i32_ptr_ref_i32_ptr_ref_i32_ptr_ref_56_9ac5b(
    __first: *mut *const i32,
    __last: *mut *const i32,
) {
    std::convert::identity(__to_address_const_i32(*__first));
    std::convert::identity(__to_address_const_i32(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_Float32_ptr_ref_Float32_ptr_ref(
    __first: *mut *const Float32,
    __last: *mut *const Float32,
) {
    std::convert::identity(__to_address_const_Float32(*__first));
    std::convert::identity(__to_address_const_Float32(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_Simd128_ptr_ref_Simd128_ptr_ref(
    __first: *mut *const Simd128,
    __last: *mut *const Simd128,
) {
    std::convert::identity(__to_address_const_Simd128(*__first));
    std::convert::identity(__to_address_const_Simd128(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_b5b7(__first: *mut *mut *mut BasePage, __last: *mut *mut *mut BasePage) {
    std::convert::identity(__to_address_BasePage_ptr(*__first));
    std::convert::identity(__to_address_BasePage_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_456f(__first: *mut *const *mut HeapBase, __last: *mut *const *mut HeapBase) {
    std::convert::identity(__to_address_const_HeapBase_ptr(*__first));
    std::convert::identity(__to_address_const_HeapBase_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_0213(__first: *mut *mut OldSignalHandler, __last: *mut *mut OldSignalHandler) {
    std::convert::identity(__to_address_OldSignalHandler(*__first));
    std::convert::identity(__to_address_OldSignalHandler(*__last));
}

#[inline]
pub unsafe fn __Cr___assume_valid_range_i32_ptr_ref_i32_ptr_ref_i32_ptr_ref_i32_ptr_ref_56_05a6c(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
) {
    std::convert::identity(__to_address_i32(*__first));
    std::convert::identity(__to_address_i32(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_d058(__first: *mut *mut *mut Regexp, __last: *mut *mut *mut Regexp) {
    std::convert::identity(__to_address_Regexp_ptr(*__first));
    std::convert::identity(__to_address_Regexp_ptr(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_7901(
    __first: *mut __wrap_iter_const_AllocatedOperand_ptr,
    __last: *mut __wrap_iter_const_AllocatedOperand_ptr,
) {
    std::convert::identity(__to_address_42ef(*__first));
    std::convert::identity(__to_address_42ef(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_2b97(
    __first: *mut __wrap_iter_pair_i32_i32_ptr,
    __last: *mut __wrap_iter_pair_i32_i32_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_pair_i32_i32_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_pair_i32_i32_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_6830(__first: *mut __wrap_iter_cf9f, __last: *mut __wrap_iter_cf9f) {
    std::convert::identity(__to_address_eff0(*__first));
    std::convert::identity(__to_address_eff0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_28f2(
    __first: *mut __wrap_iter_MemoryRange_ptr,
    __last: *mut __wrap_iter_MemoryRange_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_MemoryRange_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_MemoryRange_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_4066(
    __first: *mut __wrap_iter_WasmCode_ptr_ptr,
    __last: *mut __wrap_iter_WasmCode_ptr_ptr,
) {
    std::convert::identity(__to_address___wrap_iter_WasmCode_ptr_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_WasmCode_ptr_ptr_0(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_fe9b(__first: *mut *mut MemoryRange, __last: *mut *mut MemoryRange) {
    std::convert::identity(__to_address_MemoryRange(*__first));
    std::convert::identity(__to_address_MemoryRange(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_Node_ptr_ptr_ref_8252(__first: *mut *mut *mut Node, __last: *mut *mut *mut Node) {
    std::convert::identity(__Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d(*__first));
    std::convert::identity(__Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d(*__last));
}

#[inline]
pub unsafe fn __assume_valid_range_void_ptr_ptr_ref_fb3a(
    __first: *mut *mut *mut rt::c_void,
    __last: *mut *mut *mut rt::c_void,
) {
    std::convert::identity(__to_address_void_ptr(*__first));
    std::convert::identity(__to_address_void_ptr(*__last));
}
