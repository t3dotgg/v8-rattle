// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/cross-thread-persistent.h

use crate::include::cppgc::internal::persistent_node::PersistentNode;
use crate::include::cppgc::persistent::PersistentBase;
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release};
use crate::src::copies::lib::__atomic::atomic::__atomic_base_PersistentNode_ptr_0;

// Wrapper around PersistentBase that allows accessing poisoned memory when
// using ASAN. This is needed as the GC of the heap that owns the value
// of a CTP, may clear it (heap termination, weakness) while the object
// holding the CTP may be poisoned as itself may be deemed dead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentBase {
    pub base: PersistentBase,
}

impl CrossThreadPersistentBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: PersistentBase::new() } }

    #[inline]
    pub unsafe fn new_void_ptr(raw: *const rt::c_void) -> Self { Self { base: PersistentBase::new_void_ptr(raw) } }

    #[inline]
    pub unsafe fn GetValueFromGC(this: *const Self) -> *const rt::c_void {
        (*(&raw const (*this).base as *mut PersistentBase)).raw_
    }

    #[inline]
    pub unsafe fn GetNodeFromGC(this: *const Self) -> *mut PersistentNode {
        (*(&raw const (*this).base as *mut PersistentBase)).node_
    }

    #[inline]
    pub unsafe fn ClearFromGC(this: *const Self) {
        (*(&raw const (*this).base as *mut PersistentBase)).raw_ = std::ptr::null::<rt::c_void>();
        Self::SetNodeSafe(this, std::ptr::null_mut::<PersistentNode>());
    }

    // GetNodeSafe() can be used for a thread-safe IsValid() check in a
    // double-checked locking pattern. See ~BasicCrossThreadPersistent.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn GetNodeSafe(this: *const Self) -> *mut PersistentNode {
        __atomic_base_PersistentNode_ptr_0::load(
            &raw mut (*(&raw const (*this).base as *mut PersistentBase)).node_
                as *const __atomic_base_PersistentNode_ptr_0,
            memory_order_acquire,
        )
    }

    #[inline]
    pub unsafe fn SetNodeSafe(this: *const Self, value: *mut PersistentNode) {
        // Non-ASAN builds can use atomics. This also covers MSVC which does not
        // have the __atomic_store intrinsic.
        __atomic_base_PersistentNode_ptr_0::store(
            &raw mut (*(&raw const (*this).base as *mut PersistentBase)).node_
                as *mut __atomic_base_PersistentNode_ptr_0,
            value,
            memory_order_release,
        );
    }
}
