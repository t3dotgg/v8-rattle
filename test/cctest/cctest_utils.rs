// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/cctest-utils.h

use rt::{Place as _, Ptr, Text as _};

#[inline]
#[cfg_attr(sanitizer, sanitize(address = "off"))]
pub unsafe fn get_stack_pointer() -> usize {
    // MSAN doesn't seem to treat initializing stores in inline assembly as such,
    // so we initialize this value here.
    let mut sp_addr: usize = 0;
    sp_addr = rt::stack_pointer();
    sp_addr
}
