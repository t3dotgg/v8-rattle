// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/task-handle.h

use crate::lib::__memory::shared_ptr::{make_shared_bool_bool_0, shared_ptr_bool};

// A handle that is used for cancelling individual tasks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleThreadedHandle {
    pub is_cancelled_: shared_ptr_bool,
}

impl rt::Destroy for SingleThreadedHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut SingleThreadedHandle) { SingleThreadedHandle::dtor(this) }
}

impl SingleThreadedHandle {
    #[inline]
    pub unsafe fn new_SingleThreadedHandle_ref(p1: Self) -> Self {
        Self { is_cancelled_: shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_b1fe3(p1.is_cancelled_) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        shared_ptr_bool::op_assign(&raw mut (*this).is_cancelled_, &raw mut (*p1).is_cancelled_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_bool::dtor(&raw mut (*this).is_cancelled_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SingleThreadedHandle_NonEmptyTag {
    pub _empty: u8,
}

impl SingleThreadedHandle {
    // Default construction results in empty handle.
    #[inline]
    pub unsafe fn new() -> Self { Self { is_cancelled_: shared_ptr_bool::new() } }

    #[inline]
    pub unsafe fn new_NonEmptyTag(p1: SingleThreadedHandle_NonEmptyTag) -> Self {
        Self { is_cancelled_: make_shared_bool_bool_0(&mut false) }
    }

    #[inline]
    pub unsafe fn Cancel(this: *mut Self) { *(*this).is_cancelled_.op_deref() = true; }

    #[inline]
    pub unsafe fn CancelIfNonEmpty(this: *mut Self) {
        if (*this).is_cancelled_.to_bool() {
            *(*this).is_cancelled_.op_deref() = true;
        }
    }

    #[inline]
    pub unsafe fn IsCanceled(self) -> bool { *self.is_cancelled_.op_deref() }

    // A handle is active if it is non-empty and not cancelled.
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.is_cancelled_.get().is_null() && !*self.is_cancelled_.get() }
}
