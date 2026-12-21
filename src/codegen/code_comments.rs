// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-comments.cc, src/codegen/code-comments.h

use crate::include::v8_maybe::NewWithZone;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::v8_fatal;
use crate::src::base::memory::read_unaligned_value;
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::assembler_x64::{Assembler, EnsureSpace};
use crate::src::common::globals::UINT32_SIZE;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::NULL_ADDRESS};

// InstructionStream comments section layout:
// byte count              content
// ------------------------------------------------------------------------
// 4                       size as uint32_t (only for a check)
// [Inline array of CodeCommentEntry in increasing pc_offset order]
// ┌ 4                     pc_offset of entry as uint32_t
// ├ 4                     length of the comment including terminating '\0'
// └ <variable length>     characters of the comment including terminating '\0'

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCommentEntry {
    pub pc_offset: u32,
    pub comment: string,
}

impl CodeCommentEntry {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { pc_offset: other.pc_offset, comment: string::new_move(other.comment.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.comment.destroy(); }
}

rt::forward!(CodeCommentEntry as NewWithZone<Ptr<CodeCommentEntry>, false, (), (), (), false>: new(other: Ptr<CodeCommentEntry>) -> Self = Self::new_move);

impl rt::Destroy for CodeCommentEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeCommentEntry) { CodeCommentEntry::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCommentsWriter {
    pub byte_count: u32,
    pub comments: vector<CodeCommentEntry, allocator<CodeCommentEntry>>,
}

impl CodeCommentsWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { byte_count: 0, comments: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.comments.destroy_2(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCommentsIterator {
    pub code_comments_start: usize,
    pub code_comments_size: u32,
    pub current_entry: usize,
}

pub const OFFSET_TO_FIRST_COMMENT_ENTRY: u8 = UINT32_SIZE as u8;

pub const OFFSET_TO_PC_OFFSET: u8 = 0;

pub const OFFSET_TO_COMMENT_SIZE: u8 = OFFSET_TO_PC_OFFSET.wrapping_add(UINT32_SIZE as u8);

pub const OFFSET_TO_COMMENT_STRING: u8 = OFFSET_TO_COMMENT_SIZE.wrapping_add(UINT32_SIZE as u8);

impl CodeCommentEntry {
    pub unsafe fn comment_length(&self) -> u32 { self.comment.size().wrapping_add(1) as u32 }

    pub unsafe fn size(&self) -> u32 { (OFFSET_TO_COMMENT_STRING as u32).wrapping_add(self.comment_length()) }
}

impl CodeCommentsIterator {
    pub unsafe fn construct(&self, code_comments_start: usize, code_comments_size: u32) {
        self.m().code_comments_start = code_comments_start;
        self.m().code_comments_size = code_comments_size;
        self.m().current_entry = code_comments_start.wrapping_add(OFFSET_TO_FIRST_COMMENT_ENTRY as usize);
        rt::dcheck!(NULL_ADDRESS != code_comments_start);
        // DCHECK_IMPLIES(code_comments_size, code_comments_size ==
        //     base::ReadUnalignedValue<uint32_t>(code_comments_start));
    }

    pub unsafe fn size(&self) -> u32 { self.code_comments_size }

    pub unsafe fn get_comment(&self) -> Ptr<i8> {
        let comment_string = Ptr::new(self.current_entry.wrapping_add(OFFSET_TO_COMMENT_STRING as usize) as *mut i8);
        let _cmp = self.get_comment_size() as usize == rt::strlen(comment_string).wrapping_add(1);
        rt::check!(_cmp, v8_fatal, c"GetCommentSize() == strlen(comment_string) + 1");
        comment_string
    }

    pub unsafe fn get_comment_size(&self) -> u32 {
        read_unaligned_value(self.current_entry.wrapping_add(OFFSET_TO_COMMENT_SIZE as usize))
    }

    pub unsafe fn get_pc_offset(&self) -> u32 {
        read_unaligned_value(self.current_entry + OFFSET_TO_PC_OFFSET as usize)
    }

    pub unsafe fn next(&self) {
        let v = (OFFSET_TO_COMMENT_STRING as u32).wrapping_add(self.get_comment_size()) as usize;
        self.m().current_entry = self.current_entry.wrapping_add(v);
    }

    pub unsafe fn has_current(&self) -> bool {
        self.current_entry < self.code_comments_start.wrapping_add(self.size() as usize)
    }
}

impl CodeCommentsWriter {
    pub unsafe fn emit(&self, assm: Ptr<Assembler>) {
        assm.dd(self.section_size(), RelocInfoMode::NO_INFO);
        let i = self.comments.begin_mut();
        while !eq_wrap_iter(i, self.comments.end_mut()) {
            assm.dd(i.pc_offset, RelocInfoMode::NO_INFO);
            assm.dd(i.comment_length(), RelocInfoMode::NO_INFO);
            let range = i.comment.p();
            for c in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                EnsureSpace::new(assm);
                assm.db(c as u8);
            }
            assm.db(0);
            i.inc();
        }
    }

    pub unsafe fn add(&self, pc_offset: u32, comment: Ptr<string>) {
        rt::scoped!(CodeCommentEntry, entry = CodeCommentEntry { pc_offset, comment: string::new_move(comment) });
        let v = entry.size();
        self.m().byte_count = self.byte_count.wrapping_add(v);
        self.comments.push_back_move_2(entry.p());
    }

    pub unsafe fn entry_count(&self) -> usize { self.comments.size() }

    pub unsafe fn section_size(&self) -> u32 { (OFFSET_TO_FIRST_COMMENT_ENTRY as u32).wrapping_add(self.byte_count) }
}
