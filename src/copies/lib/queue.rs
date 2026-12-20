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
    PriorityQueueBigUnit, PriorityQueueDelayedEntry, PriorityQueueInliningTree, QueueDelayedEventBase,
    QueueDeserializationUnit, QueueIdleTask, QueuePendingAssessment, priority_queue, queue,
};
use crate::lib::utility::{pair, swap_mut_6};
use crate::lib::vector::{swap, vector};
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
use crate::src::compiler::node::Node;
use crate::src::copies::lib::algorithm::make_heap;
use crate::src::libplatform::default_foreground_task_runner::DelayedEntry;
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
use crate::src::maglev::maglev_graph_builder::MaglevCallSiteInfo;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::zone::zone_containers::ZoneVector;

impl QueueDeserializationUnit {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        deque::<vector<DeserializationUnit, allocator<DeserializationUnit>>>::destroy_deserialization_unit(
            &raw mut (*this).c,
        );
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { deque::size(&raw const (*this).c) }

    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        __args: *mut vector<DeserializationUnit, allocator<DeserializationUnit>>,
    ) -> *mut vector<DeserializationUnit, allocator<DeserializationUnit>> {
        deque::<vector<DeserializationUnit, allocator<DeserializationUnit>>>::emplace_back_deserialization_unit(
            &raw mut (*this).c,
            __args,
        )
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) {
        deque::<vector<DeserializationUnit, allocator<DeserializationUnit>>>::pop_front_deserialization_unit(
            &raw mut (*this).c,
        );
    }
}

impl QueuePendingAssessment {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut pair<*const PendingAssessment, i32> {
        DequeRecyclingZoneAllocator::front::<32>(
            &raw mut (*this).c as *mut DequeRecyclingZoneAllocator<pair<*const PendingAssessment, i32>>,
        )
    }
}

impl rt::Destroy for QueueIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut QueueIdleTask) { QueueIdleTask::destroy(this) }
}

impl rt::Destroy for QueueDelayedEventBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut QueueDelayedEventBase) { QueueDelayedEventBase::destroy(this) }
}

impl rt::Destroy for queue<*mut Node, deque<*mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue<*mut Node, deque<*mut Node>>) { queue::destroy_2::<64, 64>(this) }
}

impl PriorityQueueDelayedEntry {
    #[inline]
    pub unsafe fn destroy_delayed_entry(this: *mut Self) { vector::destroy_2(&raw mut (*this).c); }

    #[inline]
    pub unsafe fn push_move_delayed_entry(this: *mut Self, __v: *mut DelayedEntry) {
        vector::push_back_move_5(&raw mut (*this).c, __v);
        push_heap(vector::begin_mut(&raw mut (*this).c), vector::end_mut(&raw mut (*this).c), (*this).comp);
    }

    #[inline]
    pub unsafe fn pop_delayed_entry(this: *mut Self) {
        pop_heap(vector::begin_mut(&raw mut (*this).c), vector::end_mut(&raw mut (*this).c), (*this).comp);
        vector::pop_back_2(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __q: *mut Self) {
        swap(&raw mut (*this).c, &raw mut (*__q).c);
        swap_mut_6(&raw mut (*this).comp, &raw mut (*__q).comp);
    }
}

impl rt::Destroy for PriorityQueueBigUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut PriorityQueueBigUnit) { PriorityQueueBigUnit::destroy(this) }
}

impl rt::Destroy for PriorityQueueInliningTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut PriorityQueueInliningTree) { PriorityQueueInliningTree::destroy(this) }
}

impl rt::Destroy for PriorityQueueDelayedEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut PriorityQueueDelayedEntry) { PriorityQueueDelayedEntry::destroy_delayed_entry(this) }
}

impl priority_queue<*mut MaglevCallSiteInfo, ZoneVector<*mut MaglevCallSiteInfo>, MaglevCallSiteInfoCompare> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __comp: *const MaglevCallSiteInfoCompare,
        __c: *mut ZoneVector<*mut MaglevCallSiteInfo>,
    ) {
        ZoneVector::construct_move(&raw mut (*this).c, __c);
        make_heap(ZoneVector::begin_mut(&raw mut (*this).c), ZoneVector::end_mut(&raw mut (*this).c), (*this).comp);
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *const *mut MaglevCallSiteInfo) {
        ZoneVector::push_back_copy(&raw mut (*this).c, __v);
        push_heap(ZoneVector::begin_mut(&raw mut (*this).c), ZoneVector::end_mut(&raw mut (*this).c), (*this).comp);
    }
}

impl PriorityQueueInliningTree {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut InliningTree) {
        vector::push_back_copy(&raw mut (*this).c, __v);
        push_heap(vector::begin_mut(&raw mut (*this).c), vector::end_mut(&raw mut (*this).c), (*this).comp);
    }
}
