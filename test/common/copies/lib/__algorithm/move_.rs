//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move.h

use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::string::string;
use crate::test_::common::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters_19c2, __copy_move_unwrap_iters_3200, __copy_move_unwrap_iters_4516,
    __copy_move_unwrap_iters_5faa, __copy_move_unwrap_iters_c302, __copy_move_unwrap_iters_c783,
    __copy_move_unwrap_iters_f161, __copy_move_unwrap_iters_fc24, __copy_move_unwrap_iters_fcda,
    __copy_trivial_impl_44e7, __copy_trivial_impl_TestInfo_ptr_TestInfo_ptr,
    __copy_trivial_impl_TestSuite_ptr_TestSuite_ptr, __copy_trivial_impl_i8_ptr_i8_ptr,
};
use crate::test_::common::copies::lib::__algorithm::in_out_result::{
    __in_out_result_30ef, __in_out_result_5461, __in_out_result_5851, __in_out_result_8069, __in_out_result_8f90,
    __in_out_result_TestInfo_ptr_ptr_37c9, __in_out_result_TestInfo_ptr_ptr_66f3, __in_out_result_a81d,
    __in_out_result_dfa4, __in_out_result_i8_ptr_ptr_i8_ptr_ptr, __in_out_result_string_ptr_0f4e,
    __in_out_result_string_ptr_19fd,
};
use crate::test_::common::copies::lib::__iterator::insert_iterator::{
    insert_iterator_unordered_set_string, insert_iterator_vector_string,
};
use crate::test_::common::copies::lib::__iterator::reverse_iterator::{
    op_ne_TestInfo_ptr_ptr_cd0f, reverse_iterator_TestInfo_ptr_ptr, reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_TestInfo_ptr_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestEventListener, TestInfo, TestSuite};

impl __move_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_8836(
        self,
        mut __first: reverse_iterator_TestInfo_ptr_ptr,
        __last: reverse_iterator_TestInfo_ptr_ptr,
        mut __result: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
    ) -> __in_out_result_8f90 {
        while op_ne_TestInfo_ptr_ptr_cd0f(__first, __last) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_4484(__first);
            reverse_iterator_TestInfo_ptr_ptr::op_inc(&raw mut __first);
            reverse_iterator___wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut __result);
        }
        __in_out_result_8f90 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_string_ptr_f2f7(
        self,
        mut __first: *mut string,
        __last: *mut string,
        mut __result: insert_iterator_unordered_set_string,
    ) -> __in_out_result_string_ptr_0f4e {
        while __first != __last {
            insert_iterator_unordered_set_string::op_assign(
                insert_iterator_unordered_set_string::op_deref(&raw mut __result),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_57e0b(__first),
            );
            __first = __first.add(1);
        }
        __in_out_result_string_ptr_0f4e { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_string_ptr_8c62(
        self,
        mut __first: *mut string,
        __last: *mut string,
        mut __result: insert_iterator_vector_string,
    ) -> __in_out_result_string_ptr_19fd {
        while __first != __last {
            insert_iterator_vector_string::op_assign(
                insert_iterator_vector_string::op_deref(&raw mut __result),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_57e0b(__first),
            );
            __first = __first.add(1);
        }
        __in_out_result_string_ptr_19fd { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_9ace(
        self,
        mut __first: *mut Global_Context,
        __last: *mut Global_Context,
        mut __result: *mut Global_Context,
    ) -> __in_out_result_5461 {
        while __first != __last {
            Global_Context::op_assign_Context(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_Global_Context_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_5461 { __in_: __first, __out_: __result }
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_i8_ptr_i8_ptr_0(
        self,
        __first: *mut *mut i8,
        __last: *mut *mut i8,
        __result: *mut *mut i8,
    ) -> __in_out_result_i8_ptr_ptr_i8_ptr_ptr {
        __copy_trivial_impl_i8_ptr_i8_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_a44b(
        self,
        __first: *mut *mut TestEventListener,
        __last: *mut *mut TestEventListener,
        __result: *mut *mut TestEventListener,
    ) -> __in_out_result_5851 {
        __copy_trivial_impl_44e7(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_TestInfo_ptr_TestInfo_ptr_0(
        self,
        __first: *mut *mut TestInfo,
        __last: *mut *mut TestInfo,
        __result: *mut *mut TestInfo,
    ) -> __in_out_result_TestInfo_ptr_ptr_66f3 {
        __copy_trivial_impl_TestInfo_ptr_TestInfo_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_TestSuite_ptr_TestSuite_ptr_0(
        self,
        __first: *mut *mut TestSuite,
        __last: *mut *mut TestSuite,
        __result: *mut *mut TestSuite,
    ) -> __in_out_result_30ef {
        __copy_trivial_impl_TestSuite_ptr_TestSuite_ptr(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_f265(
    __first: *mut *mut i8,
    __last: *mut *mut i8,
    __result: *mut *mut i8,
) -> __in_out_result_i8_ptr_ptr_i8_ptr_ptr {
    __copy_move_unwrap_iters_19c2(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_40d9(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __result: insert_iterator_unordered_set_string,
) -> __in_out_result_dfa4 {
    __copy_move_unwrap_iters_4516(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8f41(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __result: insert_iterator_vector_string,
) -> __in_out_result_a81d {
    __copy_move_unwrap_iters_3200(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4eff(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
    __result: __wrap_iter_TestInfo_ptr_ptr,
) -> __in_out_result_8069 {
    __copy_move_unwrap_iters_5faa(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_e322(
    __first: reverse_iterator_TestInfo_ptr_ptr,
    __last: reverse_iterator_TestInfo_ptr_ptr,
    __result: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
) -> __in_out_result_8f90 {
    __copy_move_unwrap_iters_fcda(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_034a(
    __first: *mut *mut TestEventListener,
    __last: *mut *mut TestEventListener,
    __result: *mut *mut TestEventListener,
) -> __in_out_result_5851 {
    __copy_move_unwrap_iters_f161(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_671b(
    __first: *mut *mut TestInfo,
    __last: *mut *mut TestInfo,
    __result: __wrap_iter_TestInfo_ptr_ptr,
) -> __in_out_result_TestInfo_ptr_ptr_37c9 {
    __copy_move_unwrap_iters_c302(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ba6f(
    __first: *mut *mut TestSuite,
    __last: *mut *mut TestSuite,
    __result: *mut *mut TestSuite,
) -> __in_out_result_30ef {
    __copy_move_unwrap_iters_c783(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_d514(
    __first: *mut Global_Context,
    __last: *mut Global_Context,
    __result: *mut Global_Context,
) -> __in_out_result_5461 {
    __copy_move_unwrap_iters_fc24(__first, __last, __result)
}

#[inline]
pub unsafe fn move__i8_ptr_ptr_i8_ptr_ptr(
    __first: *mut *mut i8,
    __last: *mut *mut i8,
    __result: *mut *mut i8,
) -> *mut *mut i8 {
    __move_f265(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__1974(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __result: insert_iterator_unordered_set_string,
) -> insert_iterator_unordered_set_string {
    __move_40d9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__4951(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __result: insert_iterator_vector_string,
) -> insert_iterator_vector_string {
    __move_8f41(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__8684(
    __first: *mut *mut TestEventListener,
    __last: *mut *mut TestEventListener,
    __result: *mut *mut TestEventListener,
) -> *mut *mut TestEventListener {
    __move_034a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__e7b6(
    __first: *mut *mut TestSuite,
    __last: *mut *mut TestSuite,
    __result: *mut *mut TestSuite,
) -> *mut *mut TestSuite {
    __move_ba6f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__a37a(
    __first: *mut Global_Context,
    __last: *mut Global_Context,
    __result: *mut Global_Context,
) -> *mut Global_Context {
    __move_d514(__first, __last, __result).__out_
}
