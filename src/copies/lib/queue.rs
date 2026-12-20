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

use crate::lib::__utility::pair::pair_usize_usize;
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::copies::lib::__algorithm::make_heap::make_heap_9f48;
use crate::src::copies::lib::__algorithm::pop_heap::{
    pop_heap_041c, pop_heap_10e9, pop_heap_5ea7, pop_heap_b76a, pop_heap_c62c,
};
use crate::src::copies::lib::__algorithm::push_heap::{
    push_heap_97ba, push_heap_a99c, push_heap_bf17, push_heap_d5cc, push_heap_e1ed,
};
use crate::src::copies::lib::__functional::operations::{less_BigUnit, less_NonblockingPriorityUnit};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_DelayedEventBase, unique_ptr_IdleTask,
};
use crate::src::copies::lib::__utility::pair::{__Cr_pair_fn_void_ptr_77475, pair_const_PendingAssessment_ptr_i32};
use crate::src::copies::lib::__utility::swap::swap_DelayedEntryCompare;
use crate::src::copies::lib::__vector::swap::swap_DelayedEntry_2ce7;
use crate::src::copies::lib::__vector::vector::{
    vector_BigUnit, vector_DelayedEntry, vector_DeserializationUnit, vector_InliningTree_ptr,
    vector_NonblockingPriorityUnit,
};
use crate::src::copies::lib::deque::{
    deque_56e4, deque_BasicBlock_ptr_10e1, deque_Node_ptr, deque_Node_ptr_4d47, deque_pair_fn_void_ptr,
    deque_pair_usize_usize, deque_unique_ptr_DelayedEventBase, deque_unique_ptr_IdleTask, deque_unique_ptr_Task,
    deque_vector_DeserializationUnit, swap_b460, swap_cda5,
};
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner_DelayedEntry, DefaultForegroundTaskRunner_DelayedEntryCompare,
};
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
use crate::src::maglev::maglev_graph_builder::MaglevCallSiteInfo;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::inlining_tree::{InliningTree, TreeNodeOrdering};
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
use crate::src::zone::zone_containers::{
    ZoneDeque_8f52, ZoneDeque_BasicBlock_ptr, ZoneDeque_Node_ptr, ZoneVector_MaglevCallSiteInfo_ptr,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue_b848 {
    pub c: ZoneDeque_8f52,
}

impl queue_b848 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_8f52::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue_pair_usize_usize {
    pub c: deque_pair_usize_usize,
}

impl queue_pair_usize_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_pair_usize_usize::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue_pair_fn_void_ptr {
    pub c: deque_pair_fn_void_ptr,
}

impl queue_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_pair_fn_void_ptr::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue_unique_ptr_IdleTask {
    pub c: deque_unique_ptr_IdleTask,
}

impl rt::Destroy for queue_unique_ptr_IdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue_unique_ptr_IdleTask) { queue_unique_ptr_IdleTask::dtor(this) }
}

impl queue_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_unique_ptr_IdleTask::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue_unique_ptr_Task {
    pub c: deque_unique_ptr_Task,
}

impl queue_unique_ptr_Task {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_unique_ptr_Task::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue_unique_ptr_DelayedEventBase {
    pub c: deque_unique_ptr_DelayedEventBase,
}

impl rt::Destroy for queue_unique_ptr_DelayedEventBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue_unique_ptr_DelayedEventBase) { queue_unique_ptr_DelayedEventBase::dtor(this) }
}

impl queue_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_unique_ptr_DelayedEventBase::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue_vector_DeserializationUnit {
    pub c: deque_vector_DeserializationUnit,
}

impl queue_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_vector_DeserializationUnit::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue_BasicBlock_ptr_69c1 {
    pub c: ZoneDeque_BasicBlock_ptr,
}

impl queue_BasicBlock_ptr_69c1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_BasicBlock_ptr::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue_Node_ptr {
    pub c: deque_Node_ptr,
}

impl rt::Destroy for queue_Node_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue_Node_ptr) { queue_Node_ptr::dtor(this) }
}

impl queue_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_Node_ptr::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue_Node_ptr_ZoneDeque_Node_ptr {
    pub c: ZoneDeque_Node_ptr,
}

impl queue_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_Node_ptr::dtor(&raw mut (*this).c); }
}

impl queue_pair_usize_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_pair_usize_usize::new() } }
}

impl queue_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_pair_fn_void_ptr::new() } }
}

impl queue_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_unique_ptr_IdleTask::new() } }
}

impl queue_unique_ptr_Task {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_unique_ptr_Task::new() } }
}

impl queue_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_unique_ptr_DelayedEventBase::new() } }
}

impl queue_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_vector_DeserializationUnit::new() } }
}

impl queue_Node_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_Node_ptr::new() } }
}

impl queue_b848 {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_8f52) -> Self { Self { c: ZoneDeque_8f52::new_ZoneDeque_8f52_ref(__c) } }
}

impl queue_BasicBlock_ptr_69c1 {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_BasicBlock_ptr) -> Self {
        Self { c: ZoneDeque_BasicBlock_ptr::new_ZoneDeque_BasicBlock_ptr_ref(__c) }
    }
}

impl queue_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_Node_ptr) -> Self {
        Self { c: ZoneDeque_Node_ptr::new_ZoneDeque_Node_ptr_ref(__c) }
    }
}

impl queue_b848 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_56e4::empty(&raw const (*this).c.base) }
}

impl queue_pair_usize_usize {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_pair_usize_usize::empty(&raw const (*this).c) }
}

impl queue_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_pair_fn_void_ptr::empty(&raw const (*this).c) }
}

impl queue_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_unique_ptr_IdleTask::empty(&raw const (*this).c) }
}

impl queue_unique_ptr_Task {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_unique_ptr_Task::empty(&raw const (*this).c) }
}

impl queue_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_unique_ptr_DelayedEventBase::empty(&raw const (*this).c) }
}

impl queue_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_vector_DeserializationUnit::empty(&raw const (*this).c) }
}

impl queue_BasicBlock_ptr_69c1 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_BasicBlock_ptr_10e1::empty(&raw const (*this).c.base) }
}

impl queue_Node_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_Node_ptr::empty(&raw const (*this).c) }
}

impl queue_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_Node_ptr_4d47::empty(&raw const (*this).c.base) }
}

impl queue_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { deque_vector_DeserializationUnit::size(&raw const (*this).c) }
}

impl queue_b848 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut pair_const_PendingAssessment_ptr_i32 {
        deque_56e4::front(&raw mut (*this).c.base)
    }
}

impl queue_pair_usize_usize {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut pair_usize_usize { deque_pair_usize_usize::front(&raw mut (*this).c) }
}

impl queue_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut __Cr_pair_fn_void_ptr_77475 {
        deque_pair_fn_void_ptr::front(&raw mut (*this).c)
    }
}

impl queue_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut unique_ptr_IdleTask {
        deque_unique_ptr_IdleTask::front(&raw mut (*this).c)
    }
}

impl queue_unique_ptr_Task {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut __Cr_unique_ptr_Task_abff1 {
        deque_unique_ptr_Task::front(&raw mut (*this).c)
    }
}

impl queue_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut unique_ptr_DelayedEventBase {
        deque_unique_ptr_DelayedEventBase::front(&raw mut (*this).c)
    }
}

impl queue_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut vector_DeserializationUnit {
        deque_vector_DeserializationUnit::front(&raw mut (*this).c)
    }
}

impl queue_BasicBlock_ptr_69c1 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut BasicBlock {
        deque_BasicBlock_ptr_10e1::front(&raw mut (*this).c.base)
    }
}

impl queue_Node_ptr {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut Node { deque_Node_ptr::front(&raw mut (*this).c) }
}

impl queue_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut Node { deque_Node_ptr_4d47::front(&raw mut (*this).c.base) }
}

impl queue_BasicBlock_ptr_69c1 {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *const *mut BasicBlock) {
        deque_BasicBlock_ptr_10e1::push_back(&raw mut (*this).c.base, __v);
    }
}

impl queue_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn __Cr_push_Node_ptr_ref_877c5(this: *mut Self, __v: *const *mut Node) {
        deque_Node_ptr_4d47::__Cr_push_back_Node_ptr_ref_709d0(&raw mut (*this).c.base, __v);
    }
}

impl queue_b848 {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut pair_const_PendingAssessment_ptr_i32) {
        deque_56e4::push_back(&raw mut (*this).c.base, __v);
    }
}

impl queue_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut __Cr_pair_fn_void_ptr_77475) {
        deque_pair_fn_void_ptr::push_back(&raw mut (*this).c, __v);
    }
}

impl queue_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut unique_ptr_IdleTask) {
        deque_unique_ptr_IdleTask::push_back(&raw mut (*this).c, __v);
    }
}

impl queue_unique_ptr_Task {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut __Cr_unique_ptr_Task_abff1) {
        deque_unique_ptr_Task::push_back(&raw mut (*this).c, __v);
    }
}

impl queue_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut unique_ptr_DelayedEventBase) {
        deque_unique_ptr_DelayedEventBase::push_back(&raw mut (*this).c, __v);
    }
}

impl queue_Node_ptr {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut *mut Node) { deque_Node_ptr::push_back(&raw mut (*this).c, __v); }
}

impl queue_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn __Cr_push_Node_ptr_ref_a1875(this: *mut Self, __v: *mut *mut Node) {
        deque_Node_ptr_4d47::__Cr_push_back_Node_ptr_ref_54686(&raw mut (*this).c.base, __v);
    }
}

impl queue_pair_usize_usize {
    #[inline]
    pub unsafe fn emplace_i32_usize_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut usize,
    ) -> *mut pair_usize_usize {
        deque_pair_usize_usize::emplace_back_i32_usize_ref(&raw mut (*this).c, __args, __args_2)
    }

    #[inline]
    pub unsafe fn emplace_usize_ref_usize_ref(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut usize,
    ) -> *mut pair_usize_usize {
        deque_pair_usize_usize::emplace_back_usize_ref_usize_ref(&raw mut (*this).c, __args, __args_2)
    }
}

impl queue_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn emplace_vector_DeserializationUnit(
        this: *mut Self,
        __args: *mut vector_DeserializationUnit,
    ) -> *mut vector_DeserializationUnit {
        deque_vector_DeserializationUnit::emplace_back_vector_DeserializationUnit(&raw mut (*this).c, __args)
    }
}

impl queue_b848 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_56e4::pop_front(&raw mut (*this).c.base); }
}

impl queue_pair_usize_usize {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_pair_usize_usize::pop_front(&raw mut (*this).c); }
}

impl queue_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_pair_fn_void_ptr::pop_front(&raw mut (*this).c); }
}

impl queue_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_unique_ptr_IdleTask::pop_front(&raw mut (*this).c); }
}

impl queue_unique_ptr_Task {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_unique_ptr_Task::pop_front(&raw mut (*this).c); }
}

impl queue_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_unique_ptr_DelayedEventBase::pop_front(&raw mut (*this).c); }
}

impl queue_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_vector_DeserializationUnit::pop_front(&raw mut (*this).c); }
}

impl queue_BasicBlock_ptr_69c1 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_BasicBlock_ptr_10e1::pop_front(&raw mut (*this).c.base); }
}

impl queue_Node_ptr {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_Node_ptr::pop_front(&raw mut (*this).c); }
}

impl queue_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_Node_ptr_4d47::pop_front(&raw mut (*this).c.base); }
}

impl queue_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __q: *mut Self) { swap_b460(&raw mut (*this).c, &raw mut (*__q).c); }
}

impl queue_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __q: *mut Self) { swap_cda5(&raw mut (*this).c, &raw mut (*__q).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct priority_queue_64cc {
    pub c: ZoneVector_MaglevCallSiteInfo_ptr,
    pub comp: MaglevCallSiteInfoCompare,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct priority_queue_BigUnit_77dd {
    pub c: vector_BigUnit,
    pub comp: less_BigUnit,
}

impl rt::Destroy for priority_queue_BigUnit_77dd {
    #[inline(always)]
    unsafe fn destroy(this: *mut priority_queue_BigUnit_77dd) { priority_queue_BigUnit_77dd::dtor(this) }
}

impl priority_queue_BigUnit_77dd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_BigUnit::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct priority_queue_20e0 {
    pub c: vector_NonblockingPriorityUnit,
    pub comp: less_NonblockingPriorityUnit,
}

impl priority_queue_20e0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_NonblockingPriorityUnit::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct priority_queue_InliningTree_ptr_6346 {
    pub c: vector_InliningTree_ptr,
    pub comp: TreeNodeOrdering,
}

impl rt::Destroy for priority_queue_InliningTree_ptr_6346 {
    #[inline(always)]
    unsafe fn destroy(this: *mut priority_queue_InliningTree_ptr_6346) {
        priority_queue_InliningTree_ptr_6346::dtor(this)
    }
}

impl priority_queue_InliningTree_ptr_6346 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_InliningTree_ptr::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct priority_queue_DelayedEntry_4b47 {
    pub c: vector_DelayedEntry,
    pub comp: DefaultForegroundTaskRunner_DelayedEntryCompare,
}

impl rt::Destroy for priority_queue_DelayedEntry_4b47 {
    #[inline(always)]
    unsafe fn destroy(this: *mut priority_queue_DelayedEntry_4b47) { priority_queue_DelayedEntry_4b47::dtor(this) }
}

impl priority_queue_DelayedEntry_4b47 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_DelayedEntry::dtor(&raw mut (*this).c); }
}

impl priority_queue_BigUnit_77dd {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: vector_BigUnit::new(), comp: rt::zeroed!(less_BigUnit) } }
}

impl priority_queue_20e0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { c: vector_NonblockingPriorityUnit::new(), comp: rt::zeroed!(less_NonblockingPriorityUnit) }
    }
}

impl priority_queue_InliningTree_ptr_6346 {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: vector_InliningTree_ptr::new(), comp: rt::zeroed!(TreeNodeOrdering) } }
}

impl priority_queue_DelayedEntry_4b47 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { c: vector_DelayedEntry::new(), comp: rt::zeroed!(DefaultForegroundTaskRunner_DelayedEntryCompare) }
    }
}

impl priority_queue_64cc {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { ZoneVector_MaglevCallSiteInfo_ptr::empty(&raw const (*this).c) }
}

impl priority_queue_BigUnit_77dd {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { vector_BigUnit::empty(&raw const (*this).c) }
}

impl priority_queue_20e0 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { vector_NonblockingPriorityUnit::empty(&raw const (*this).c) }
}

impl priority_queue_InliningTree_ptr_6346 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { vector_InliningTree_ptr::empty(&raw const (*this).c) }
}

impl priority_queue_DelayedEntry_4b47 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { vector_DelayedEntry::empty(&raw const (*this).c) }
}

impl priority_queue_BigUnit_77dd {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector_BigUnit::size(&raw const (*this).c) }
}

impl priority_queue_20e0 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector_NonblockingPriorityUnit::size(&raw const (*this).c) }
}

impl priority_queue_64cc {
    #[inline]
    pub unsafe fn top(this: *const Self) -> *const *mut MaglevCallSiteInfo {
        ZoneVector_MaglevCallSiteInfo_ptr::front(&raw const (*this).c)
    }
}

impl priority_queue_BigUnit_77dd {
    #[inline]
    pub unsafe fn top(this: *const Self) -> *const CompilationUnitQueues_BigUnit {
        vector_BigUnit::front(&raw const (*this).c)
    }
}

impl priority_queue_20e0 {
    #[inline]
    pub unsafe fn top(this: *const Self) -> *const CompilationUnitQueues_NonblockingPriorityUnit {
        vector_NonblockingPriorityUnit::front(&raw const (*this).c)
    }
}

impl priority_queue_InliningTree_ptr_6346 {
    #[inline]
    pub unsafe fn top(this: *const Self) -> *const *mut InliningTree {
        vector_InliningTree_ptr::front(&raw const (*this).c)
    }
}

impl priority_queue_DelayedEntry_4b47 {
    #[inline]
    pub unsafe fn top(this: *const Self) -> *const DefaultForegroundTaskRunner_DelayedEntry {
        vector_DelayedEntry::front(&raw const (*this).c)
    }
}

impl priority_queue_64cc {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __comp: *const MaglevCallSiteInfoCompare,
        __c: *mut ZoneVector_MaglevCallSiteInfo_ptr,
    ) {
        ZoneVector_MaglevCallSiteInfo_ptr::ctor(&raw mut (*this).c, __c);
        make_heap_9f48(
            ZoneVector_MaglevCallSiteInfo_ptr::begin(&raw mut (*this).c),
            ZoneVector_MaglevCallSiteInfo_ptr::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *const *mut MaglevCallSiteInfo) {
        ZoneVector_MaglevCallSiteInfo_ptr::push_back(&raw mut (*this).c, __v);
        push_heap_bf17(
            ZoneVector_MaglevCallSiteInfo_ptr::begin(&raw mut (*this).c),
            ZoneVector_MaglevCallSiteInfo_ptr::end(&raw mut (*this).c),
            (*this).comp,
        );
    }
}

impl priority_queue_InliningTree_ptr_6346 {
    #[inline]
    pub unsafe fn __Cr_push_InliningTree_ptr_ref_71ce5(this: *mut Self, __v: *const *mut InliningTree) {
        vector_InliningTree_ptr::__Cr_push_back_InliningTree_ptr_ref_c9ba9(&raw mut (*this).c, __v);
        push_heap_d5cc(
            vector_InliningTree_ptr::begin(&raw mut (*this).c),
            vector_InliningTree_ptr::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn __Cr_push_InliningTree_ptr_ref_47110(this: *mut Self, __v: *mut *mut InliningTree) {
        vector_InliningTree_ptr::__Cr_push_back_InliningTree_ptr_ref_1aead(&raw mut (*this).c, __v);
        push_heap_d5cc(
            vector_InliningTree_ptr::begin(&raw mut (*this).c),
            vector_InliningTree_ptr::end(&raw mut (*this).c),
            (*this).comp,
        );
    }
}

impl priority_queue_DelayedEntry_4b47 {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut DefaultForegroundTaskRunner_DelayedEntry) {
        vector_DelayedEntry::push_back(&raw mut (*this).c, __v);
        push_heap_a99c(
            vector_DelayedEntry::begin(&raw mut (*this).c),
            vector_DelayedEntry::end(&raw mut (*this).c),
            (*this).comp,
        );
    }
}

impl priority_queue_BigUnit_77dd {
    #[inline]
    pub unsafe fn emplace_usize_ref_e7e5(this: *mut Self, __args: *mut usize, __args_2: *mut WasmCompilationUnit) {
        vector_BigUnit::emplace_back_usize_ref_bf31(&raw mut (*this).c, __args, __args_2);
        push_heap_97ba(
            vector_BigUnit::begin(&raw mut (*this).c),
            vector_BigUnit::end(&raw mut (*this).c),
            (*this).comp,
        );
    }
}

impl priority_queue_20e0 {
    #[inline]
    pub unsafe fn emplace_usize_ref_5666(this: *mut Self, __args: *mut usize, __args_2: *mut WasmCompilationUnit) {
        vector_NonblockingPriorityUnit::emplace_back_usize_ref_d717(&raw mut (*this).c, __args, __args_2);
        push_heap_e1ed(
            vector_NonblockingPriorityUnit::begin(&raw mut (*this).c),
            vector_NonblockingPriorityUnit::end(&raw mut (*this).c),
            (*this).comp,
        );
    }
}

impl priority_queue_64cc {
    #[inline]
    pub unsafe fn pop(this: *mut Self) {
        pop_heap_5ea7(
            ZoneVector_MaglevCallSiteInfo_ptr::begin(&raw mut (*this).c),
            ZoneVector_MaglevCallSiteInfo_ptr::end(&raw mut (*this).c),
            (*this).comp,
        );
        ZoneVector_MaglevCallSiteInfo_ptr::pop_back(&raw mut (*this).c);
    }
}

impl priority_queue_BigUnit_77dd {
    #[inline]
    pub unsafe fn pop(this: *mut Self) {
        pop_heap_c62c(vector_BigUnit::begin(&raw mut (*this).c), vector_BigUnit::end(&raw mut (*this).c), (*this).comp);
        vector_BigUnit::pop_back(&raw mut (*this).c);
    }
}

impl priority_queue_20e0 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) {
        pop_heap_041c(
            vector_NonblockingPriorityUnit::begin(&raw mut (*this).c),
            vector_NonblockingPriorityUnit::end(&raw mut (*this).c),
            (*this).comp,
        );
        vector_NonblockingPriorityUnit::pop_back(&raw mut (*this).c);
    }
}

impl priority_queue_InliningTree_ptr_6346 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) {
        pop_heap_10e9(
            vector_InliningTree_ptr::begin(&raw mut (*this).c),
            vector_InliningTree_ptr::end(&raw mut (*this).c),
            (*this).comp,
        );
        vector_InliningTree_ptr::pop_back(&raw mut (*this).c);
    }
}

impl priority_queue_DelayedEntry_4b47 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) {
        pop_heap_b76a(
            vector_DelayedEntry::begin(&raw mut (*this).c),
            vector_DelayedEntry::end(&raw mut (*this).c),
            (*this).comp,
        );
        vector_DelayedEntry::pop_back(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __q: *mut Self) {
        swap_DelayedEntry_2ce7(&raw mut (*this).c, &raw mut (*__q).c);
        swap_DelayedEntryCompare(&raw mut (*this).comp, &raw mut (*__q).comp);
    }
}
