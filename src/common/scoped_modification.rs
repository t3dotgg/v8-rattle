// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/scoped-modification.h

use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_c5ed_PeelingStatus;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::NodeBase;
use crate::src::parsing::parser::Parser_Mode;

// Set `*ptr` to `new_value` while the scope is active, reset to the previous
// value upon destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedModification_bool {
    pub ptr_: *mut bool,
    pub old_value_: bool,
}

impl rt::Destroy for ScopedModification_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedModification_bool) { ScopedModification_bool::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedModification_i32 {
    pub ptr_: *mut i32,
    pub old_value_: i32,
}

impl rt::Destroy for ScopedModification_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedModification_i32) { ScopedModification_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedModification_Mode {
    pub ptr_: *mut Parser_Mode,
    pub old_value_: Parser_Mode,
}

impl rt::Destroy for ScopedModification_Mode {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedModification_Mode) { ScopedModification_Mode::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedModification_PeelingStatus {
    pub ptr_: *mut LoopPeelingReducer_c5ed_PeelingStatus,
    pub old_value_: LoopPeelingReducer_c5ed_PeelingStatus,
}

impl rt::Destroy for ScopedModification_PeelingStatus {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedModification_PeelingStatus) { ScopedModification_PeelingStatus::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedModification_BasicBlock_ptr {
    pub ptr_: *mut *mut BasicBlock,
    pub old_value_: *mut BasicBlock,
}

impl rt::Destroy for ScopedModification_BasicBlock_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedModification_BasicBlock_ptr) { ScopedModification_BasicBlock_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedModification_NodeBase_ptr {
    pub ptr_: *mut *mut NodeBase,
    pub old_value_: *mut NodeBase,
}

impl rt::Destroy for ScopedModification_NodeBase_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedModification_NodeBase_ptr) { ScopedModification_NodeBase_ptr::dtor(this) }
}

impl ScopedModification_bool {
    #[inline]
    pub unsafe fn new(ptr: *mut bool, new_value: bool) -> Self {
        let this = Self { ptr_: ptr, old_value_: *ptr };
        *ptr = new_value;
        this
    }
}

impl ScopedModification_i32 {
    #[inline]
    pub unsafe fn new(ptr: *mut i32, new_value: i32) -> Self {
        let this = Self { ptr_: ptr, old_value_: *ptr };
        *ptr = new_value;
        this
    }
}

impl ScopedModification_Mode {
    #[inline]
    pub unsafe fn new(ptr: *mut Parser_Mode, new_value: Parser_Mode) -> Self {
        let this = Self { ptr_: ptr, old_value_: *ptr };
        *ptr = new_value;
        this
    }
}

impl ScopedModification_PeelingStatus {
    #[inline]
    pub unsafe fn new(
        ptr: *mut LoopPeelingReducer_c5ed_PeelingStatus,
        new_value: LoopPeelingReducer_c5ed_PeelingStatus,
    ) -> Self {
        let this = Self { ptr_: ptr, old_value_: *ptr };
        *ptr = new_value;
        this
    }
}

impl ScopedModification_BasicBlock_ptr {
    #[inline]
    pub unsafe fn new(ptr: *mut *mut BasicBlock, new_value: *mut BasicBlock) -> Self {
        let this = Self { ptr_: ptr, old_value_: *ptr };
        *ptr = new_value;
        this
    }
}

impl ScopedModification_NodeBase_ptr {
    #[inline]
    pub unsafe fn new(ptr: *mut *mut NodeBase, new_value: *mut NodeBase) -> Self {
        let this = Self { ptr_: ptr, old_value_: *ptr };
        *ptr = new_value;
        this
    }
}

impl ScopedModification_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).ptr_ = (*this).old_value_; }
}

impl ScopedModification_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).ptr_ = (*this).old_value_; }
}

impl ScopedModification_Mode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).ptr_ = (*this).old_value_; }
}

impl ScopedModification_PeelingStatus {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).ptr_ = (*this).old_value_; }
}

impl ScopedModification_BasicBlock_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).ptr_ = (*this).old_value_; }
}

impl ScopedModification_NodeBase_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).ptr_ = (*this).old_value_; }
}
