// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/once.h
// What libv8.so has in another form than src/copies/base/once.rs, or alone.

use super::*;

#[inline]
pub unsafe fn call_once_u8(once: *mut atomic<u8, AtomicBaseTrue<u8>>, init_func: Option<unsafe extern "C" fn()>) {
    if __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::load(&raw const (*once).base.base, MEMORY_ORDER_ACQUIRE)
        != ONCE_STATE_DONE
    {
        {
            rt::temp!(t, function_6);
            function_6::construct::<CallOnceClosure>(t.p(), CallOnceClosure { init_func });
            call_once_impl(once, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnceClosure {
    pub init_func: Option<unsafe extern "C" fn()>,
}
