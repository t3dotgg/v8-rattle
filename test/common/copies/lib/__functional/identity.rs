// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/identity.h

use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__functional::identity::__identity;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};

impl __identity {
    #[inline]
    pub unsafe fn __Cr_call_Environment_ptr_ref_Environment_ptr_ref_const_29_4567d(
        self,
        __t: *mut *mut Environment,
    ) -> *mut *mut Environment {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_Environment_ptr_ref_Environment_ptr_ref_const_29_ca1a9(
        self,
        __t: *const *mut Environment,
    ) -> *const *mut Environment {
        __t
    }

    #[inline]
    pub unsafe fn call_TestEventListener_ptr_ref(
        self,
        __t: *const *mut TestEventListener,
    ) -> *const *mut TestEventListener {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_TestInfo_ptr_ref_TestInfo_ptr_ref_const_29_2e272(
        self,
        __t: *mut *mut TestInfo,
    ) -> *mut *mut TestInfo {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_TestInfo_ptr_ref_TestInfo_ptr_ref_const_29_ec9bd(
        self,
        __t: *const *mut TestInfo,
    ) -> *const *mut TestInfo {
        __t
    }

    #[inline]
    pub unsafe fn call_TestProperty_ref(self, __t: *mut TestProperty) -> *mut TestProperty { __t }

    #[inline]
    pub unsafe fn call_TestSuite_ptr_ref(self, __t: *const *mut TestSuite) -> *const *mut TestSuite { __t }

    #[inline]
    pub unsafe fn call_Global_Context_ref(self, __t: *mut Global_Context) -> *mut Global_Context { __t }
}
