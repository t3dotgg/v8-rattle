// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/once.cc, src/base/once.h
// What libv8.so has in another form than src/base/once.rs, or alone.

use super::*;

#[inline]
pub unsafe fn call_once_void(
    once: *mut atomic<u8, AtomicBaseTrue<u8>>,
    init_func: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    args: *mut rt::c_void,
) {
    if __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::load(&raw const (*once).base.base, MEMORY_ORDER_ACQUIRE)
        != ONCE_STATE_DONE
    {
        {
            rt::temp!(t, function_6);
            function_6::construct::<CallOnceClosureVoid>(t.p(), CallOnceClosureVoid { init_func, args });
            call_once_impl(once, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnceClosureVoid {
    pub init_func: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    pub args: *mut rt::c_void,
}

impl CallOnceClosureVoid {
    #[inline]
    pub unsafe fn call(this: *const Self) { rt::known((*this).init_func)((*this).args); }
}

rt::forward!(CallOnceClosureVoid as Call_2: call(this: *const Self) = Self::call);
