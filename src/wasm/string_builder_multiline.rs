// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/string-builder-multiline.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__vector::vector::{vector_BigO, vector_Line};
use crate::src::wasm::string_builder::StringBuilder;

/// Computes the number of decimal digits required to print {value}.
#[inline]
pub unsafe fn GetNumDigits(value: u32) -> i32 {
    let mut digits: i32 = 1;
    let mut compare: u32 = 10;
    while value >= compare {
        digits = digits.wrapping_add(1);
        compare = compare.wrapping_mul(10);
    }
    digits
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelInfo {
    pub name_section_index: u32,
    pub line_number: usize,
    pub offset: usize,
    pub start: *const i8,
    pub length: usize,
}

impl LabelInfo {
    #[inline]
    pub unsafe fn new(line_number: usize, offset: usize, index_by_occurrence_order: u32) -> Self {
        Self {
            name_section_index: index_by_occurrence_order,
            line_number,
            offset,
            start: std::ptr::null::<i8>(),
            length: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiLineStringBuilder {
    pub base: StringBuilder,
    pub lines_: vector_Line,
    pub pending_bytecode_offset_: u32,
}

impl rt::Destroy for MultiLineStringBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiLineStringBuilder) { MultiLineStringBuilder::dtor(this) }
}

impl MultiLineStringBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Line::__Cr_dtor_6810b(&raw mut (*this).lines_);
        StringBuilder::dtor(this as *mut StringBuilder);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StringBuilder::ctor_OnGrowth(this as *mut StringBuilder, StringBuilder::kKeepOldChunks);
        (*this).lines_ = vector_Line::new();
        (*this).pending_bytecode_offset_ = 0;
    }

    #[inline]
    pub unsafe fn NextLine(this: *mut Self, byte_offset: u32) {
        *StringBuilder::allocate(this as *mut StringBuilder, 1) = b'\n' as i8;
        let len = StringBuilder::length(this as *const StringBuilder);
        vector_Line::emplace_back_const_i8_ptr_usize_ref_u32_ref(
            &raw mut (*this).lines_,
            StringBuilder::start(this as *const StringBuilder),
            len,
            (*this).pending_bytecode_offset_,
        );
        StringBuilder::start_here(this as *mut StringBuilder);
        (*this).pending_bytecode_offset_ = byte_offset;
    }

    #[inline]
    pub unsafe fn line_number(this: *mut Self) -> usize { vector_Line::size(&raw const (*this).lines_) }

    #[inline]
    pub unsafe fn set_current_line_bytecode_offset(this: *mut Self, offset: u32) {
        (*this).pending_bytecode_offset_ = offset;
    }

    #[inline]
    pub unsafe fn current_line_bytecode_offset(this: *mut Self) -> u32 { (*this).pending_bytecode_offset_ }

    /// Label backpatching support. Parameters:
    /// {label}: Information about where to insert the label. Fields {line_number},
    /// {offset}, and {length} must already be populated; {start} will be populated
    /// with the location where the inserted label was written in memory. Note that
    /// this will become stale/invalid if the same line is patched again!
    /// {label_source}: Pointer to the characters forming the snippet that is to
    /// be inserted into the position described by {label}. The length of this
    /// snippet is passed in {label.length}.
    #[inline]
    pub unsafe fn PatchLabel(this: *mut Self, label: *mut LabelInfo, mut label_source: *const i8) {
        // Step 1: Patching a line makes it longer, and we can't grow it in-place
        // because it's boxed in, so allocate space for its patched copy.
        let l = vector_Line::op_index(&raw mut (*this).lines_, (*label).line_number);
        // +1 because we add a space before the label: "block" -> "block $label0",
        // "block i32" -> "block $label0 i32".
        let patched_length = (*l).len.wrapping_add((*label).length).wrapping_add(1);
        let patched_line: *mut i8;
        if StringBuilder::length(this as *const StringBuilder) == 0 {
            // No current unfinished line. Allocate the patched line as if it was
            // the next line.
            patched_line = StringBuilder::allocate(this as *mut StringBuilder, patched_length);
            StringBuilder::start_here(this as *mut StringBuilder);
        } else {
            // Shift the current unfinished line out of the way.
            // TODO(jkummerow): This approach ends up being O(n²) for a `br_table`
            // with `n` labels. If that ever becomes a problem, we could allocate a
            // separate new chunk for patched copies of old lines, then we wouldn't
            // need to shift the unfinished line around.
            let unfinished_start = StringBuilder::start(this as *const StringBuilder); // Remember the unfinished
            let unfinished_length = StringBuilder::length(this as *const StringBuilder); // line, and...
            StringBuilder::rewind_to_start(this as *mut StringBuilder); // ...free up its space.
            patched_line = StringBuilder::allocate(this as *mut StringBuilder, patched_length);
            // Write the unfinished line into its new location.
            StringBuilder::start_here(this as *mut StringBuilder);
            let new_location = StringBuilder::allocate(this as *mut StringBuilder, unfinished_length);
            rt::memmove(new_location as *mut rt::c_void, unfinished_start as *const rt::c_void, unfinished_length);
            if label_source >= unfinished_start && label_source < unfinished_start.add(unfinished_length) {
                label_source = new_location.offset(rt::ptr_diff(label_source, unfinished_start));
            }
        }
        // Step 2: Write the patched copy of the line to be patched.
        let mut cursor = patched_line;
        rt::memcpy(cursor as *mut rt::c_void, (*l).data as *const rt::c_void, (*label).offset);
        cursor = cursor.add((*label).offset);
        let v_1 = cursor;
        cursor = v_1.add(1);
        *v_1 = b' ' as i8;
        (*label).start = cursor;
        rt::memcpy(cursor as *mut rt::c_void, label_source as *const rt::c_void, (*label).length);
        cursor = cursor.add((*label).length);
        rt::memcpy(
            cursor as *mut rt::c_void,
            (*l).data.add((*label).offset) as *const rt::c_void,
            (*l).len.wrapping_sub((*label).offset),
        );
        (*l).data = patched_line;
        (*l).len = patched_length;
    }

    #[inline]
    pub unsafe fn WriteTo(this: *mut Self, out: *mut ostream, print_offsets: bool, collect_offsets: *mut vector_BigO) {
        if StringBuilder::length(this as *const StringBuilder) != 0 {
            Self::NextLine(this, 0);
        }
        if vector_Line::size(&raw const (*this).lines_) == 0 {
            return;
        }
        if print_offsets {
            // The last offset is expected to be the largest. However, when callers
            // emit multiple snippets (such as wami's --single-wat mode), this is
            // not always true. Approximate detection of that case.
            let mut largest_offset = (*vector_Line::back(&raw mut (*this).lines_)).bytecode_offset;
            if (*vector_Line::op_index(&raw mut (*this).lines_, 0)).bytecode_offset > largest_offset {
                for l in rt::each(
                    vector_Line::begin(&raw mut (*this).lines_).__i_,
                    vector_Line::end(&raw mut (*this).lines_).__i_,
                ) {
                    if (*l).bytecode_offset > largest_offset {
                        largest_offset = (*l).bytecode_offset;
                    }
                }
            }
            let width = GetNumDigits(largest_offset);
            // We could have used std::setw(width), but this is faster.
            let kBufSize: i32 = 12; // Enough for any uint32 plus '|'.
            let mut buffer: [i8; 12] = [32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, b'|' as i8];
            let buffer_end = (&raw mut buffer as *mut i8).offset(kBufSize as isize).sub(1);
            let buffer_start = buffer_end.offset((width as isize).wrapping_neg());
            let mut prev_offset: u32 = 0;
            for l in rt::each(
                vector_Line::begin(&raw mut (*this).lines_).__i_,
                vector_Line::end(&raw mut (*this).lines_).__i_,
            ) {
                let mut offset = (*l).bytecode_offset;
                // We usually encounter offsets in ascending order, so we can just
                // overwrite the previous value without clearing it first; unless we
                // just skipped to a new snippet with a smaller offset.
                if offset < prev_offset {
                    rt::memset(buffer_start as *mut rt::c_void, 32i32, width as usize);
                }
                prev_offset = offset;
                let mut ptr = buffer_end;
                loop {
                    ptr = ptr.sub(1);
                    *ptr = (b'0' as u32).wrapping_add(offset % 10) as i8;
                    offset = offset / 10;
                    if offset <= 0 {
                        break;
                    }
                }
                ostream::write(out, buffer_start, width.wrapping_add(1) as isize); // +1 for the '|'.
                ostream::write(out, (*l).data, (*l).len as isize);
            }
            return;
        }
        // In the name of speed, batch up lines that happen to be stored
        // consecutively.
        let first = vector_Line::op_index(&raw mut (*this).lines_, 0) as *const MultiLineStringBuilder_Line;
        let mut last_start = (*first).data;
        let mut len = (*first).len;
        let mut i: usize = 1;
        while i < vector_Line::size(&raw const (*this).lines_) {
            let l = vector_Line::op_index(&raw mut (*this).lines_, i) as *const MultiLineStringBuilder_Line;
            if last_start.add(len) == (*l).data {
                len = len.wrapping_add((*l).len);
            } else {
                ostream::write(out, last_start, len as isize);
                last_start = (*l).data;
                len = (*l).len;
            }
            i = i.wrapping_add(1);
        }
        ostream::write(out, last_start, len as isize);
        if !collect_offsets.is_null() {
            vector_BigO::__Cr_reserve_usize_4df19(collect_offsets, vector_Line::size(&raw const (*this).lines_));
            for l in rt::each(
                vector_Line::begin(&raw mut (*this).lines_).__i_,
                vector_Line::end(&raw mut (*this).lines_).__i_,
            ) {
                vector_BigO::__Cr_push_back_T_7444b(collect_offsets, (*l).bytecode_offset);
            }
        }
    }

    #[inline]
    pub unsafe fn ApproximateSizeMB(this: *mut Self) -> usize {
        StringBuilder::approximate_size_mb(this as *mut StringBuilder)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiLineStringBuilder_Line {
    pub data: *const i8,
    pub len: usize,
    pub bytecode_offset: u32,
}

impl MultiLineStringBuilder_Line {
    #[inline]
    pub unsafe fn new(d: *const i8, length: usize, bytecode_offset: u32) -> Self {
        Self { data: d, len: length, bytecode_offset }
    }
}
