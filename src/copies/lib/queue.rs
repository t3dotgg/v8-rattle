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

use crate::lib::algorithm::{pop_heap, push_heap};
use crate::lib::deque::{DequeRecyclingZoneAllocator, deque};
use crate::lib::memory::allocator;
use crate::lib::queue::{
    PriorityQueueBigUnit, PriorityQueueDelayedEntry, PriorityQueueInliningTree, PriorityQueueNonblockingPriorityUnit,
    QueueDelayedEventBase, QueueDeserializationUnit, QueueIdleTask, QueuePendingAssessment, priority_queue, queue,
};
use crate::lib::utility::{pair, swap_mut_2};
use crate::lib::vector::{swap, vector};
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
use crate::src::compiler::node::Node;
use crate::src::copies::lib::algorithm;
use crate::src::copies::lib::algorithm::make_heap;
use crate::src::libplatform::default_foreground_task_runner::DelayedEntry;
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
use crate::src::maglev::maglev_graph_builder::MaglevCallSiteInfo;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::zone::zone_containers::{NodeDeque, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

impl QueueDeserializationUnit {
    #[inline]
    pub unsafe fn size(&self) -> usize { self.c.size() }

    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>>,
    ) -> Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>> {
        self.c.emplace_back_deserialization_unit(__args)
    }
}

impl QueuePendingAssessment {
    #[inline]
    pub unsafe fn front(&self) -> Ptr<pair<Ptr<PendingAssessment>, i32>> { self.c.front::<32>() }

    #[inline]
    pub unsafe fn push(&self, __v: Ptr<pair<Ptr<PendingAssessment>, i32>>) { self.c.push_back::<32>(__v); }

    #[inline]
    pub unsafe fn pop(&self) { self.c.pop_front::<32>(); }
}

impl queue<Ptr<Node>, NodeDeque> {
    #[inline]
    pub unsafe fn push(&self, __v: Ptr<Ptr<Node>>) {
        DequeRecyclingZoneAllocator::<Ptr<Node>>::push_back::<64>(&self.c, __v);
    }
}

impl rt::Destroy for QueueIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut QueueIdleTask) { QueueIdleTask::destroy::<64, 64>(&*this) }
}

impl rt::Destroy for QueueDelayedEventBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut QueueDelayedEventBase) { QueueDelayedEventBase::destroy::<64, 64>(&*this) }
}

impl rt::Destroy for queue<Ptr<Node>, deque<Ptr<Node>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue<Ptr<Node>, deque<Ptr<Node>>>) {
        queue::<Ptr<Node>, deque<Ptr<Node>>>::destroy_2::<64, 64>(&*this)
    }
}

impl PriorityQueueDelayedEntry {
    #[inline]
    pub unsafe fn destroy_delayed_entry(&self) { self.c.destroy_2(); }

    #[inline]
    pub unsafe fn push_move_delayed_entry(&self, __v: Ptr<DelayedEntry>) {
        self.c.push_back_move_2(__v);
        push_heap(self.c.begin_mut(), self.c.end_mut(), self.comp);
    }

    #[inline]
    pub unsafe fn pop_delayed_entry(&self) {
        pop_heap(self.c.begin_mut(), self.c.end_mut(), self.comp);
        self.c.pop_back_2();
    }

    #[inline]
    pub unsafe fn swap(&self, __q: Ptr<Self>) {
        swap(self.c.p(), __q.c.p());
        swap_mut_2(self.comp.p(), __q.comp.p());
    }
}

impl priority_queue<Ptr<MaglevCallSiteInfo>, ZoneVector<Ptr<MaglevCallSiteInfo>>, MaglevCallSiteInfoCompare> {
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.c.empty() }

    #[inline]
    pub unsafe fn top(&self) -> Ptr<Ptr<MaglevCallSiteInfo>> { self.c.front() }

    #[inline]
    pub unsafe fn construct(
        &self,
        __comp: Ptr<MaglevCallSiteInfoCompare>,
        __c: Ptr<ZoneVector<Ptr<MaglevCallSiteInfo>>>,
    ) {
        self.c.construct_move(__c);
        make_heap(self.c.begin_mut(), self.c.end_mut(), self.comp);
    }

    #[inline]
    pub unsafe fn push(&self, __v: Ptr<Ptr<MaglevCallSiteInfo>>) {
        self.c.push_back_copy(__v);
        push_heap(self.c.begin_mut(), self.c.end_mut(), self.comp);
    }

    #[inline]
    pub unsafe fn pop(&self) {
        algorithm::pop_heap(self.c.begin_mut(), self.c.end_mut(), self.comp);
        self.c.pop_back();
    }
}

impl rt::Destroy for PriorityQueueBigUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut PriorityQueueBigUnit) { PriorityQueueBigUnit::destroy(&*this) }
}

impl rt::Destroy for PriorityQueueInliningTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut PriorityQueueInliningTree) { PriorityQueueInliningTree::destroy(&*this) }
}

impl rt::Destroy for PriorityQueueDelayedEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut PriorityQueueDelayedEntry) { PriorityQueueDelayedEntry::destroy_delayed_entry(&*this) }
}

impl PriorityQueueInliningTree {
    #[inline]
    pub unsafe fn push(&self, __v: Ptr<InliningTree>) {
        self.c.push_back_copy(__v);
        push_heap(self.c.begin_mut(), self.c.end_mut(), self.comp);
    }
}

impl PriorityQueueBigUnit {
    #[inline]
    pub unsafe fn emplace(&self, __args: usize, __args_2: WasmCompilationUnit) {
        self.c.emplace_back_with_2_args_3(__args, __args_2);
        push_heap(self.c.begin_mut(), self.c.end_mut(), self.comp);
    }
}

impl PriorityQueueNonblockingPriorityUnit {
    #[inline]
    pub unsafe fn emplace(&self, __args: usize, __args_2: WasmCompilationUnit) {
        self.c.emplace_back_nonblocking_priority_unit(__args, __args_2);
        push_heap(self.c.begin_mut(), self.c.end_mut(), self.comp);
    }
}
