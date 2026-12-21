// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/once.cc, src/base/once.h
// What libv8.so has in another form than src/base/once.rs, or alone.

use super::*;

#[inline]
pub unsafe fn call_once_void(
    once: Ptr<atomic<u8, __atomic_base<u8>>>,
    init_func: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    args: Ptr<rt::c_void>,
) {
    if once.load(MEMORY_ORDER_ACQUIRE) != ONCE_STATE_DONE {
        rt::object!(
            function_6,
            t = function_6::construct::<CallOnceClosureVoid>(CallOnceClosureVoid { init_func, args })
        );
        call_once_impl(once, t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnceClosureVoid {
    pub init_func: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    pub args: Ptr<rt::c_void>,
}

impl CallOnceClosureVoid {
    #[inline]
    pub unsafe fn call(&self) { rt::known(self.init_func)(self.args.raw()); }
}
