// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/jump-table-info.cc, src/codegen/jump-table-info.h

use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::memory::read_unaligned_value;
use crate::src::base::small_vector::NewWithObject;
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{INT32_SIZE, UINT32_SIZE};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::NULL_ADDRESS};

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

rt::forward!(JumpTableInfoEntry as NewWithObject<u32, i32>: new(pc_offset: u32, target: i32) -> Self = Self::new);

const _: () = assert!(size_of::<JumpTableInfoEntry>() == JumpTableInfoEntry::SIZE as usize);

/// Used during codegen.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableInfoWriter {
    pub entries: vector<JumpTableInfoEntry, allocator<JumpTableInfoEntry>>,
}

impl JumpTableInfoWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { entries: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.entries.destroy(); }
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
    pub unsafe fn add(&self, pc_offset: u32, target: i32) {
        self.entries.emplace_back_with_2_args_3(pc_offset, target);
    }

    pub unsafe fn entry_count(&self) -> usize { self.entries.size() }

    pub unsafe fn size_in_bytes(&self) -> u32 {
        self.entry_count().wrapping_mul(JumpTableInfoEntry::SIZE as usize) as u32
    }

    pub unsafe fn emit(&self, assm: Ptr<Assembler>) {
        let i = self.entries.begin_mut();
        while !eq_wrap_iter(i, self.entries.end_mut()) {
            const { assert!(JumpTableInfoEntry::PC_OFFSET_SIZE == UINT32_SIZE) };
            assm.dd(i.pc_offset, RelocInfoMode::NO_INFO);
            const { assert!(JumpTableInfoEntry::TARGET_SIZE == INT32_SIZE) };
            assm.dd(i.target as u32, RelocInfoMode::NO_INFO);
            const {
                assert!(
                    JumpTableInfoEntry::SIZE == JumpTableInfoEntry::PC_OFFSET_SIZE + JumpTableInfoEntry::TARGET_SIZE
                )
            };
            i.inc();
        }
    }
}

impl JumpTableInfoIterator {
    pub unsafe fn construct(&self, start: usize, size: u32) {
        self.m().start = start;
        self.m().size = size;
        self.m().cursor = self.start;
        rt::dcheck!(NULL_ADDRESS != start);
    }

    pub unsafe fn get_pc_offset(&self) -> u32 {
        read_unaligned_value(self.cursor.wrapping_add(offset_of!(JumpTableInfoEntry, pc_offset)))
    }

    pub unsafe fn get_target(&self) -> i32 {
        read_unaligned_value(self.cursor.wrapping_add(offset_of!(JumpTableInfoEntry, target)))
    }

    pub unsafe fn next(&self) { self.m().cursor = self.cursor.wrapping_add(JumpTableInfoEntry::SIZE as usize); }

    pub unsafe fn has_current(&self) -> bool { self.cursor < self.start.wrapping_add(self.size as usize) }
}
