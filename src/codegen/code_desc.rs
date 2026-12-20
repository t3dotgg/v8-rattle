// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-desc.cc, src/codegen/code-desc.h

use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::x64::assembler_x64::Assembler;

impl CodeDesc {
    pub unsafe fn Initialize(
        desc: *mut Self,
        assembler: *mut Assembler,
        safepoint_table_offset: i32,
        handler_table_offset: i32,
        constant_pool_offset: i32,
        code_comments_offset: i32,
        jump_table_info_offset: i32,
        reloc_info_offset: i32,
    ) {
        (*desc).buffer = AssemblerBase::buffer_start(assembler as *const AssemblerBase);
        (*desc).buffer_size = AssemblerBase::buffer_size(assembler as *const AssemblerBase);
        (*desc).instr_size = AssemblerBase::instruction_size(assembler as *const AssemblerBase);
        (*desc).jump_table_info_offset = jump_table_info_offset;
        (*desc).jump_table_info_size = (*desc).instr_size.wrapping_sub(jump_table_info_offset);
        (*desc).code_comments_offset = code_comments_offset;
        (*desc).code_comments_size = (*desc).jump_table_info_offset.wrapping_sub(code_comments_offset);
        (*desc).constant_pool_offset = constant_pool_offset;
        (*desc).constant_pool_size = (*desc).code_comments_offset.wrapping_sub(constant_pool_offset);
        (*desc).handler_table_offset = handler_table_offset;
        (*desc).handler_table_size = (*desc).constant_pool_offset.wrapping_sub(handler_table_offset);
        (*desc).safepoint_table_offset = safepoint_table_offset;
        (*desc).safepoint_table_size = (*desc).handler_table_offset.wrapping_sub(safepoint_table_offset);
        (*desc).reloc_offset = reloc_info_offset;
        (*desc).reloc_size = (*desc).buffer_size.wrapping_sub(reloc_info_offset);
        (*desc).unwinding_info_size = 0;
        (*desc).unwinding_info = std::ptr::null_mut::<u8>();
        (*desc).origin = assembler;
    }
}

// A CodeDesc describes a buffer holding instructions and relocation
// information. The instructions start at the beginning of the buffer
// and grow forward, the relocation information starts at the end of
// the buffer and grows backward. Inlined metadata sections may exist
// at the end of the instructions.
//
//  |<--------------- buffer_size ----------------------------------->|
//  |<---------------- instr_size ------------->|      |<-reloc_size->|
//  |--------------+----------------------------+------+--------------|
//  | instructions |         data               | free |  reloc info  |
//  +--------------+----------------------------+------+--------------+

// TODO(jgruber): Add a single chokepoint for specifying the instruction area
// layout (i.e. the order of inlined metadata fields).
// TODO(jgruber): Systematically maintain inlined metadata offsets and sizes
// to simplify CodeDesc initialization.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeDesc {
    pub buffer: *mut u8,
    pub buffer_size: i32,
    // The instruction area contains executable code plus inlined metadata.
    pub instr_size: i32,
    // Metadata packed into the instructions area.
    pub safepoint_table_offset: i32,
    pub safepoint_table_size: i32,
    pub handler_table_offset: i32,
    pub handler_table_size: i32,
    pub constant_pool_offset: i32,
    pub constant_pool_size: i32,
    pub code_comments_offset: i32,
    pub code_comments_size: i32,
    pub jump_table_info_offset: i32,
    pub jump_table_info_size: i32,
    // Relocation info is located at the end of the buffer and not part of the
    // instructions area.
    pub reloc_offset: i32,
    pub reloc_size: i32,
    // Unwinding information.
    pub unwinding_info: *mut u8,
    pub unwinding_info_size: i32,
    pub origin: *mut Assembler,
}

impl CodeDesc {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            buffer: std::ptr::null_mut::<u8>(),
            buffer_size: 0,
            instr_size: 0,
            safepoint_table_offset: 0,
            safepoint_table_size: 0,
            handler_table_offset: 0,
            handler_table_size: 0,
            constant_pool_offset: 0,
            constant_pool_size: 0,
            code_comments_offset: 0,
            code_comments_size: 0,
            jump_table_info_offset: 0,
            jump_table_info_size: 0,
            reloc_offset: 0,
            reloc_size: 0,
            unwinding_info: std::ptr::null_mut::<u8>(),
            unwinding_info_size: 0,
            origin: std::ptr::null_mut::<Assembler>(),
        }
    }

    /// TODO(jgruber,v8:11036): Remove these functions once CodeDesc fields have
    /// been made consistent with InstructionStream layout.
    #[inline]
    pub unsafe fn body_size(this: *const Self) -> i32 { (*this).instr_size.wrapping_add((*this).unwinding_info_size) }

    #[inline]
    pub unsafe fn instruction_size(this: *const Self) -> i32 { (*this).safepoint_table_offset }

    #[inline]
    pub unsafe fn metadata_size(this: *const Self) -> i32 {
        Self::body_size(this).wrapping_sub(Self::instruction_size(this))
    }

    #[inline]
    pub unsafe fn handler_table_offset_relative(this: *const Self) -> i32 {
        (*this).handler_table_offset.wrapping_sub(Self::instruction_size(this))
    }

    #[inline]
    pub unsafe fn constant_pool_offset_relative(this: *const Self) -> i32 {
        (*this).constant_pool_offset.wrapping_sub(Self::instruction_size(this))
    }

    #[inline]
    pub unsafe fn code_comments_offset_relative(this: *const Self) -> i32 {
        (*this).code_comments_offset.wrapping_sub(Self::instruction_size(this))
    }

    #[inline]
    pub unsafe fn jump_table_info_offset_relative(this: *const Self) -> i32 {
        (*this).jump_table_info_offset.wrapping_sub(Self::instruction_size(this))
    }

    #[inline]
    pub unsafe fn unwinding_info_offset_relative(this: *const Self) -> i32 {
        // TODO(jgruber,v8:11036): Remove this function once unwinding_info setup
        // is more consistent with other metadata tables.
        Self::jump_table_info_offset_relative(this).wrapping_add((*this).jump_table_info_size)
    }
}
