// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::src::base::flags::Flags;
use crate::test_::cctest::cctest::ApiCheckerResult;

impl Flags<ApiCheckerResult, u8> {
    #[inline]
    pub unsafe fn from_flag_api_checker_result(flag: ApiCheckerResult) -> Self {
        Self { mask: flag as u8, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn eq_3(self, flag: ApiCheckerResult) -> bool { self.mask as i32 == flag as i32 }
}
