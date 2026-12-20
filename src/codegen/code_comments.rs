// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-comments.cc, src/codegen/code-comments.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__vector::vector::vector_CodeCommentEntry;
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_usize, V8_Fatal};
use crate::src::base::memory::base_ReadUnalignedValue_usize_28_77a81;
use crate::src::codegen::x64::assembler_x64::{Assembler, EnsureSpace};
use crate::src::common::globals::kUInt32Size;

pub const kOffsetToFirstCommentEntry: u8 = kUInt32Size as u8;

pub const kOffsetToPCOffset: u8 = 0;

pub const kOffsetToCommentSize: u8 = (kOffsetToPCOffset as i32 + kUInt32Size) as u8;

pub const kOffsetToCommentString: u8 = (kOffsetToCommentSize as i32 + kUInt32Size) as u8;

impl CodeCommentEntry {
    pub unsafe fn comment_length(this: *const Self) -> u32 {
        <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*this).comment).wrapping_add(1) as u32
    }

    pub unsafe fn size(this: *const Self) -> u32 {
        (kOffsetToCommentString as u32).wrapping_add(Self::comment_length(this))
    }
}

impl CodeCommentsIterator {
    pub unsafe fn ctor(this: *mut Self, code_comments_start: usize, code_comments_size: u32) {
        (*this).code_comments_start_ = code_comments_start;
        (*this).code_comments_size_ = code_comments_size;
        (*this).current_entry_ = code_comments_start.wrapping_add(kOffsetToFirstCommentEntry as usize);
    }

    pub unsafe fn size(this: *const Self) -> u32 { (*this).code_comments_size_ }

    pub unsafe fn GetComment(this: *const Self) -> *const i8 {
        let comment_string = (*this).current_entry_.wrapping_add(kOffsetToCommentString as usize) as *const i8;
        let _cmp = CmpEQImpl_usize(Self::GetCommentSize(this), rt::strlen(comment_string).wrapping_add(1));
        rt::check!(_cmp, V8_Fatal, c"GetCommentSize() == strlen(comment_string) + 1");
        comment_string
    }

    pub unsafe fn GetCommentSize(this: *const Self) -> u32 {
        base_ReadUnalignedValue_usize_28_77a81::<u32>(
            (*this).current_entry_.wrapping_add(kOffsetToCommentSize as usize),
        )
    }

    pub unsafe fn GetPCOffset(this: *const Self) -> u32 {
        base_ReadUnalignedValue_usize_28_77a81::<u32>((*this).current_entry_.wrapping_add(kOffsetToPCOffset as usize))
    }

    pub unsafe fn Next(this: *mut Self) {
        let v_1 = (kOffsetToCommentString as u32).wrapping_add(Self::GetCommentSize(this)) as usize;
        (*this).current_entry_ = (*this).current_entry_.wrapping_add(v_1);
    }

    pub unsafe fn HasCurrent(this: *const Self) -> bool {
        (*this).current_entry_ < (*this).code_comments_start_.wrapping_add(Self::size(this) as usize)
    }
}

impl CodeCommentsWriter {
    pub unsafe fn Emit(this: *mut Self, assm: *mut Assembler) {
        Assembler::dd(assm, Self::section_size(this));
        let mut i = vector_CodeCommentEntry::begin(&raw mut (*this).comments_);
        while !__Cr_op_eq_T_T_bc68b::<CodeCommentEntry>(i, vector_CodeCommentEntry::end(&raw mut (*this).comments_)) {
            Assembler::dd(assm, (*i.op_arrow()).pc_offset);
            Assembler::dd(assm, CodeCommentEntry::comment_length(i.op_arrow()));
            let range_1 = &raw mut (*i.op_arrow()).comment;
            for c in
                rt::values(<basic_string<i8>>::__Cr_begin_97e26(range_1).__i_, <basic_string<i8>>::end(range_1).__i_)
            {
                EnsureSpace::new(assm);
                Assembler::db(assm, c as u8);
            }
            Assembler::db(assm, 0);
            __wrap_iter::<*mut CodeCommentEntry>::__Cr_op_inc_0be8d(&raw mut i);
        }
    }

    pub unsafe fn Add(this: *mut Self, pc_offset: u32, comment: *mut basic_string<i8>) {
        let mut entry = rt::room!(CodeCommentEntry);
        entry.pc_offset = pc_offset;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut entry.comment, comment);
        let _entry = rt::guard(&raw mut entry);
        let v_1 = CodeCommentEntry::size(&raw const entry);
        (*this).byte_count_ = (*this).byte_count_.wrapping_add(v_1);
        vector_CodeCommentEntry::push_back_CodeCommentEntry_ref(&raw mut (*this).comments_, &raw mut entry);
    }

    pub unsafe fn entry_count(this: *const Self) -> usize {
        vector_CodeCommentEntry::size(&raw const (*this).comments_)
    }

    pub unsafe fn section_size(this: *const Self) -> u32 {
        (kOffsetToFirstCommentEntry as u32).wrapping_add((*this).byte_count_)
    }
}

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

impl rt::Destroy for CodeCommentEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeCommentEntry) { CodeCommentEntry::dtor(this) }
}

impl CodeCommentEntry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).pc_offset = (*p1).pc_offset;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).comment, &raw mut (*p1).comment);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).comment); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCommentsWriter {
    pub byte_count_: u32,
    pub comments_: vector_CodeCommentEntry,
}

impl CodeCommentsWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { byte_count_: 0, comments_: vector_CodeCommentEntry::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_CodeCommentEntry::__Cr_dtor_6ae62(&raw mut (*this).comments_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCommentsIterator {
    pub code_comments_start_: usize,
    pub code_comments_size_: u32,
    pub current_entry_: usize,
}
