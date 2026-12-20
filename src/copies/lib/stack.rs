// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/stack

use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
use crate::src::copies::lib::__utility::pair::pair_Tagged_String__i32;
use crate::src::copies::lib::deque::{
    __Cr_deque_State_8b705, __Cr_deque_State_d032c, deque_DFSStackEntry_fc16, deque_ExceptionHandler_bb29,
    deque_IteratorsStates_9124, deque_LoopStackEntry_c079, deque_NodeState_1aea, deque_NodeState_4cfa,
    deque_NodeState_f858, deque_Node_ptr_4d47, deque_RpoNumber_4d12, deque_bcc4, deque_bdaa, deque_i32,
    deque_i32_RecyclingZoneAllocator_i32, deque_isize, deque_pair_Tagged_String__i32, deque_usize_2cf9,
};
use crate::src::handles::handles::Handle_InState_SourceTextModule_5_6;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::zone::zone_containers::{
    ZoneDeque_DFSStackEntry, ZoneDeque_ExceptionHandler, ZoneDeque_HandlerTableEntry, ZoneDeque_IteratorsStates,
    ZoneDeque_LoopStackEntry, ZoneDeque_Node_ptr, ZoneDeque_RpoNumber, ZoneDeque_be42, ZoneDeque_i32, ZoneDeque_usize,
    internal_ZoneDeque_NodeState_2766e, internal_ZoneDeque_NodeState_3109b, internal_ZoneDeque_NodeState_addee,
};
use crate::third_party::inspector_protocol::crdtp::json::{Container, State};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_stack_State_3e492 {
    pub c: __Cr_deque_State_d032c,
}

impl rt::Destroy for __Cr_stack_State_3e492 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_stack_State_3e492) { __Cr_stack_State_3e492::dtor(this) }
}

impl __Cr_stack_State_3e492 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_deque_State_d032c::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_i32 {
    pub c: deque_i32,
}

impl rt::Destroy for stack_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack_i32) { stack_i32::dtor(this) }
}

impl stack_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_i32::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_i32_ZoneDeque_i32 {
    pub c: ZoneDeque_i32,
}

impl stack_i32_ZoneDeque_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_i32::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_isize {
    pub c: deque_isize,
}

impl rt::Destroy for stack_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack_isize) { stack_isize::dtor(this) }
}

impl stack_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_isize::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_pair_Tagged_String__i32 {
    pub c: deque_pair_Tagged_String__i32,
}

impl rt::Destroy for stack_pair_Tagged_String__i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack_pair_Tagged_String__i32) { stack_pair_Tagged_String__i32::dtor(this) }
}

impl stack_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_pair_Tagged_String__i32::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_usize_ZoneDeque_usize {
    pub c: ZoneDeque_usize,
}

impl stack_usize_ZoneDeque_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_usize::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_f0ba {
    pub c: ZoneDeque_be42,
}

impl stack_f0ba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_be42::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_LoopStackEntry_3fab {
    pub c: ZoneDeque_LoopStackEntry,
}

impl stack_LoopStackEntry_3fab {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_LoopStackEntry::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_ExceptionHandler_4c0c {
    pub c: ZoneDeque_ExceptionHandler,
}

impl stack_ExceptionHandler_4c0c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_ExceptionHandler::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_IteratorsStates_0fee {
    pub c: ZoneDeque_IteratorsStates,
}

impl stack_IteratorsStates_0fee {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_IteratorsStates::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_DFSStackEntry_9771 {
    pub c: ZoneDeque_DFSStackEntry,
}

impl stack_DFSStackEntry_9771 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_DFSStackEntry::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2 {
    pub c: internal_ZoneDeque_NodeState_addee,
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_ZoneDeque_NodeState_addee::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_stack_NodeState_ZoneDeque_NodeState_f428c {
    pub c: internal_ZoneDeque_NodeState_2766e,
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_f428c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_ZoneDeque_NodeState_2766e::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_Node_ptr_ZoneDeque_Node_ptr {
    pub c: ZoneDeque_Node_ptr,
}

impl stack_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_Node_ptr::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c {
    pub c: internal_ZoneDeque_NodeState_3109b,
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_ZoneDeque_NodeState_3109b::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_RpoNumber_ZoneDeque_RpoNumber {
    pub c: ZoneDeque_RpoNumber,
}

impl stack_RpoNumber_ZoneDeque_RpoNumber {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_RpoNumber::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_430e {
    pub c: ZoneDeque_HandlerTableEntry,
}

impl stack_430e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneDeque_HandlerTableEntry::dtor(&raw mut (*this).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_stack_State_7d893 {
    pub c: __Cr_deque_State_8b705,
}

impl __Cr_stack_State_7d893 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_deque_State_8b705::dtor(&raw mut (*this).c); }
}

impl __Cr_stack_State_3e492 {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: __Cr_deque_State_d032c::new() } }
}

impl stack_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_i32::new() } }
}

impl stack_isize {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_isize::new() } }
}

impl __Cr_stack_State_7d893 {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: __Cr_deque_State_8b705::new() } }
}

impl stack_i32_ZoneDeque_i32 {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_i32) -> Self { Self { c: ZoneDeque_i32::new_ZoneDeque_i32_ref(__c) } }
}

impl stack_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn new(__c: *mut deque_pair_Tagged_String__i32) -> Self {
        Self { c: deque_pair_Tagged_String__i32::new(__c) }
    }
}

impl stack_usize_ZoneDeque_usize {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_usize) -> Self { Self { c: ZoneDeque_usize::new_ZoneDeque_usize_ref(__c) } }
}

impl stack_f0ba {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_be42) -> Self { Self { c: ZoneDeque_be42::new_ZoneDeque_be42_ref(__c) } }
}

impl stack_LoopStackEntry_3fab {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_LoopStackEntry) -> Self {
        Self { c: ZoneDeque_LoopStackEntry::new_ZoneDeque_LoopStackEntry_ref(__c) }
    }
}

impl stack_ExceptionHandler_4c0c {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_ExceptionHandler) -> Self {
        Self { c: ZoneDeque_ExceptionHandler::new_ZoneDeque_ExceptionHandler_ref(__c) }
    }
}

impl stack_IteratorsStates_0fee {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_IteratorsStates) -> Self {
        Self { c: ZoneDeque_IteratorsStates::new_ZoneDeque_IteratorsStates_ref(__c) }
    }
}

impl stack_DFSStackEntry_9771 {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_DFSStackEntry) -> Self {
        Self { c: ZoneDeque_DFSStackEntry::new_ZoneDeque_DFSStackEntry_ref(__c) }
    }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2 {
    #[inline]
    pub unsafe fn new(__c: *mut internal_ZoneDeque_NodeState_addee) -> Self {
        Self { c: internal_ZoneDeque_NodeState_addee::new_ZoneDeque_NodeState_ref(__c) }
    }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_f428c {
    #[inline]
    pub unsafe fn new(__c: *mut internal_ZoneDeque_NodeState_2766e) -> Self {
        Self { c: internal_ZoneDeque_NodeState_2766e::new_ZoneDeque_NodeState_ref(__c) }
    }
}

impl stack_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_Node_ptr) -> Self {
        Self { c: ZoneDeque_Node_ptr::new_ZoneDeque_Node_ptr_ref(__c) }
    }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c {
    #[inline]
    pub unsafe fn new(__c: *mut internal_ZoneDeque_NodeState_3109b) -> Self {
        Self { c: internal_ZoneDeque_NodeState_3109b::new_ZoneDeque_NodeState_ref(__c) }
    }
}

impl stack_RpoNumber_ZoneDeque_RpoNumber {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_RpoNumber) -> Self {
        Self { c: ZoneDeque_RpoNumber::new_ZoneDeque_RpoNumber_ref(__c) }
    }
}

impl stack_430e {
    #[inline]
    pub unsafe fn new(__c: *mut ZoneDeque_HandlerTableEntry) -> Self {
        Self { c: ZoneDeque_HandlerTableEntry::new_ZoneDeque_HandlerTableEntry_ref(__c) }
    }
}

impl __Cr_stack_State_3e492 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __Cr_deque_State_d032c::empty(&raw const (*this).c) }
}

impl stack_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_i32::empty(&raw const (*this).c) }
}

impl stack_i32_ZoneDeque_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        deque_i32_RecyclingZoneAllocator_i32::empty(&raw const (*this).c.base)
    }
}

impl stack_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_pair_Tagged_String__i32::empty(&raw const (*this).c) }
}

impl stack_f0ba {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_bdaa::empty(&raw const (*this).c.base) }
}

impl stack_ExceptionHandler_4c0c {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_ExceptionHandler_bb29::empty(&raw const (*this).c.base) }
}

impl stack_DFSStackEntry_9771 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_DFSStackEntry_fc16::empty(&raw const (*this).c.base) }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_NodeState_1aea::empty(&raw const (*this).c.base) }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_f428c {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_NodeState_4cfa::empty(&raw const (*this).c.base) }
}

impl stack_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_Node_ptr_4d47::empty(&raw const (*this).c.base) }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_NodeState_f858::empty(&raw const (*this).c.base) }
}

impl stack_RpoNumber_ZoneDeque_RpoNumber {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_RpoNumber_4d12::empty(&raw const (*this).c.base) }
}

impl stack_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { deque_i32::size(&raw const (*this).c) }
}

impl stack_i32_ZoneDeque_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        deque_i32_RecyclingZoneAllocator_i32::size(&raw const (*this).c.base)
    }
}

impl stack_LoopStackEntry_3fab {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { deque_LoopStackEntry_c079::size(&raw const (*this).c.base) }
}

impl stack_RpoNumber_ZoneDeque_RpoNumber {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { deque_RpoNumber_4d12::size(&raw const (*this).c.base) }
}

impl stack_430e {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { deque_bcc4::size(&raw const (*this).c.base) }
}

impl __Cr_stack_State_3e492 {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut Formatter_State { __Cr_deque_State_d032c::back(&raw mut (*this).c) }
}

impl stack_i32 {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut i32 { deque_i32::back(&raw mut (*this).c) }
}

impl stack_i32_ZoneDeque_i32 {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut i32 {
        deque_i32_RecyclingZoneAllocator_i32::back(&raw mut (*this).c.base)
    }
}

impl stack_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut pair_Tagged_String__i32 {
        deque_pair_Tagged_String__i32::back(&raw mut (*this).c)
    }
}

impl stack_usize_ZoneDeque_usize {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut usize { deque_usize_2cf9::back(&raw mut (*this).c.base) }
}

impl stack_f0ba {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut Handle_InState_SourceTextModule_5_6 {
        deque_bdaa::back(&raw mut (*this).c.base)
    }
}

impl stack_LoopStackEntry_3fab {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
        deque_LoopStackEntry_c079::back(&raw mut (*this).c.base)
    }
}

impl stack_ExceptionHandler_4c0c {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut BytecodeGraphBuilder_ExceptionHandler {
        deque_ExceptionHandler_bb29::back(&raw mut (*this).c.base)
    }
}

impl stack_IteratorsStates_0fee {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
        deque_IteratorsStates_9124::back(&raw mut (*this).c.base)
    }
}

impl stack_DFSStackEntry_9771 {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut ControlEquivalence_DFSStackEntry {
        deque_DFSStackEntry_fc16::back(&raw mut (*this).c.base)
    }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2 {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut EffectGraphReducer_NodeState {
        deque_NodeState_1aea::back(&raw mut (*this).c.base)
    }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_f428c {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut GraphReducer_NodeState {
        deque_NodeState_4cfa::back(&raw mut (*this).c.base)
    }
}

impl stack_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut *mut Node { deque_Node_ptr_4d47::back(&raw mut (*this).c.base) }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut RepresentationSelector_NodeState {
        deque_NodeState_f858::back(&raw mut (*this).c.base)
    }
}

impl stack_RpoNumber_ZoneDeque_RpoNumber {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut RpoNumber { deque_RpoNumber_4d12::back(&raw mut (*this).c.base) }
}

impl stack_430e {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut MaglevGraphBuilder_HandlerTableEntry {
        deque_bcc4::back(&raw mut (*this).c.base)
    }
}

impl __Cr_stack_State_7d893 {
    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut State { __Cr_deque_State_8b705::back(&raw mut (*this).c) }
}

impl stack_i32 {
    #[inline]
    pub unsafe fn __Cr_push_i32_ref_59b3a(this: *mut Self, __v: *const i32) {
        deque_i32::__Cr_push_back_i32_ref_8f96b(&raw mut (*this).c, __v);
    }
}

impl stack_i32_ZoneDeque_i32 {
    #[inline]
    pub unsafe fn __Cr_push_i32_ref_4d5bb(this: *mut Self, __v: *const i32) {
        deque_i32_RecyclingZoneAllocator_i32::__Cr_push_back_i32_ref_32699(&raw mut (*this).c.base, __v);
    }
}

impl stack_usize_ZoneDeque_usize {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *const usize) {
        deque_usize_2cf9::push_back(&raw mut (*this).c.base, __v);
    }
}

impl stack_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn __Cr_push_Node_ptr_ref_366ee(this: *mut Self, __v: *const *mut Node) {
        deque_Node_ptr_4d47::__Cr_push_back_Node_ptr_ref_709d0(&raw mut (*this).c.base, __v);
    }
}

impl stack_RpoNumber_ZoneDeque_RpoNumber {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *const RpoNumber) {
        deque_RpoNumber_4d12::push_back(&raw mut (*this).c.base, __v);
    }
}

impl __Cr_stack_State_3e492 {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut Formatter_State) {
        __Cr_deque_State_d032c::push_back(&raw mut (*this).c, __v);
    }
}

impl stack_i32 {
    #[inline]
    pub unsafe fn __Cr_push_i32_ref_7a5f1(this: *mut Self, __v: *mut i32) {
        deque_i32::__Cr_push_back_i32_ref_5695d(&raw mut (*this).c, __v);
    }
}

impl stack_i32_ZoneDeque_i32 {
    #[inline]
    pub unsafe fn __Cr_push_i32_ref_21ed5(this: *mut Self, __v: *mut i32) {
        deque_i32_RecyclingZoneAllocator_i32::__Cr_push_back_i32_ref_2df06(&raw mut (*this).c.base, __v);
    }
}

impl stack_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut pair_Tagged_String__i32) {
        deque_pair_Tagged_String__i32::push_back(&raw mut (*this).c, __v);
    }
}

impl stack_f0ba {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut Handle_InState_SourceTextModule_5_6) {
        deque_bdaa::push_back(&raw mut (*this).c.base, __v);
    }
}

impl stack_LoopStackEntry_3fab {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry) {
        deque_LoopStackEntry_c079::push_back(&raw mut (*this).c.base, __v);
    }
}

impl stack_ExceptionHandler_4c0c {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut BytecodeGraphBuilder_ExceptionHandler) {
        deque_ExceptionHandler_bb29::push_back(&raw mut (*this).c.base, __v);
    }
}

impl stack_IteratorsStates_0fee {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates) {
        deque_IteratorsStates_9124::push_back(&raw mut (*this).c.base, __v);
    }
}

impl stack_DFSStackEntry_9771 {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut ControlEquivalence_DFSStackEntry) {
        deque_DFSStackEntry_fc16::push_back(&raw mut (*this).c.base, __v);
    }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2 {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut EffectGraphReducer_NodeState) {
        deque_NodeState_1aea::push_back(&raw mut (*this).c.base, __v);
    }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_f428c {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut GraphReducer_NodeState) {
        deque_NodeState_4cfa::push_back(&raw mut (*this).c.base, __v);
    }
}

impl stack_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn __Cr_push_Node_ptr_ref_27656(this: *mut Self, __v: *mut *mut Node) {
        deque_Node_ptr_4d47::__Cr_push_back_Node_ptr_ref_54686(&raw mut (*this).c.base, __v);
    }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut RepresentationSelector_NodeState) {
        deque_NodeState_f858::push_back(&raw mut (*this).c.base, __v);
    }
}

impl stack_430e {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut MaglevGraphBuilder_HandlerTableEntry) {
        deque_bcc4::push_back(&raw mut (*this).c.base, __v);
    }
}

impl __Cr_stack_State_7d893 {
    #[inline]
    pub unsafe fn emplace_Container(this: *mut Self, __args: *mut Container) -> *mut State {
        __Cr_deque_State_8b705::emplace_back_Container(&raw mut (*this).c, __args)
    }
}

impl __Cr_stack_State_3e492 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { __Cr_deque_State_d032c::pop_back(&raw mut (*this).c); }
}

impl stack_i32 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_i32::pop_back(&raw mut (*this).c); }
}

impl stack_i32_ZoneDeque_i32 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_i32_RecyclingZoneAllocator_i32::pop_back(&raw mut (*this).c.base); }
}

impl stack_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_pair_Tagged_String__i32::pop_back(&raw mut (*this).c); }
}

impl stack_usize_ZoneDeque_usize {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_usize_2cf9::pop_back(&raw mut (*this).c.base); }
}

impl stack_f0ba {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_bdaa::pop_back(&raw mut (*this).c.base); }
}

impl stack_LoopStackEntry_3fab {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_LoopStackEntry_c079::pop_back(&raw mut (*this).c.base); }
}

impl stack_ExceptionHandler_4c0c {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_ExceptionHandler_bb29::pop_back(&raw mut (*this).c.base); }
}

impl stack_IteratorsStates_0fee {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_IteratorsStates_9124::pop_back(&raw mut (*this).c.base); }
}

impl stack_DFSStackEntry_9771 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_DFSStackEntry_fc16::pop_back(&raw mut (*this).c.base); }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_NodeState_1aea::pop_back(&raw mut (*this).c.base); }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_f428c {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_NodeState_4cfa::pop_back(&raw mut (*this).c.base); }
}

impl stack_Node_ptr_ZoneDeque_Node_ptr {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_Node_ptr_4d47::pop_back(&raw mut (*this).c.base); }
}

impl __Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_NodeState_f858::pop_back(&raw mut (*this).c.base); }
}

impl stack_RpoNumber_ZoneDeque_RpoNumber {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_RpoNumber_4d12::pop_back(&raw mut (*this).c.base); }
}

impl stack_430e {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_bcc4::pop_back(&raw mut (*this).c.base); }
}

impl __Cr_stack_State_7d893 {
    #[inline]
    pub unsafe fn pop(this: *mut Self) { __Cr_deque_State_8b705::pop_back(&raw mut (*this).c); }
}
