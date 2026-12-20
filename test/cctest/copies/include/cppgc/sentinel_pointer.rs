// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/sentinel-pointer.h

use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::test_::cctest::test_api::TestGarbagedCollectedData;

impl SentinelPointer {
    #[inline]
    pub unsafe fn to_TestGarbagedCollectedData_ptr_const_TestGarbagedCollectedData(
        self,
    ) -> *const TestGarbagedCollectedData {
        Self::kSentinelValue as usize as *const TestGarbagedCollectedData
    }
}
