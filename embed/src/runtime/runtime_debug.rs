// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-debug.cc
// What libv8.so has in another form than src/runtime/runtime_debug.rs, or alone.

use super::*;

#[inline(always)]
pub unsafe fn runtime_schedule_break_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    isolate.request_interrupt(RuntimeScheduleBreakImplClosure { _empty: 0 }.to_fn(), Ptr::null());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeScheduleBreakImplClosure {
    pub _empty: u8,
}

impl RuntimeScheduleBreakImplClosure {
    #[inline]
    pub unsafe fn __invoke(isolate: Ptr<v8_isolate::Isolate>, p2: Ptr<rt::c_void>) {
        rt::zeroed!(Self).call(isolate, p2);
    }

    pub unsafe extern "C" fn __invoke_c(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(&self, isolate: Ptr<v8_isolate::Isolate>, p2: Ptr<rt::c_void>) {
        break_right_now(isolate, BreakReasons { bits: 128, _of: PhantomData });
    }
}
