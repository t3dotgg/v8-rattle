// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::member::MemberBase;
use rt::{Place as _, Ptr, Text as _};

impl MemberBase<CompressedPointer> {
    #[inline(always)]
    pub unsafe fn set_raw_atomic(&self, value: Ptr<rt::c_void>) { self.raw.store_atomic(value); }
}
