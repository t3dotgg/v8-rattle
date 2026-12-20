// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/queue
// What libv8.so has in another form than lib/queue.rs, or alone.

use super::*;
use crate::lib::utility::PairFn_3;

pub type QueueFn = queue<
    PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    deque<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

impl QueueIdleTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        deque::<unique_ptr<IdleTask, default_delete<IdleTask>>>::destroy_idle_task(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) {
        deque::<unique_ptr<IdleTask, default_delete<IdleTask>>>::pop_front_idle_task(&raw mut (*this).c);
    }
}

impl QueueTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        deque::<unique_ptr<Task, default_delete<Task>>>::destroy_task(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) {
        deque::<unique_ptr<Task, default_delete<Task>>>::pop_front_task(&raw mut (*this).c);
    }
}

impl QueueDelayedEventBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        deque::<unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>::destroy_2::<64, 64>(
            &raw mut (*this).c,
        );
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) {
        deque::<unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>::pop_front_2::<64>(&raw mut (*this).c);
    }
}
