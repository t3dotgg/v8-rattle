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

use crate::lib::__algorithm::make_heap::make_heap_9f48;
use crate::lib::__algorithm::pop_heap::{pop_heap_041c, pop_heap_10e9, pop_heap_5ea7, pop_heap_b76a, pop_heap_c62c};
use crate::lib::__algorithm::push_heap::{push_heap_97ba, push_heap_a99c, push_heap_bf17, push_heap_d5cc, push_heap_e1ed};
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_DelayedEventBase, unique_ptr_IdleTask};
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_18827;
use crate::lib::__vector::swap::swap;
use crate::lib::__vector::vector::{
    vector_BigUnit, vector_DelayedEntry, vector_DeserializationUnit, vector_InliningTree_ptr,
    vector_NonblockingPriorityUnit,
};
use crate::lib::deque::{__Cr_deque_04573, deque_pair_usize_usize};
use crate::lib::queue::{
    priority_queue_20e0, priority_queue_64cc, priority_queue_BigUnit_77dd, priority_queue_DelayedEntry_4b47,
    priority_queue_InliningTree_ptr_6346, queue_Node_ptr, queue_pair_usize_usize, queue_unique_ptr_DelayedEventBase,
    queue_unique_ptr_IdleTask, queue_unique_ptr_Task, queue_vector_DeserializationUnit,
};
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner_DelayedEntry, DefaultForegroundTaskRunner_DelayedEntryCompare,
};
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
use crate::src::maglev::maglev_graph_builder::MaglevCallSiteInfo;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::zone::zone_containers::ZoneVector;

impl rt::Destroy for queue_unique_ptr_IdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue_unique_ptr_IdleTask) { queue_unique_ptr_IdleTask::__Cr_dtor_9fde7(this) }
}

impl queue_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn __Cr_dtor_9fde7(this: *mut Self) {
        __Cr_deque_04573::<unique_ptr_IdleTask>::__Cr_dtor_7e406(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn __Cr_pop_2b540(this: *mut Self) {
        __Cr_deque_04573::<unique_ptr_IdleTask>::__Cr_pop_front_76e38(&raw mut (*this).c);
    }
}

impl queue_unique_ptr_Task {
    #[inline]
    pub unsafe fn __Cr_dtor_85011(this: *mut Self) {
        __Cr_deque_04573::<__Cr_unique_ptr_Task_abff1>::__Cr_dtor_5194d(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn __Cr_pop_27120(this: *mut Self) {
        __Cr_deque_04573::<__Cr_unique_ptr_Task_abff1>::__Cr_pop_front_1e2ae(&raw mut (*this).c);
    }
}

impl rt::Destroy for queue_unique_ptr_DelayedEventBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue_unique_ptr_DelayedEventBase) {
        queue_unique_ptr_DelayedEventBase::__Cr_dtor_00890(this)
    }
}

impl queue_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn __Cr_dtor_00890(this: *mut Self) {
        __Cr_deque_04573::<unique_ptr_DelayedEventBase>::__Cr_dtor_b6e5f(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn __Cr_pop_e7720(this: *mut Self) {
        __Cr_deque_04573::<unique_ptr_DelayedEventBase>::__Cr_pop_front_5a5b9(&raw mut (*this).c);
    }
}

impl queue_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn __Cr_dtor_f196a(this: *mut Self) {
        __Cr_deque_04573::<vector_DeserializationUnit>::__Cr_dtor_f5d23(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __Cr_deque_04573::<vector_DeserializationUnit>::size(&raw const (*this).c)
    }

    #[inline]
    pub unsafe fn emplace_vector_DeserializationUnit(
        this: *mut Self,
        __args: *mut vector_DeserializationUnit,
    ) -> *mut vector_DeserializationUnit {
        __Cr_deque_04573::<vector_DeserializationUnit>::emplace_back_vector_DeserializationUnit(
            &raw mut (*this).c,
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr_pop_71969(this: *mut Self) {
        __Cr_deque_04573::<vector_DeserializationUnit>::__Cr_pop_front_95138(&raw mut (*this).c);
    }
}

impl rt::Destroy for queue_Node_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue_Node_ptr) { queue_Node_ptr::__Cr_dtor_c3927::<64, 64>(this) }
}

impl queue_pair_usize_usize {
    #[inline]
    pub unsafe fn emplace_i32_usize_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut usize,
    ) -> *mut pair<usize, usize> {
        deque_pair_usize_usize::emplace_back_i32_usize_ref(&raw mut (*this).c, __args, __args_2)
    }

    #[inline]
    pub unsafe fn emplace_usize_ref_usize_ref(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut usize,
    ) -> *mut pair<usize, usize> {
        deque_pair_usize_usize::emplace_back_usize_ref_usize_ref(&raw mut (*this).c, __args, __args_2)
    }
}

impl rt::Destroy for priority_queue_BigUnit_77dd {
    #[inline(always)]
    unsafe fn destroy(this: *mut priority_queue_BigUnit_77dd) { priority_queue_BigUnit_77dd::__Cr_dtor_ec3f5(this) }
}

impl rt::Destroy for priority_queue_InliningTree_ptr_6346 {
    #[inline(always)]
    unsafe fn destroy(this: *mut priority_queue_InliningTree_ptr_6346) {
        priority_queue_InliningTree_ptr_6346::__Cr_dtor_ec3f5(this)
    }
}

impl rt::Destroy for priority_queue_DelayedEntry_4b47 {
    #[inline(always)]
    unsafe fn destroy(this: *mut priority_queue_DelayedEntry_4b47) {
        priority_queue_DelayedEntry_4b47::__Cr_dtor_c7a61(this)
    }
}

impl priority_queue_DelayedEntry_4b47 {
    #[inline]
    pub unsafe fn __Cr_dtor_c7a61(this: *mut Self) { vector_DelayedEntry::__Cr_dtor_eedd6(&raw mut (*this).c); }

    #[inline]
    pub unsafe fn push_DelayedEntry_ref(this: *mut Self, __v: *mut DefaultForegroundTaskRunner_DelayedEntry) {
        vector_DelayedEntry::push_back_DelayedEntry_ref(&raw mut (*this).c, __v);
        push_heap_a99c(
            vector_DelayedEntry::begin(&raw mut (*this).c),
            vector_DelayedEntry::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn __Cr_pop_5e671(this: *mut Self) {
        pop_heap_b76a(
            vector_DelayedEntry::begin(&raw mut (*this).c),
            vector_DelayedEntry::end(&raw mut (*this).c),
            (*this).comp,
        );
        vector_DelayedEntry::__Cr_pop_back_6d31c(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __q: *mut Self) {
        swap::<DefaultForegroundTaskRunner_DelayedEntry>(&raw mut (*this).c, &raw mut (*__q).c);
        __Cr_swap_T_T_41_18827::<DefaultForegroundTaskRunner_DelayedEntryCompare>(
            &raw mut (*this).comp,
            &raw mut (*__q).comp,
        );
    }
}

impl priority_queue_64cc {
    #[inline]
    pub unsafe fn __Cr_empty_const_0c12c(this: *const Self) -> bool {
        ZoneVector::<*mut MaglevCallSiteInfo>::empty(&raw const (*this).c)
    }

    #[inline]
    pub unsafe fn __Cr_top_const_a80b8(this: *const Self) -> *const *mut MaglevCallSiteInfo {
        ZoneVector::<*mut MaglevCallSiteInfo>::front_const(&raw const (*this).c)
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __comp: *const MaglevCallSiteInfoCompare,
        __c: *mut ZoneVector<*mut MaglevCallSiteInfo>,
    ) {
        ZoneVector::<*mut MaglevCallSiteInfo>::internal_ctor_T_526a1(&raw mut (*this).c, __c);
        make_heap_9f48(
            ZoneVector::<*mut MaglevCallSiteInfo>::begin(&raw mut (*this).c),
            ZoneVector::<*mut MaglevCallSiteInfo>::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn push_MaglevCallSiteInfo_ptr_ref(this: *mut Self, __v: *const *mut MaglevCallSiteInfo) {
        ZoneVector::<*mut MaglevCallSiteInfo>::internal_push_back_T_8c5cf(&raw mut (*this).c, __v);
        push_heap_bf17(
            ZoneVector::<*mut MaglevCallSiteInfo>::begin(&raw mut (*this).c),
            ZoneVector::<*mut MaglevCallSiteInfo>::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn __Cr_pop_209e0(this: *mut Self) {
        pop_heap_5ea7(
            ZoneVector::<*mut MaglevCallSiteInfo>::begin(&raw mut (*this).c),
            ZoneVector::<*mut MaglevCallSiteInfo>::end(&raw mut (*this).c),
            (*this).comp,
        );
        ZoneVector::<*mut MaglevCallSiteInfo>::internal_pop_back_25ff7(&raw mut (*this).c);
    }
}

impl priority_queue_InliningTree_ptr_6346 {
    #[inline]
    pub unsafe fn __Cr_push_InliningTree_ptr_ref_71ce5(this: *mut Self, __v: *mut InliningTree) {
        vector_InliningTree_ptr::__Cr_push_back_T_7444b(&raw mut (*this).c, __v);
        push_heap_d5cc(
            vector_InliningTree_ptr::begin(&raw mut (*this).c),
            vector_InliningTree_ptr::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn __Cr_push_InliningTree_ptr_ref_47110(this: *mut Self, __v: *mut InliningTree) {
        vector_InliningTree_ptr::__Cr_push_back_T_780bf(&raw mut (*this).c, __v);
        push_heap_d5cc(
            vector_InliningTree_ptr::begin(&raw mut (*this).c),
            vector_InliningTree_ptr::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn __Cr_pop_af93f(this: *mut Self) {
        pop_heap_10e9(
            vector_InliningTree_ptr::begin(&raw mut (*this).c),
            vector_InliningTree_ptr::end(&raw mut (*this).c),
            (*this).comp,
        );
        vector_InliningTree_ptr::__Cr_pop_back_a6347(&raw mut (*this).c);
    }
}

impl priority_queue_BigUnit_77dd {
    #[inline]
    pub unsafe fn emplace_usize_ref_e7e5(this: *mut Self, __args: usize, __args_2: WasmCompilationUnit) {
        vector_BigUnit::emplace_back_usize_ref_bf31(&raw mut (*this).c, __args, __args_2);
        push_heap_97ba(
            vector_BigUnit::begin(&raw mut (*this).c),
            vector_BigUnit::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn __Cr_pop_a488e(this: *mut Self) {
        pop_heap_c62c(vector_BigUnit::begin(&raw mut (*this).c), vector_BigUnit::end(&raw mut (*this).c), (*this).comp);
        vector_BigUnit::__Cr_pop_back_a6347(&raw mut (*this).c);
    }
}

impl priority_queue_20e0 {
    #[inline]
    pub unsafe fn emplace_usize_ref_5666(this: *mut Self, __args: usize, __args_2: WasmCompilationUnit) {
        vector_NonblockingPriorityUnit::emplace_back_usize_ref_d717(&raw mut (*this).c, __args, __args_2);
        push_heap_e1ed(
            vector_NonblockingPriorityUnit::begin(&raw mut (*this).c),
            vector_NonblockingPriorityUnit::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn __Cr_pop_75817(this: *mut Self) {
        pop_heap_041c(
            vector_NonblockingPriorityUnit::begin(&raw mut (*this).c),
            vector_NonblockingPriorityUnit::end(&raw mut (*this).c),
            (*this).comp,
        );
        vector_NonblockingPriorityUnit::__Cr_pop_back_a6347(&raw mut (*this).c);
    }
}
