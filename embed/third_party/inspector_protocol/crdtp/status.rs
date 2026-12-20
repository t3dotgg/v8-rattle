// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/status.cc, third_party/inspector_protocol/crdtp/status.h
// What libv8.so has in another form than third_party/inspector_protocol/crdtp/status.rs, or alone.

use super::*;
use crate::lib::memory::Call_2;

impl<T: Copy> StatusOr<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        default_delete<T>: Call_2<*mut T, (), (), ()>,
    {
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).value);
    }
}

impl<T: Copy> rt::Destroy for StatusOr<unique_ptr<T, default_delete<T>>>
where
    default_delete<T>: Call_2<*mut T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<unique_ptr<T, default_delete<T>>>) {
        StatusOr::<unique_ptr<T, default_delete<T>>>::destroy(this)
    }
}
