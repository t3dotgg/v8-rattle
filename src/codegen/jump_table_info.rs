// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/jump-table-info.cc, src/codegen/jump-table-info.h

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::memory::read_unaligned_value;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{INT32_SIZE, UINT32_SIZE};
use crate::src::handles::handles::New;
use rt::offset_of;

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

    pub const PC_OFFSET_SIZE: i32 = UINT32_SIZE;

    pub const TARGET_SIZE: i32 = INT32_SIZE;

    pub const SIZE: i32 = Self::PC_OFFSET_SIZE + Self::TARGET_SIZE;
}

rt::forward!(JumpTableInfoEntry as New<u32, i32>: new(pc_offset: u32, target: i32) -> Self = Self::new);

const _: () = assert!(size_of::<JumpTableInfoEntry>() == JumpTableInfoEntry::SIZE as usize);

/// Used during codegen.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableInfoWriter {
    pub entries: vector<JumpTableInfoEntry, allocator<JumpTableInfoEntry>>,
}

impl JumpTableInfoWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { entries: vector::<JumpTableInfoEntry, allocator<JumpTableInfoEntry>>::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<JumpTableInfoEntry, allocator<JumpTableInfoEntry>>::destroy(&raw mut (*this).entries);
    }
}

/// Used during disassembly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableInfoIterator {
    pub start: usize,
    pub size: u32,
    pub cursor: usize,
}

impl JumpTableInfoWriter {
    pub unsafe fn add(this: *mut Self, pc_offset: u32, target: i32) {
        vector::<JumpTableInfoEntry, allocator<JumpTableInfoEntry>>::emplace_back::<u32, i32, *mut u32, *mut i32>(
            &raw mut (*this).entries,
            pc_offset,
            target,
        );
    }

    pub unsafe fn entry_count(this: *const Self) -> usize {
        vector::<JumpTableInfoEntry, allocator<JumpTableInfoEntry>>::size(&raw const (*this).entries)
    }

    pub unsafe fn size_in_bytes(this: *const Self) -> u32 {
        Self::entry_count(this).wrapping_mul(JumpTableInfoEntry::SIZE as usize) as u32
    }

    pub unsafe fn emit(this: *mut Self, assm: *mut Assembler) {
        let mut i = vector::<JumpTableInfoEntry, allocator<JumpTableInfoEntry>>::begin_mut(&raw mut (*this).entries);
        while !eq_wrap_iter::<JumpTableInfoEntry>(
            i,
            vector::<JumpTableInfoEntry, allocator<JumpTableInfoEntry>>::end_mut(&raw mut (*this).entries),
        ) {
            const { assert!(JumpTableInfoEntry::PC_OFFSET_SIZE == UINT32_SIZE) };
            Assembler::dd(assm, (*i.arrow()).pc_offset);
            const { assert!(JumpTableInfoEntry::TARGET_SIZE == INT32_SIZE) };
            Assembler::dd(assm, (*i.arrow()).target as u32);
            const {
                assert!(
                    JumpTableInfoEntry::SIZE == JumpTableInfoEntry::PC_OFFSET_SIZE + JumpTableInfoEntry::TARGET_SIZE
                )
            };
            __wrap_iter::<*mut JumpTableInfoEntry>::inc(&raw mut i);
        }
    }
}

impl JumpTableInfoIterator {
    pub unsafe fn construct(this: *mut Self, start: usize, size: u32) {
        (*this).start = start;
        (*this).size = size;
        (*this).cursor = (*this).start;
    }

    pub unsafe fn get_pc_offset(this: *const Self) -> u32 {
        read_unaligned_value::<u32>((*this).cursor.wrapping_add(offset_of!(JumpTableInfoEntry, pc_offset)))
    }

    pub unsafe fn get_target(this: *const Self) -> i32 {
        read_unaligned_value::<i32>((*this).cursor.wrapping_add(offset_of!(JumpTableInfoEntry, target)))
    }

    pub unsafe fn next(this: *mut Self) {
        (*this).cursor = (*this).cursor.wrapping_add(JumpTableInfoEntry::SIZE as usize);
    }

    pub unsafe fn has_current(this: *const Self) -> bool {
        (*this).cursor < (*this).start.wrapping_add((*this).size as usize)
    }
}
