// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/jump-table-info.cc, src/codegen/jump-table-info.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__vector::vector::vector_JumpTableInfoEntry;
use crate::src::base::memory::base_ReadUnalignedValue_usize_28_77a81;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{kInt32Size, kUInt32Size};
use rt::offset_of;

impl JumpTableInfoWriter {
    pub unsafe fn Add(this: *mut Self, pc_offset: u32, target: i32) {
        vector_JumpTableInfoEntry::emplace_back_u32_ref_i32_ref(&raw mut (*this).entries_, pc_offset, target);
    }

    pub unsafe fn entry_count(this: *const Self) -> usize {
        vector_JumpTableInfoEntry::size(&raw const (*this).entries_)
    }

    pub unsafe fn size_in_bytes(this: *const Self) -> u32 {
        Self::entry_count(this).wrapping_mul(JumpTableInfoEntry::kSize as usize) as u32
    }

    pub unsafe fn Emit(this: *mut Self, assm: *mut Assembler) {
        let mut i = vector_JumpTableInfoEntry::begin(&raw mut (*this).entries_);
        while !__Cr_op_eq_T_T_bc68b::<JumpTableInfoEntry>(i, vector_JumpTableInfoEntry::end(&raw mut (*this).entries_))
        {
            const { assert!(JumpTableInfoEntry::kPCOffsetSize == kUInt32Size) };
            Assembler::dd(assm, (*i.op_arrow()).pc_offset);
            const { assert!(JumpTableInfoEntry::kTargetSize == kInt32Size) };
            Assembler::dd(assm, (*i.op_arrow()).target as u32);
            const {
                assert!(
                    JumpTableInfoEntry::kSize == JumpTableInfoEntry::kPCOffsetSize + JumpTableInfoEntry::kTargetSize
                )
            };
            __wrap_iter::<*mut JumpTableInfoEntry>::__Cr_op_inc_0be8d(&raw mut i);
        }
    }
}

impl JumpTableInfoIterator {
    pub unsafe fn ctor(this: *mut Self, start: usize, size: u32) {
        (*this).start_ = start;
        (*this).size_ = size;
        (*this).cursor_ = (*this).start_;
    }

    pub unsafe fn GetPCOffset(this: *const Self) -> u32 {
        base_ReadUnalignedValue_usize_28_77a81::<u32>(
            (*this).cursor_.wrapping_add(offset_of!(JumpTableInfoEntry, pc_offset)),
        )
    }

    pub unsafe fn GetTarget(this: *const Self) -> i32 {
        base_ReadUnalignedValue_usize_28_77a81::<i32>(
            (*this).cursor_.wrapping_add(offset_of!(JumpTableInfoEntry, target)),
        )
    }

    pub unsafe fn Next(this: *mut Self) {
        (*this).cursor_ = (*this).cursor_.wrapping_add(JumpTableInfoEntry::kSize as usize);
    }

    pub unsafe fn HasCurrent(this: *const Self) -> bool {
        (*this).cursor_ < (*this).start_.wrapping_add((*this).size_ as usize)
    }
}

// The jump table info is a part of code metadata, used by the disassembler. The
// layout is:
//
// byte count       content
// ----------------------------------------------------------------
// [Inline array of JumpTableInfoEntry in increasing pc_offset order]
// ┌ 4              pc_offset of entry as uint32_t
// └ 4              target of entry as int32_t

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableInfoEntry {
    pub pc_offset: u32,
    pub target: i32,
}

impl JumpTableInfoEntry {
    #[inline]
    pub unsafe fn new(pc_offset: u32, target: i32) -> Self { Self { pc_offset, target } }

    pub const kPCOffsetSize: i32 = kUInt32Size;

    pub const kTargetSize: i32 = kInt32Size;

    pub const kSize: i32 = Self::kPCOffsetSize + Self::kTargetSize;
}

const _: () = assert!(size_of::<JumpTableInfoEntry>() == JumpTableInfoEntry::kSize as usize);

/// Used during codegen.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableInfoWriter {
    pub entries_: vector_JumpTableInfoEntry,
}

impl JumpTableInfoWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { entries_: vector_JumpTableInfoEntry::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_JumpTableInfoEntry::__Cr_dtor_6810b(&raw mut (*this).entries_); }
}

/// Used during disassembly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableInfoIterator {
    pub start_: usize,
    pub size_: u32,
    pub cursor_: usize,
}
