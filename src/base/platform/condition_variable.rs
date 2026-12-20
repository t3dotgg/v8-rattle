// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/condition-variable.cc, src/base/platform/condition-variable.h

use crate::imports::{Signal, SignalAll};
use crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::CondVar;
use crate::lib::third_party::abseil_cpp::absl::time::time::Nanoseconds_usize_0;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::TimeDelta;

impl ConditionVariable {
    pub unsafe fn ctor(this: *mut Self) { (*this).native_handle_ = CondVar::new(); }

    pub unsafe fn dtor(this: *mut Self) {}

    pub unsafe fn NotifyOne(this: *mut Self) { Signal(&raw mut (*this).native_handle_); }

    pub unsafe fn NotifyAll(this: *mut Self) { SignalAll(&raw mut (*this).native_handle_); }

    pub unsafe fn Wait(this: *mut Self, mutex: *mut Mutex) {
        CondVar::Wait(&raw mut (*this).native_handle_, &raw mut (*mutex).native_handle_);
    }

    pub unsafe fn WaitFor(this: *mut Self, mutex: *mut Mutex, rel_time: *const TimeDelta) -> bool {
        let time = TimeDelta::InNanoseconds(rel_time) as usize;
        let duration = Nanoseconds_usize_0(time);
        let timed_out =
            CondVar::WaitWithTimeout(&raw mut (*this).native_handle_, &raw mut (*mutex).native_handle_, duration);
        !timed_out
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariable {
    pub native_handle_: CondVar,
}

impl rt::Destroy for ConditionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionVariable) { ConditionVariable::dtor(this) }
}
