// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/sentinel-pointer.h

use crate::include::cppgc::internal::api_constants::kPointerCompressionShift;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::src::debug::interface_types::ConsoleDelegate;
use crate::src::inspector::v8_console::V8Console;

// Special tag type used to denote some sentinel member. The semantics of the
// sentinel is defined by the embedder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SentinelPointer {
    pub _empty: u8,
}

impl SentinelPointer {
    pub const kSentinelValue: isize = (1i32 << kPointerCompressionShift) as isize;

    #[inline]
    pub unsafe fn internal_to_MicrotaskQueue_ptr_const_MicrotaskQueue_const_25_ac1a2(self) -> *const MicrotaskQueue {
        Self::kSentinelValue as usize as *const MicrotaskQueue
    }

    #[inline]
    pub unsafe fn internal_to_MicrotaskQueue_ptr_const_MicrotaskQueue_const_25_8fa6f(
        self,
    ) -> *const crate::src::execution::microtask_queue::MicrotaskQueue {
        Self::kSentinelValue as usize as *const crate::src::execution::microtask_queue::MicrotaskQueue
    }

    #[inline]
    pub unsafe fn to_void_ptr_const_void(self) -> *const rt::c_void {
        Self::kSentinelValue as usize as *const rt::c_void
    }

    #[inline]
    pub unsafe fn internal_to_MicrotaskQueue_ptr_MicrotaskQueue_const_25_5f798(self) -> *mut MicrotaskQueue {
        Self::kSentinelValue as usize as *mut MicrotaskQueue
    }

    #[inline]
    pub unsafe fn to_ConsoleDelegate_ptr_ConsoleDelegate(self) -> *mut ConsoleDelegate {
        Self::kSentinelValue as usize as *mut ConsoleDelegate
    }

    #[inline]
    pub unsafe fn internal_to_MicrotaskQueue_ptr_MicrotaskQueue_const_25_d186d(
        self,
    ) -> *mut crate::src::execution::microtask_queue::MicrotaskQueue {
        Self::kSentinelValue as usize as *mut crate::src::execution::microtask_queue::MicrotaskQueue
    }

    #[inline]
    pub unsafe fn to_V8Console_ptr_V8Console(self) -> *mut V8Console { Self::kSentinelValue as usize as *mut V8Console }

    #[inline]
    pub unsafe fn to_void_ptr_void(self) -> *mut rt::c_void { Self::kSentinelValue as usize as *mut rt::c_void }
}

pub const kSentinelPointer: SentinelPointer = SentinelPointer { _empty: 0 };

pub static kSentinelPointer_: rt::Const<SentinelPointer> = rt::Const::new(kSentinelPointer);
