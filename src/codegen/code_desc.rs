// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-desc.cc, src/codegen/code-desc.h

use crate::src::codegen::x64::assembler_x64::Assembler;
use rt::{Place as _, Ptr, Text as _};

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
    pub buffer: Ptr<u8>,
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
    pub unwinding_info: Ptr<u8>,
    pub unwinding_info_size: i32,
    pub origin: Ptr<Assembler>,
}

impl CodeDesc {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            buffer: Ptr::null(),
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
            unwinding_info: Ptr::null(),
            unwinding_info_size: 0,
            origin: Ptr::null(),
        }
    }

    /// TODO(jgruber,v8:11036): Remove these functions once CodeDesc fields have
    /// been made consistent with InstructionStream layout.
    #[inline]
    pub unsafe fn body_size(&self) -> i32 { self.instr_size.wrapping_add(self.unwinding_info_size) }

    #[inline]
    pub unsafe fn instruction_size(&self) -> i32 { self.safepoint_table_offset }

    #[inline]
    pub unsafe fn metadata_size(&self) -> i32 { self.body_size().wrapping_sub(self.instruction_size()) }

    #[inline]
    pub unsafe fn handler_table_offset_relative(&self) -> i32 {
        self.handler_table_offset.wrapping_sub(self.instruction_size())
    }

    #[inline]
    pub unsafe fn constant_pool_offset_relative(&self) -> i32 {
        self.constant_pool_offset.wrapping_sub(self.instruction_size())
    }

    #[inline]
    pub unsafe fn code_comments_offset_relative(&self) -> i32 {
        self.code_comments_offset.wrapping_sub(self.instruction_size())
    }

    #[inline]
    pub unsafe fn jump_table_info_offset_relative(&self) -> i32 {
        self.jump_table_info_offset.wrapping_sub(self.instruction_size())
    }

    #[inline]
    pub unsafe fn unwinding_info_offset_relative(&self) -> i32 {
        // TODO(jgruber,v8:11036): Remove this function once unwinding_info setup
        // is more consistent with other metadata tables.
        self.jump_table_info_offset_relative().wrapping_add(self.jump_table_info_size)
    }

    pub unsafe fn initialize(
        desc: Ptr<Self>,
        assembler: Ptr<Assembler>,
        safepoint_table_offset: i32,
        handler_table_offset: i32,
        constant_pool_offset: i32,
        code_comments_offset: i32,
        jump_table_info_offset: i32,
        reloc_info_offset: i32,
    ) {
        desc.m().buffer = assembler.buffer_start();
        desc.m().buffer_size = assembler.buffer_size();
        desc.m().instr_size = assembler.instruction_size();
        desc.m().jump_table_info_offset = jump_table_info_offset;
        desc.m().jump_table_info_size = desc.instr_size.wrapping_sub(jump_table_info_offset);
        desc.m().code_comments_offset = code_comments_offset;
        desc.m().code_comments_size = desc.jump_table_info_offset.wrapping_sub(code_comments_offset);
        desc.m().constant_pool_offset = constant_pool_offset;
        desc.m().constant_pool_size = desc.code_comments_offset.wrapping_sub(constant_pool_offset);
        desc.m().handler_table_offset = handler_table_offset;
        desc.m().handler_table_size = desc.constant_pool_offset.wrapping_sub(handler_table_offset);
        desc.m().safepoint_table_offset = safepoint_table_offset;
        desc.m().safepoint_table_size = desc.handler_table_offset.wrapping_sub(safepoint_table_offset);
        desc.m().reloc_offset = reloc_info_offset;
        desc.m().reloc_size = desc.buffer_size.wrapping_sub(reloc_info_offset);
        desc.m().unwinding_info_size = 0;
        desc.m().unwinding_info = Ptr::null();
        desc.m().origin = assembler;
    }
}
