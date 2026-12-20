// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::member::MemberBase_CompressedPointer;

impl MemberBase_CompressedPointer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { raw_: CompressedPointer::new() } }

    #[inline(always)]
    pub unsafe fn GetRawSlot(this: *const Self) -> *mut *const rt::c_void { this as *mut *const rt::c_void }

    #[inline(always)]
    pub unsafe fn SetRawAtomic(this: *mut Self, value: *const rt::c_void) {
        CompressedPointer::StoreAtomic(&raw mut (*this).raw_, value);
    }
}
