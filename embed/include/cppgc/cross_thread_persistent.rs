// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/cross-thread-persistent.h
// What libv8.so has in another form than include/cppgc/cross_thread_persistent.rs, or alone.

use super::*;
use crate::include::cppgc::visitor;
use crate::include::cppgc::visitor::RootVisitor;

impl<T: Copy, WeaknessPolicy: Copy> BasicCrossThreadPersistent<T, WeaknessPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void)
    where
        RootVisitor: Trace<T, WeaknessPolicy>,
    {
        <RootVisitor as Trace<T, WeaknessPolicy>>::trace(root_visitor, ptr as *const Self);
    }
}

pub trait Trace<T, U>: Sized {
    unsafe fn trace(this: *mut RootVisitor, p: *const BasicCrossThreadPersistent<T, U>);
}

impl<T: Copy> visitor::ClearFromGc for BasicCrossThreadPersistent<T, WeakCrossThreadPersistentPolicy> {
    #[inline(always)]
    unsafe fn clear_from_gc(this: *const Self) {
        BasicCrossThreadPersistent::<T, WeakCrossThreadPersistentPolicy>::clear_from_gc(this)
    }
}
