// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/reference_wrapper.h

use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reference_wrapper_Provider {
    pub __f_: *mut Provider,
}

impl reference_wrapper_Provider {
    #[inline]
    pub unsafe fn new_Provider_ref_void_0(__u: *mut Provider) -> Self {
        let f = __u;
        Self { __f_: f }
    }

    /// access
    #[inline]
    pub unsafe fn to_Provider_ref(self) -> *mut Provider { self.__f_ }
}

#[inline]
pub unsafe fn ref__Provider(__t: *mut Provider) -> reference_wrapper_Provider {
    reference_wrapper_Provider::new_Provider_ref_void_0(__t)
}
