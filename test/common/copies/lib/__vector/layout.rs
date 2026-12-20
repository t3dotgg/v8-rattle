//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::lib::__filesystem::path::path;
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __split_buffer_size_layout_61b9, __split_buffer_size_layout_8155,
    __split_buffer_size_layout_b65a, __split_buffer_size_layout_d2d1,
};
use crate::lib::__vector::layout::{
    __vector_layout_TestPartResult_2622, __vector_layout_TestProperty_a912,
    __vector_layout_TraceInfo_allocator_TraceInfo, __vector_layout_path_allocator_path,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestProperty;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __relocate___split_buffer_path_62d1_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<path>,
    ) {
        __split_buffer_size_layout_61b9::__relocate_path_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_61b9,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_TestPartResult_3a62_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<TestPartResult>,
    ) {
        __split_buffer_size_layout_b65a::__relocate_TestPartResult_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_b65a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TestProperty_a912 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_TestProperty_77d8_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<TestProperty>,
    ) {
        __split_buffer_size_layout_8155::__relocate_TestProperty_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_8155,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TraceInfo_allocator_TraceInfo {
    #[inline]
    pub unsafe fn __relocate___split_buffer_TraceInfo_ef8f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<TraceInfo>,
    ) {
        __split_buffer_size_layout_d2d1::__relocate_TraceInfo_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_d2d1,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}
