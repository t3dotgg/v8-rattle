//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move_backward.h

use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::test_::common::copies::lib::__algorithm::copy_move_common::{
    __copy_backward_trivial_impl_TestInfo_ptr_TestInfo_ptr, __copy_backward_trivial_impl_TestSuite_ptr_TestSuite_ptr,
    __copy_move_unwrap_iters_2441, __copy_move_unwrap_iters_79c3,
};
use crate::test_::common::copies::lib::__algorithm::in_out_result::{
    __in_out_result_30ef, __in_out_result_8069, __in_out_result_TestInfo_ptr_ptr_66f3,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_TestInfo_ptr_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestInfo, TestSuite};

impl __move_backward_impl__ClassicAlgPolicy {
    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_TestInfo_ptr_TestInfo_ptr_0(
        self,
        __first: *mut *mut TestInfo,
        __last: *mut *mut TestInfo,
        __result: *mut *mut TestInfo,
    ) -> __in_out_result_TestInfo_ptr_ptr_66f3 {
        __copy_backward_trivial_impl_TestInfo_ptr_TestInfo_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_TestSuite_ptr_TestSuite_ptr_0(
        self,
        __first: *mut *mut TestSuite,
        __last: *mut *mut TestSuite,
        __result: *mut *mut TestSuite,
    ) -> __in_out_result_30ef {
        __copy_backward_trivial_impl_TestSuite_ptr_TestSuite_ptr(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_backward_1007(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
    __result: __wrap_iter_TestInfo_ptr_ptr,
) -> __in_out_result_8069 {
    __copy_move_unwrap_iters_79c3(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_7c9f(
    __first: *mut *mut TestSuite,
    __last: *mut *mut TestSuite,
    __result: *mut *mut TestSuite,
) -> __in_out_result_30ef {
    __copy_move_unwrap_iters_2441(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward_3f48(
    __first: *mut *mut TestSuite,
    __last: *mut *mut TestSuite,
    __result: *mut *mut TestSuite,
) -> *mut *mut TestSuite {
    __move_backward_7c9f(__first, __last, __result).__out_
}
