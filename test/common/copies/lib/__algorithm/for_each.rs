// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/for_each.h

use crate::lib::__functional::identity::__identity;
use crate::test_::common::copies::lib::__iterator::reverse_iterator::{
    op_ne_efcd, reverse_iterator___wrap_iter_Environment_ptr_ptr,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Environment_ptr_ptr, __wrap_iter_const_TestEventListener_ptr_ptr,
    __wrap_iter_const_TestInfo_ptr_ptr, __wrap_iter_const_TestSuite_ptr_ptr,
    op_eq___wrap_iter_const_Environment_ptr_ptr_ref, op_eq___wrap_iter_const_TestEventListener_ptr_ptr_ref,
    op_eq___wrap_iter_const_TestInfo_ptr_ptr_ref, op_eq___wrap_iter_const_TestSuite_ptr_ptr_ref,
};
use crate::test_::common::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_TestInfo_ptr_ref___identity_ref_TestInfo_ptr_ref_88_10396,
    __Cr___invoke_fn_ref_Environment_ptr_ref_fn_ref_Environment_ptr_ref_88_367ef,
    __Cr___invoke_fn_ref_Environment_ptr_ref_fn_ref_Environment_ptr_ref_88_652c9, __invoke___identity_ref_5184,
    __invoke___identity_ref_6eed, __invoke___identity_ref_TestSuite_ptr_ref, __invoke___identity_ref_c662,
    __invoke_fn_ref_TestEventListener_ptr_ref, __invoke_fn_ref_TestInfo_ptr_ref, __invoke_fn_ref_TestSuite_ptr_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestSuite,
};

#[inline]
pub unsafe fn __for_each_bc53(
    mut __first: __wrap_iter_const_Environment_ptr_ptr,
    __last: __wrap_iter_const_Environment_ptr_ptr,
    __func: *mut Option<unsafe fn(*mut Environment)>,
    __proj: *mut __identity,
) -> __wrap_iter_const_Environment_ptr_ptr {
    while !op_eq___wrap_iter_const_Environment_ptr_ptr_ref(__first, __last) {
        __Cr___invoke_fn_ref_Environment_ptr_ref_fn_ref_Environment_ptr_ref_88_367ef(
            *__func,
            *__invoke___identity_ref_c662(*__proj, __first.op_deref()),
        );
        __wrap_iter_const_Environment_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_fd00(
    mut __first: __wrap_iter_const_TestEventListener_ptr_ptr,
    __last: __wrap_iter_const_TestEventListener_ptr_ptr,
    __func: *mut Option<unsafe fn(*mut TestEventListener)>,
    __proj: *mut __identity,
) -> __wrap_iter_const_TestEventListener_ptr_ptr {
    while !op_eq___wrap_iter_const_TestEventListener_ptr_ptr_ref(__first, __last) {
        __invoke_fn_ref_TestEventListener_ptr_ref(*__func, *__invoke___identity_ref_5184(*__proj, __first.op_deref()));
        __wrap_iter_const_TestEventListener_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_6d91(
    mut __first: __wrap_iter_const_TestInfo_ptr_ptr,
    __last: __wrap_iter_const_TestInfo_ptr_ptr,
    __func: *mut Option<unsafe fn(*mut TestInfo)>,
    __proj: *mut __identity,
) -> __wrap_iter_const_TestInfo_ptr_ptr {
    while !op_eq___wrap_iter_const_TestInfo_ptr_ptr_ref(__first, __last) {
        __invoke_fn_ref_TestInfo_ptr_ref(
            *__func,
            *__Cr___invoke___identity_ref_TestInfo_ptr_ref___identity_ref_TestInfo_ptr_ref_88_10396(
                *__proj,
                __first.op_deref(),
            ),
        );
        __wrap_iter_const_TestInfo_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_12da(
    mut __first: __wrap_iter_const_TestSuite_ptr_ptr,
    __last: __wrap_iter_const_TestSuite_ptr_ptr,
    __func: *mut Option<unsafe fn(*mut TestSuite)>,
    __proj: *mut __identity,
) -> __wrap_iter_const_TestSuite_ptr_ptr {
    while !op_eq___wrap_iter_const_TestSuite_ptr_ptr_ref(__first, __last) {
        __invoke_fn_ref_TestSuite_ptr_ref(
            *__func,
            *__invoke___identity_ref_TestSuite_ptr_ref(*__proj, __first.op_deref()),
        );
        __wrap_iter_const_TestSuite_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_e204(
    mut __first: reverse_iterator___wrap_iter_Environment_ptr_ptr,
    __last: reverse_iterator___wrap_iter_Environment_ptr_ptr,
    __func: *mut Option<unsafe fn(*mut Environment)>,
    __proj: *mut __identity,
) -> reverse_iterator___wrap_iter_Environment_ptr_ptr {
    while op_ne_efcd(__first, __last) {
        __Cr___invoke_fn_ref_Environment_ptr_ref_fn_ref_Environment_ptr_ref_88_652c9(
            *__func,
            *__invoke___identity_ref_6eed(*__proj, __first.op_deref()),
        );
        reverse_iterator___wrap_iter_Environment_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn for_each_2022(
    __first: __wrap_iter_const_Environment_ptr_ptr,
    __last: __wrap_iter_const_Environment_ptr_ptr,
    mut __f: Option<unsafe fn(*mut Environment)>,
) -> Option<unsafe fn(*mut Environment)> {
    let mut proj = rt::room!(__identity);
    __for_each_bc53(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each_4b6a(
    __first: __wrap_iter_const_TestEventListener_ptr_ptr,
    __last: __wrap_iter_const_TestEventListener_ptr_ptr,
    mut __f: Option<unsafe fn(*mut TestEventListener)>,
) -> Option<unsafe fn(*mut TestEventListener)> {
    let mut proj = rt::room!(__identity);
    __for_each_fd00(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each_23b2(
    __first: __wrap_iter_const_TestInfo_ptr_ptr,
    __last: __wrap_iter_const_TestInfo_ptr_ptr,
    mut __f: Option<unsafe fn(*mut TestInfo)>,
) -> Option<unsafe fn(*mut TestInfo)> {
    let mut proj = rt::room!(__identity);
    __for_each_6d91(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each_9fad(
    __first: __wrap_iter_const_TestSuite_ptr_ptr,
    __last: __wrap_iter_const_TestSuite_ptr_ptr,
    mut __f: Option<unsafe fn(*mut TestSuite)>,
) -> Option<unsafe fn(*mut TestSuite)> {
    let mut proj = rt::room!(__identity);
    __for_each_12da(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each_0944(
    __first: reverse_iterator___wrap_iter_Environment_ptr_ptr,
    __last: reverse_iterator___wrap_iter_Environment_ptr_ptr,
    mut __f: Option<unsafe fn(*mut Environment)>,
) -> Option<unsafe fn(*mut Environment)> {
    let mut proj = rt::room!(__identity);
    __for_each_e204(__first, __last, &raw mut __f, &raw mut proj);
    __f
}
