// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-register-frame-array.h

use crate::lib::__memory::uninitialized_algorithms::{uninitialized_fill_n_3a48, uninitialized_fill_n_6685};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_compilation_unit::{ContextScopeInfo, MaglevCompilationUnit};
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::zone::zone::Zone;

// Vector of values associated with a bytecode's register frame. Indexable by
// interpreter register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFrameArray_ContextScopeInfo {
    // Butterfly pointer for registers, pointing into the middle of a
    // Zone-allocated Node array.
    //                                        |
    //                                        v
    // [Parameters] [Unoptimized Frame Header] [Locals]
    pub frame_start_: *mut ContextScopeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFrameArray_ValueNode_ptr {
    // Butterfly pointer for registers, pointing into the middle of a
    // Zone-allocated Node array.
    //                                        |
    //                                        v
    // [Parameters] [Unoptimized Frame Header] [Locals]
    pub frame_start_: *mut *mut ValueNode,
}

impl RegisterFrameArray_ContextScopeInfo {
    #[inline]
    pub unsafe fn new(info: *const MaglevCompilationUnit) -> Self {
        let mut this = Self { frame_start_: std::ptr::null_mut::<ContextScopeInfo>() };
        // The first local is at index zero, parameters are behind it with
        // negative indices, and the unoptimized frame header is between the two,
        // so the entire frame state including parameters is the number of locals
        // and parameters, plus the number of slots between them.
        let frame_size_between_params_and_locals: i32 = 9;
        let size: i32 = (MaglevCompilationUnit::parameter_count(info) as i32)
            .wrapping_add(frame_size_between_params_and_locals)
            .wrapping_add(MaglevCompilationUnit::register_count(info));
        let frame = Zone::AllocateArray_ContextScopeInfo_bb0e(MaglevCompilationUnit::zone(info), size as usize);
        uninitialized_fill_n_6685(frame, size, &ContextScopeInfo::new());
        // Set frame_start_ to a "butterfly" pointer into the middle of the above
        // Zone-allocated array, so that locals start at zero.
        this.frame_start_ = frame
            .offset(MaglevCompilationUnit::parameter_count(info) as isize)
            .offset(frame_size_between_params_and_locals as isize);
        this
    }
}

impl RegisterFrameArray_ValueNode_ptr {
    #[inline]
    pub unsafe fn new(info: *const MaglevCompilationUnit) -> Self {
        let mut this = Self { frame_start_: std::ptr::null_mut::<*mut ValueNode>() };
        // The first local is at index zero, parameters are behind it with
        // negative indices, and the unoptimized frame header is between the two,
        // so the entire frame state including parameters is the number of locals
        // and parameters, plus the number of slots between them.
        let frame_size_between_params_and_locals: i32 = 9;
        let size: i32 = (MaglevCompilationUnit::parameter_count(info) as i32)
            .wrapping_add(frame_size_between_params_and_locals)
            .wrapping_add(MaglevCompilationUnit::register_count(info));
        let frame = Zone::AllocateArray_ValueNode_ptr_4166(MaglevCompilationUnit::zone(info), size as usize);
        uninitialized_fill_n_3a48(frame, size, &std::ptr::null_mut::<ValueNode>());
        // Set frame_start_ to a "butterfly" pointer into the middle of the above
        // Zone-allocated array, so that locals start at zero.
        this.frame_start_ = frame
            .offset(MaglevCompilationUnit::parameter_count(info) as isize)
            .offset(frame_size_between_params_and_locals as isize);
        this
    }
}

impl RegisterFrameArray_ContextScopeInfo {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, reg: Register) -> *mut ContextScopeInfo {
        (*this).frame_start_.offset(reg.index() as isize)
    }
}

impl RegisterFrameArray_ValueNode_ptr {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, reg: Register) -> *mut *mut ValueNode {
        (*this).frame_start_.offset(reg.index() as isize)
    }
}

impl RegisterFrameArray_ContextScopeInfo {
    #[inline]
    pub unsafe fn op_index_const(self, reg: Register) -> *const ContextScopeInfo {
        self.frame_start_.offset(reg.index() as isize)
    }
}

impl RegisterFrameArray_ValueNode_ptr {
    #[inline]
    pub unsafe fn op_index_const(self, reg: Register) -> *const *mut ValueNode {
        self.frame_start_.offset(reg.index() as isize)
    }
}
