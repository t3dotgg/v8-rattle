// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::member::MemberBase;

impl MemberBase<CompressedPointer> {
    #[inline(always)]
    pub unsafe fn internal_new_7edf9() -> Self { Self { raw_: CompressedPointer::new() } }

    #[inline(always)]
    pub unsafe fn internal_SetRawAtomic_void_ptr_b31e3(this: *mut Self, value: *const rt::c_void) {
        CompressedPointer::StoreAtomic(&raw mut (*this).raw_, value);
    }
}
