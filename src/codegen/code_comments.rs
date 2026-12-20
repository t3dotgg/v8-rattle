// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-comments.cc, src/codegen/code-comments.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorCodeCommentEntry;
use crate::src::base::logging::{cmp_eq_impl_usize, v8_fatal};
use crate::src::base::memory::read_unaligned_value;
use crate::src::codegen::x64::assembler_x64::{Assembler, EnsureSpace};
use crate::src::common::globals::UINT32_SIZE;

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
    pub comment: basic_string<i8>,
}

impl CodeCommentEntry {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).pc_offset = (*p1).pc_offset;
        <basic_string<i8>>::construct_move(&raw mut (*this).comment, &raw mut (*p1).comment);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).comment); }
}

impl ConstructCopy<*mut CodeCommentEntry, 0, (), (), (), (), (), (), (), (), (), (), 0> for CodeCommentEntry {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { CodeCommentEntry::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for CodeCommentEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CodeCommentEntry::destroy(this) }
}

impl rt::Destroy for CodeCommentEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeCommentEntry) { CodeCommentEntry::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCommentsWriter {
    pub byte_count: u32,
    pub comments: VectorCodeCommentEntry,
}

impl CodeCommentsWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { byte_count: 0, comments: VectorCodeCommentEntry::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorCodeCommentEntry::destroy_2(&raw mut (*this).comments); }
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
    pub unsafe fn comment_length(this: *const Self) -> u32 {
        <basic_string<i8>>::size(&raw const (*this).comment).wrapping_add(1) as u32
    }

    pub unsafe fn size(this: *const Self) -> u32 {
        (OFFSET_TO_COMMENT_STRING as u32).wrapping_add(Self::comment_length(this))
    }
}

impl CodeCommentsIterator {
    pub unsafe fn construct(this: *mut Self, code_comments_start: usize, code_comments_size: u32) {
        (*this).code_comments_start = code_comments_start;
        (*this).code_comments_size = code_comments_size;
        (*this).current_entry = code_comments_start.wrapping_add(OFFSET_TO_FIRST_COMMENT_ENTRY as usize);
    }

    pub unsafe fn size(this: *const Self) -> u32 { (*this).code_comments_size }

    pub unsafe fn get_comment(this: *const Self) -> *const i8 {
        let comment_string = (*this).current_entry.wrapping_add(OFFSET_TO_COMMENT_STRING as usize) as *const i8;
        let _cmp = cmp_eq_impl_usize(Self::get_comment_size(this), rt::strlen(comment_string).wrapping_add(1));
        rt::check!(_cmp, v8_fatal, c"GetCommentSize() == strlen(comment_string) + 1");
        comment_string
    }

    pub unsafe fn get_comment_size(this: *const Self) -> u32 {
        read_unaligned_value::<u32>((*this).current_entry.wrapping_add(OFFSET_TO_COMMENT_SIZE as usize))
    }

    pub unsafe fn get_pc_offset(this: *const Self) -> u32 {
        read_unaligned_value::<u32>((*this).current_entry + OFFSET_TO_PC_OFFSET as usize)
    }

    pub unsafe fn next(this: *mut Self) {
        let v = (OFFSET_TO_COMMENT_STRING as u32).wrapping_add(Self::get_comment_size(this)) as usize;
        (*this).current_entry = (*this).current_entry.wrapping_add(v);
    }

    pub unsafe fn has_current(this: *const Self) -> bool {
        (*this).current_entry < (*this).code_comments_start.wrapping_add(Self::size(this) as usize)
    }
}

impl CodeCommentsWriter {
    pub unsafe fn emit(this: *mut Self, assm: *mut Assembler) {
        Assembler::dd(assm, Self::section_size(this));
        let mut i = VectorCodeCommentEntry::begin(&raw mut (*this).comments);
        while !eq_wrap_iter::<CodeCommentEntry>(i, VectorCodeCommentEntry::end(&raw mut (*this).comments)) {
            Assembler::dd(assm, (*i.arrow()).pc_offset);
            Assembler::dd(assm, CodeCommentEntry::comment_length(i.arrow()));
            let range = &raw mut (*i.arrow()).comment;
            for c in rt::values(<basic_string<i8>>::begin(range).__i, <basic_string<i8>>::end(range).__i) {
                EnsureSpace::new(assm);
                Assembler::db(assm, c as u8);
            }
            Assembler::db(assm, 0);
            __wrap_iter::<*mut CodeCommentEntry>::inc_2(&raw mut i);
        }
    }

    pub unsafe fn add(this: *mut Self, pc_offset: u32, comment: *mut basic_string<i8>) {
        let mut entry = rt::room!(CodeCommentEntry);
        entry.pc_offset = pc_offset;
        <basic_string<i8>>::construct_move(&raw mut entry.comment, comment);
        let _entry = rt::guard(&raw mut entry);
        let v = CodeCommentEntry::size(&raw const entry);
        (*this).byte_count = (*this).byte_count.wrapping_add(v);
        VectorCodeCommentEntry::push_back_move_move_3(&raw mut (*this).comments, &raw mut entry);
    }

    pub unsafe fn entry_count(this: *const Self) -> usize { VectorCodeCommentEntry::size(&raw const (*this).comments) }

    pub unsafe fn section_size(this: *const Self) -> u32 {
        (OFFSET_TO_FIRST_COMMENT_ENTRY as u32).wrapping_add((*this).byte_count)
    }
}
