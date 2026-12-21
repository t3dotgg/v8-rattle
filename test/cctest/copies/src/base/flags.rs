// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use std::marker::PhantomData;
use crate::src::base::flags::ApiCheckerResultFlags;
use crate::test_::cctest::cctest::ApiCheckerResult;
use rt::{Place as _, Ptr, Text as _};

impl ApiCheckerResultFlags {
    #[inline]
    pub unsafe fn from_flag_api_checker_result(flag: ApiCheckerResult) -> Self {
        Self { mask: flag as u8, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn eq_2(self, flag: ApiCheckerResult) -> bool { self.mask as i32 == flag as i32 }
}
