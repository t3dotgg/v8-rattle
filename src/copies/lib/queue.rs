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
use crate::lib::iterator::__wrap_iter;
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
use crate::src::libplatform::default_foreground_task_runner::{DelayedEntry, DelayedEntryCompare};
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
use crate::src::maglev::maglev_graph_builder::MaglevCallSiteInfo;
use crate::src::wasm::inlining_tree::{InliningTree, TreeNodeOrdering};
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
    pub unsafe fn size(this: *const Self) -> usize {
        deque::<vector<DeserializationUnit, allocator<DeserializationUnit>>>::size(&raw const (*this).c)
    }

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
        DequeRecyclingZoneAllocator::<pair<*const PendingAssessment, i32>>::front::<32>(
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
    unsafe fn destroy(this: *mut queue<*mut Node, deque<*mut Node>>) {
        queue::<*mut Node, deque<*mut Node>>::destroy_2::<64, 64>(this)
    }
}

impl PriorityQueueDelayedEntry {
    #[inline]
    pub unsafe fn destroy_delayed_entry(this: *mut Self) {
        vector::<DelayedEntry, allocator<DelayedEntry>>::destroy_2(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn push_move_delayed_entry(this: *mut Self, __v: *mut DelayedEntry) {
        vector::<DelayedEntry, allocator<DelayedEntry>>::push_back_move_6(&raw mut (*this).c, __v);
        push_heap::<__wrap_iter<*mut DelayedEntry>, DelayedEntryCompare>(
            vector::<DelayedEntry, allocator<DelayedEntry>>::begin_mut(&raw mut (*this).c),
            vector::<DelayedEntry, allocator<DelayedEntry>>::end_mut(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn pop_delayed_entry(this: *mut Self) {
        pop_heap::<DelayedEntry, DelayedEntryCompare>(
            vector::<DelayedEntry, allocator<DelayedEntry>>::begin_mut(&raw mut (*this).c),
            vector::<DelayedEntry, allocator<DelayedEntry>>::end_mut(&raw mut (*this).c),
            (*this).comp,
        );
        vector::<DelayedEntry, allocator<DelayedEntry>>::pop_back_2(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __q: *mut Self) {
        swap::<DelayedEntry>(&raw mut (*this).c, &raw mut (*__q).c);
        swap_mut_6::<DelayedEntryCompare>(&raw mut (*this).comp, &raw mut (*__q).comp);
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
        ZoneVector::<*mut MaglevCallSiteInfo>::construct_move(&raw mut (*this).c, __c);
        make_heap(
            ZoneVector::<*mut MaglevCallSiteInfo>::begin_mut(&raw mut (*this).c),
            ZoneVector::<*mut MaglevCallSiteInfo>::end_mut(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *const *mut MaglevCallSiteInfo) {
        ZoneVector::<*mut MaglevCallSiteInfo>::push_back_copy(&raw mut (*this).c, __v);
        push_heap::<*mut *mut MaglevCallSiteInfo, MaglevCallSiteInfoCompare>(
            ZoneVector::<*mut MaglevCallSiteInfo>::begin_mut(&raw mut (*this).c),
            ZoneVector::<*mut MaglevCallSiteInfo>::end_mut(&raw mut (*this).c),
            (*this).comp,
        );
    }
}

impl PriorityQueueInliningTree {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut InliningTree) {
        vector::<*mut InliningTree, allocator<*mut InliningTree>>::push_back_copy(&raw mut (*this).c, __v);
        push_heap::<__wrap_iter<*mut *mut InliningTree>, TreeNodeOrdering>(
            vector::<*mut InliningTree, allocator<*mut InliningTree>>::begin_mut(&raw mut (*this).c),
            vector::<*mut InliningTree, allocator<*mut InliningTree>>::end_mut(&raw mut (*this).c),
            (*this).comp,
        );
    }
}
