// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/simulator.h

use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::GeneratedCode;
use rt::{Place as _, Ptr, Text as _};

impl GeneratedCode<unsafe fn() -> i32> {
    #[inline]
    pub unsafe fn from_address_i32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_i32(this: *mut Self) -> i32 {
        rt::call_machine_code::<i32, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}
