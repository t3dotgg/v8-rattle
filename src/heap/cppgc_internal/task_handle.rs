// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/task-handle.h

use crate::lib::memory::{make_shared_with_arg, shared_ptr};

/// A handle that is used for cancelling individual tasks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleThreadedHandle {
    pub is_cancelled: shared_ptr<bool>,
}

impl SingleThreadedHandle {
    #[inline]
    pub unsafe fn new_copy(other: Self) -> Self { Self { is_cancelled: shared_ptr::new_copy(other.is_cancelled) } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        shared_ptr::assign_move(&raw mut (*this).is_cancelled, &raw mut (*other).is_cancelled);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { shared_ptr::destroy(&raw mut (*this).is_cancelled); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonEmptyTag {
    pub _empty: u8,
}

impl SingleThreadedHandle {
    /// Default construction results in empty handle.
    #[inline]
    pub unsafe fn new() -> Self { Self { is_cancelled: <shared_ptr<bool>>::new() } }

    #[inline]
    pub unsafe fn with_non_empty_tag(p1: NonEmptyTag) -> Self { Self { is_cancelled: make_shared_with_arg(false) } }

    #[inline]
    pub unsafe fn cancel(this: *mut Self) {
        // DCHECK(is_cancelled);
        *(*this).is_cancelled.deref() = true;
    }

    #[inline]
    pub unsafe fn cancel_if_non_empty(this: *mut Self) {
        if (*this).is_cancelled.to_bool() {
            *(*this).is_cancelled.deref() = true;
        }
    }

    #[inline]
    // DCHECK(is_cancelled);
    pub unsafe fn is_canceled(self) -> bool { *self.is_cancelled.deref() }

    /// A handle is active if it is non-empty and not cancelled.
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.is_cancelled.get().is_null() && !*self.is_cancelled.get() }
}

impl rt::Destroy for SingleThreadedHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut SingleThreadedHandle) { SingleThreadedHandle::destroy(this) }
}
