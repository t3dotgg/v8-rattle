// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/sentinel-pointer.h

use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::src::d8::d8_console::D8Console;

impl SentinelPointer {
    #[inline]
    pub unsafe fn to_d8_console_ptr(self) -> *const D8Console { Self::SENTINEL_VALUE as usize as *const D8Console }
}
