// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/locked-queue-inl.h, src/utils/locked-queue.h

use crate::lib::__atomic::atomic::{__atomic_base_usize_0, __atomic_base_usize_1, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::src::base::atomic_utils::{
    base_AtomicValue_Node_ptr_15eca, base_AtomicValue_Node_ptr_162db, base_AtomicValue_Node_ptr_4b605,
    base_AtomicValue_Node_ptr_a3163,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_BaselineBatchCompilerJob, unique_ptr_MaglevCompilationJob};
use crate::src::profiler::cpu_profiler::{CodeEventsContainer, TickSampleEventRecord, code_event_record_type};
use crate::src::utils::allocation::Malloced;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue_bf67_Node {
    pub value: unique_ptr_BaselineBatchCompilerJob,
    pub next: base_AtomicValue_Node_ptr_4b605,
}

impl LockedQueue_bf67_Node {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_BaselineBatchCompilerJob::dtor(&raw mut (*this).value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue_unique_ptr_MaglevCompilationJob_Node {
    pub value: unique_ptr_MaglevCompilationJob,
    pub next: base_AtomicValue_Node_ptr_162db,
}

impl LockedQueue_unique_ptr_MaglevCompilationJob_Node {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_MaglevCompilationJob::dtor(&raw mut (*this).value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue_CodeEventsContainer_Node {
    pub value: CodeEventsContainer,
    pub next: base_AtomicValue_Node_ptr_15eca,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue_TickSampleEventRecord_Node {
    pub value: TickSampleEventRecord,
    pub next: base_AtomicValue_Node_ptr_a3163,
}

impl LockedQueue_bf67_Node {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value: unique_ptr_BaselineBatchCompilerJob::new_065c(),
            next: base_AtomicValue_Node_ptr_4b605::new(std::ptr::null_mut::<Self>()),
        }
    }
}

impl LockedQueue_unique_ptr_MaglevCompilationJob_Node {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value: unique_ptr_MaglevCompilationJob::new_3f77(),
            next: base_AtomicValue_Node_ptr_162db::new(std::ptr::null_mut::<Self>()),
        }
    }
}

impl LockedQueue_CodeEventsContainer_Node {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { value: rt::room!(CodeEventsContainer), next: rt::room!(base_AtomicValue_Node_ptr_15eca) };
        CodeEventsContainer::ctor(&raw mut this.value, code_event_record_type::kNoEvent);
        this.next = base_AtomicValue_Node_ptr_15eca::new(std::ptr::null_mut::<Self>());
        this
    }
}

impl LockedQueue_TickSampleEventRecord_Node {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TickSampleEventRecord::ctor(&raw mut (*this).value);
        (*this).next = base_AtomicValue_Node_ptr_a3163::new(std::ptr::null_mut::<Self>());
    }
}

impl LockedQueue_bf67 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).head_mutex_);
        Mutex::ctor(&raw mut (*this).tail_mutex_);
        (*this).size_ = atomic_usize::new();
        (*this).head_ = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_bf67_Node>()) as *mut LockedQueue_bf67_Node,
            LockedQueue_bf67_Node::new(),
        );
        rt::check!(!(*this).head_.is_null(), V8_Fatal, c"(head_) != nullptr");
        (*this).tail_ = (*this).head_;
        atomic_usize::op_assign(&raw mut (*this).size_, 0);
    }
}

impl LockedQueue_unique_ptr_MaglevCompilationJob {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).head_mutex_);
        Mutex::ctor(&raw mut (*this).tail_mutex_);
        (*this).size_ = atomic_usize::new();
        (*this).head_ = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_unique_ptr_MaglevCompilationJob_Node>())
                as *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node,
            LockedQueue_unique_ptr_MaglevCompilationJob_Node::new(),
        );
        rt::check!(!(*this).head_.is_null(), V8_Fatal, c"(head_) != nullptr");
        (*this).tail_ = (*this).head_;
        atomic_usize::op_assign(&raw mut (*this).size_, 0);
    }
}

impl LockedQueue_CodeEventsContainer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).head_mutex_);
        Mutex::ctor(&raw mut (*this).tail_mutex_);
        (*this).size_ = atomic_usize::new();
        (*this).head_ = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_CodeEventsContainer_Node>())
                as *mut LockedQueue_CodeEventsContainer_Node,
            LockedQueue_CodeEventsContainer_Node::new(),
        );
        rt::check!(!(*this).head_.is_null(), V8_Fatal, c"(head_) != nullptr");
        (*this).tail_ = (*this).head_;
        atomic_usize::op_assign(&raw mut (*this).size_, 0);
    }
}

impl LockedQueue_TickSampleEventRecord {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).head_mutex_);
        Mutex::ctor(&raw mut (*this).tail_mutex_);
        (*this).size_ = atomic_usize::new();
        let p_1 = Malloced::op_new(size_of::<LockedQueue_TickSampleEventRecord_Node>())
            as *mut LockedQueue_TickSampleEventRecord_Node;
        LockedQueue_TickSampleEventRecord_Node::ctor(p_1);
        (*this).head_ = p_1;
        rt::check!(!(*this).head_.is_null(), V8_Fatal, c"(head_) != nullptr");
        (*this).tail_ = (*this).head_;
        atomic_usize::op_assign(&raw mut (*this).size_, 0);
    }
}

impl LockedQueue_bf67 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: *mut LockedQueue_bf67_Node = std::ptr::null_mut::<LockedQueue_bf67_Node>();
        let mut cur_node = (*this).head_;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node = base_AtomicValue_Node_ptr_4b605::Value(&raw const (*cur_node).next);
            if !old_node.is_null() {
                LockedQueue_bf67_Node::dtor(old_node);
                Malloced::op_delete(old_node as *mut rt::c_void);
            }
        }
        Mutex::dtor(&raw mut (*this).tail_mutex_);
        Mutex::dtor(&raw mut (*this).head_mutex_);
    }
}

impl LockedQueue_unique_ptr_MaglevCompilationJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node =
            std::ptr::null_mut::<LockedQueue_unique_ptr_MaglevCompilationJob_Node>();
        let mut cur_node = (*this).head_;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node = base_AtomicValue_Node_ptr_162db::Value(&raw const (*cur_node).next);
            if !old_node.is_null() {
                LockedQueue_unique_ptr_MaglevCompilationJob_Node::dtor(old_node);
                Malloced::op_delete(old_node as *mut rt::c_void);
            }
        }
        Mutex::dtor(&raw mut (*this).tail_mutex_);
        Mutex::dtor(&raw mut (*this).head_mutex_);
    }
}

impl LockedQueue_CodeEventsContainer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: *mut LockedQueue_CodeEventsContainer_Node =
            std::ptr::null_mut::<LockedQueue_CodeEventsContainer_Node>();
        let mut cur_node = (*this).head_;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node = base_AtomicValue_Node_ptr_15eca::Value(&raw const (*cur_node).next);
            if !old_node.is_null() {
                Malloced::op_delete(old_node as *mut rt::c_void);
            }
        }
        Mutex::dtor(&raw mut (*this).tail_mutex_);
        Mutex::dtor(&raw mut (*this).head_mutex_);
    }
}

impl LockedQueue_TickSampleEventRecord {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: *mut LockedQueue_TickSampleEventRecord_Node =
            std::ptr::null_mut::<LockedQueue_TickSampleEventRecord_Node>();
        let mut cur_node = (*this).head_;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node = base_AtomicValue_Node_ptr_a3163::Value(&raw const (*cur_node).next);
            if !old_node.is_null() {
                Malloced::op_delete(old_node as *mut rt::c_void);
            }
        }
        Mutex::dtor(&raw mut (*this).tail_mutex_);
        Mutex::dtor(&raw mut (*this).head_mutex_);
    }
}

impl LockedQueue_bf67 {
    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, mut record: unique_ptr_BaselineBatchCompilerJob) {
        let _record = rt::guard(&raw mut record);
        let n: *mut LockedQueue_bf67_Node = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_bf67_Node>()) as *mut LockedQueue_bf67_Node,
            LockedQueue_bf67_Node::new(),
        );
        rt::check!(!n.is_null(), V8_Fatal, c"(n) != nullptr");
        unique_ptr_BaselineBatchCompilerJob::op_assign(&raw mut (*n).value, &raw mut record);
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).tail_mutex_));
            __atomic_base_usize_1::op_post_inc(&raw mut (*this).size_.base, 0);
            base_AtomicValue_Node_ptr_4b605::SetValue(&raw mut (*(*this).tail_).next, n);
            (*this).tail_ = n;
        }
    }
}

impl LockedQueue_unique_ptr_MaglevCompilationJob {
    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, mut record: unique_ptr_MaglevCompilationJob) {
        let _record = rt::guard(&raw mut record);
        let n: *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_unique_ptr_MaglevCompilationJob_Node>())
                as *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node,
            LockedQueue_unique_ptr_MaglevCompilationJob_Node::new(),
        );
        rt::check!(!n.is_null(), V8_Fatal, c"(n) != nullptr");
        unique_ptr_MaglevCompilationJob::op_assign(&raw mut (*n).value, &raw mut record);
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).tail_mutex_));
            __atomic_base_usize_1::op_post_inc(&raw mut (*this).size_.base, 0);
            base_AtomicValue_Node_ptr_162db::SetValue(&raw mut (*(*this).tail_).next, n);
            (*this).tail_ = n;
        }
    }
}

impl LockedQueue_CodeEventsContainer {
    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, record: CodeEventsContainer) {
        let n: *mut LockedQueue_CodeEventsContainer_Node = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_CodeEventsContainer_Node>())
                as *mut LockedQueue_CodeEventsContainer_Node,
            LockedQueue_CodeEventsContainer_Node::new(),
        );
        rt::check!(!n.is_null(), V8_Fatal, c"(n) != nullptr");
        (*n).value = record;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).tail_mutex_));
            __atomic_base_usize_1::op_post_inc(&raw mut (*this).size_.base, 0);
            base_AtomicValue_Node_ptr_15eca::SetValue(&raw mut (*(*this).tail_).next, n);
            (*this).tail_ = n;
        }
    }
}

impl LockedQueue_TickSampleEventRecord {
    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, record: TickSampleEventRecord) {
        let n: *mut LockedQueue_TickSampleEventRecord_Node =
            Malloced::op_new(size_of::<LockedQueue_TickSampleEventRecord_Node>())
                as *mut LockedQueue_TickSampleEventRecord_Node;
        LockedQueue_TickSampleEventRecord_Node::ctor(n);
        rt::check!(!n.is_null(), V8_Fatal, c"(n) != nullptr");
        (*n).value = record;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).tail_mutex_));
            __atomic_base_usize_1::op_post_inc(&raw mut (*this).size_.base, 0);
            base_AtomicValue_Node_ptr_a3163::SetValue(&raw mut (*(*this).tail_).next, n);
            (*this).tail_ = n;
        }
    }
}

impl LockedQueue_bf67 {
    #[inline]
    pub unsafe fn Dequeue(this: *mut Self, record: *mut unique_ptr_BaselineBatchCompilerJob) -> bool {
        let mut old_head: *mut LockedQueue_bf67_Node = std::ptr::null_mut::<LockedQueue_bf67_Node>();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).head_mutex_));
            old_head = (*this).head_;
            let next_node = base_AtomicValue_Node_ptr_4b605::Value(&raw const (*(*this).head_).next);
            if next_node.is_null() {
                return false;
            }
            unique_ptr_BaselineBatchCompilerJob::op_assign(record, &raw mut (*next_node).value);
            (*this).head_ = next_node;
            let old_size = __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_seq_cst);
        }
        if !old_head.is_null() {
            LockedQueue_bf67_Node::dtor(old_head);
            Malloced::op_delete(old_head as *mut rt::c_void);
        }
        true
    }
}

impl LockedQueue_unique_ptr_MaglevCompilationJob {
    #[inline]
    pub unsafe fn Dequeue(this: *mut Self, record: *mut unique_ptr_MaglevCompilationJob) -> bool {
        let mut old_head: *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node =
            std::ptr::null_mut::<LockedQueue_unique_ptr_MaglevCompilationJob_Node>();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).head_mutex_));
            old_head = (*this).head_;
            let next_node = base_AtomicValue_Node_ptr_162db::Value(&raw const (*(*this).head_).next);
            if next_node.is_null() {
                return false;
            }
            unique_ptr_MaglevCompilationJob::op_assign(record, &raw mut (*next_node).value);
            (*this).head_ = next_node;
            let old_size = __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_seq_cst);
        }
        if !old_head.is_null() {
            LockedQueue_unique_ptr_MaglevCompilationJob_Node::dtor(old_head);
            Malloced::op_delete(old_head as *mut rt::c_void);
        }
        true
    }
}

impl LockedQueue_CodeEventsContainer {
    #[inline]
    pub unsafe fn Dequeue(this: *mut Self, record: *mut CodeEventsContainer) -> bool {
        let mut old_head: *mut LockedQueue_CodeEventsContainer_Node =
            std::ptr::null_mut::<LockedQueue_CodeEventsContainer_Node>();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).head_mutex_));
            old_head = (*this).head_;
            let next_node = base_AtomicValue_Node_ptr_15eca::Value(&raw const (*(*this).head_).next);
            if next_node.is_null() {
                return false;
            }
            *record = (*next_node).value;
            (*this).head_ = next_node;
            let old_size = __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_seq_cst);
        }
        if !old_head.is_null() {
            Malloced::op_delete(old_head as *mut rt::c_void);
        }
        true
    }
}

impl LockedQueue_TickSampleEventRecord {
    #[inline]
    pub unsafe fn Dequeue(this: *mut Self, record: *mut TickSampleEventRecord) -> bool {
        let mut old_head: *mut LockedQueue_TickSampleEventRecord_Node =
            std::ptr::null_mut::<LockedQueue_TickSampleEventRecord_Node>();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).head_mutex_));
            old_head = (*this).head_;
            let next_node = base_AtomicValue_Node_ptr_a3163::Value(&raw const (*(*this).head_).next);
            if next_node.is_null() {
                return false;
            }
            *record = (*next_node).value;
            (*this).head_ = next_node;
            let old_size = __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_seq_cst);
        }
        if !old_head.is_null() {
            Malloced::op_delete(old_head as *mut rt::c_void);
        }
        true
    }
}

impl LockedQueue_bf67 {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).head_mutex_));
        base_AtomicValue_Node_ptr_4b605::Value(&raw const (*(*this).head_).next).is_null()
    }
}

impl LockedQueue_unique_ptr_MaglevCompilationJob {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).head_mutex_));
        base_AtomicValue_Node_ptr_162db::Value(&raw const (*(*this).head_).next).is_null()
    }
}

impl LockedQueue_TickSampleEventRecord {
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).head_mutex_));
        base_AtomicValue_Node_ptr_a3163::Value(&raw const (*(*this).head_).next).is_null()
    }

    #[inline]
    pub unsafe fn Peek(this: *const Self, record: *mut TickSampleEventRecord) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).head_mutex_));
        let next_node = base_AtomicValue_Node_ptr_a3163::Value(&raw const (*(*this).head_).next);
        if next_node.is_null() {
            return false;
        }
        *record = (*next_node).value;
        true
    }
}

impl LockedQueue_bf67 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __atomic_base_usize_0::to_usize(&raw const (*this).size_.base.base)
    }
}

impl LockedQueue_unique_ptr_MaglevCompilationJob {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __atomic_base_usize_0::to_usize(&raw const (*this).size_.base.base)
    }
}

// Simple lock-based unbounded size queue (multi producer; multi consumer) based
// on "Simple, Fast, and Practical Non-Blocking and Blocking Concurrent Queue
// Algorithms" by M. Scott and M. Michael.
// See:
// https://www.cs.rochester.edu/research/synchronization/pseudocode/queues.html
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue_bf67 {
    pub head_mutex_: Mutex,
    pub tail_mutex_: Mutex,
    pub head_: *mut LockedQueue_bf67_Node,
    pub tail_: *mut LockedQueue_bf67_Node,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue_unique_ptr_MaglevCompilationJob {
    pub head_mutex_: Mutex,
    pub tail_mutex_: Mutex,
    pub head_: *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node,
    pub tail_: *mut LockedQueue_unique_ptr_MaglevCompilationJob_Node,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue_CodeEventsContainer {
    pub head_mutex_: Mutex,
    pub tail_mutex_: Mutex,
    pub head_: *mut LockedQueue_CodeEventsContainer_Node,
    pub tail_: *mut LockedQueue_CodeEventsContainer_Node,
    pub size_: atomic_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue_TickSampleEventRecord {
    pub head_mutex_: Mutex,
    pub tail_mutex_: Mutex,
    pub head_: *mut LockedQueue_TickSampleEventRecord_Node,
    pub tail_: *mut LockedQueue_TickSampleEventRecord_Node,
    pub size_: atomic_usize,
}
