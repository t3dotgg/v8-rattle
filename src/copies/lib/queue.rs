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

use crate::lib::algorithm::push_heap;
use crate::lib::deque::{DequePendingAssessment, deque};
use crate::lib::iterator::__wrap_iter;
use crate::lib::queue::{
    PriorityQueueBigUnit, PriorityQueueDelayedEntry, PriorityQueueInliningTree, PriorityQueueMaglevCallSiteInfo,
    QueueDelayedEventBase, QueueDeserializationUnit, QueueIdleTask, QueueNodePtrDeque, QueuePendingAssessment,
};
use crate::lib::utility::{pair, swap_ref_4};
use crate::lib::vector::{VectorDelayedEntry, VectorDeserializationUnit, VectorInliningTree, swap};
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
use crate::src::copies::lib::algorithm::{make_heap, pop_heap_delayed_entry};
use crate::src::libplatform::default_foreground_task_runner::{DelayedEntry, DelayedEntryCompare};
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
use crate::src::maglev::maglev_graph_builder::MaglevCallSiteInfo;
use crate::src::wasm::inlining_tree::{InliningTree, TreeNodeOrdering};
use crate::src::zone::zone_containers::ZoneVector;

impl QueueDeserializationUnit {
    #[inline]
    pub unsafe fn destroy_deserialization_unit(this: *mut Self) {
        deque::<VectorDeserializationUnit>::destroy_deserialization_unit(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { deque::<VectorDeserializationUnit>::size(&raw const (*this).c) }

    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut VectorDeserializationUnit) -> *mut VectorDeserializationUnit {
        deque::<VectorDeserializationUnit>::emplace_back_deserialization_unit(&raw mut (*this).c, __args)
    }

    #[inline]
    pub unsafe fn pop_deserialization_unit(this: *mut Self) {
        deque::<VectorDeserializationUnit>::pop_front_deserialization_unit(&raw mut (*this).c);
    }
}

impl QueuePendingAssessment {
    #[inline]
    pub unsafe fn front_pending_assessment(this: *mut Self) -> *mut pair<*const PendingAssessment, i32> {
        DequePendingAssessment::front::<32>(&raw mut (*this).c.base)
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

impl rt::Destroy for QueueNodePtrDeque {
    #[inline(always)]
    unsafe fn destroy(this: *mut QueueNodePtrDeque) { QueueNodePtrDeque::destroy_2::<64, 64>(this) }
}

impl PriorityQueueDelayedEntry {
    #[inline]
    pub unsafe fn destroy_delayed_entry(this: *mut Self) { VectorDelayedEntry::destroy_2(&raw mut (*this).c); }

    #[inline]
    pub unsafe fn push_move_delayed_entry(this: *mut Self, __v: *mut DelayedEntry) {
        VectorDelayedEntry::push_back_move_move_6(&raw mut (*this).c, __v);
        push_heap::<__wrap_iter<*mut DelayedEntry>, DelayedEntryCompare>(
            VectorDelayedEntry::begin(&raw mut (*this).c),
            VectorDelayedEntry::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn pop_delayed_entry(this: *mut Self) {
        pop_heap_delayed_entry(
            VectorDelayedEntry::begin(&raw mut (*this).c),
            VectorDelayedEntry::end(&raw mut (*this).c),
            (*this).comp,
        );
        VectorDelayedEntry::pop_back_2(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __q: *mut Self) {
        swap::<DelayedEntry>(&raw mut (*this).c, &raw mut (*__q).c);
        swap_ref_4::<DelayedEntryCompare>(&raw mut (*this).comp, &raw mut (*__q).comp);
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

impl PriorityQueueMaglevCallSiteInfo {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __comp: *const MaglevCallSiteInfoCompare,
        __c: *mut ZoneVector<*mut MaglevCallSiteInfo>,
    ) {
        ZoneVector::<*mut MaglevCallSiteInfo>::construct_move(&raw mut (*this).c, __c);
        make_heap(
            ZoneVector::<*mut MaglevCallSiteInfo>::begin(&raw mut (*this).c),
            ZoneVector::<*mut MaglevCallSiteInfo>::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *const *mut MaglevCallSiteInfo) {
        ZoneVector::<*mut MaglevCallSiteInfo>::push_back(&raw mut (*this).c, __v);
        push_heap::<*mut *mut MaglevCallSiteInfo, MaglevCallSiteInfoCompare>(
            ZoneVector::<*mut MaglevCallSiteInfo>::begin(&raw mut (*this).c),
            ZoneVector::<*mut MaglevCallSiteInfo>::end(&raw mut (*this).c),
            (*this).comp,
        );
    }
}

impl PriorityQueueInliningTree {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut InliningTree) {
        VectorInliningTree::push_back(&raw mut (*this).c, __v);
        push_heap::<__wrap_iter<*mut *mut InliningTree>, TreeNodeOrdering>(
            VectorInliningTree::begin(&raw mut (*this).c),
            VectorInliningTree::end(&raw mut (*this).c),
            (*this).comp,
        );
    }
}
