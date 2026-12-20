// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/string-builder-multiline.h

use crate::lib::memory::{NewWith3T, allocator};
use crate::lib::ostream::ostream;
use crate::lib::vector::vector;
use crate::src::wasm::string_builder::{OnGrowth, StringBuilder};

/// Computes the number of decimal digits required to print {value}.
#[inline]
pub unsafe fn get_num_digits(value: u32) -> i32 {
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

rt::forward!(LabelInfo as NewWith3T<usize, usize, u32, (), ()>: new(line_number: usize, offset: usize, index_by_occurrence_order: u32) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiLineStringBuilder {
    pub base: StringBuilder,
    pub lines: vector<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>,
    pub pending_bytecode_offset: u32,
}

impl MultiLineStringBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::destroy(&raw mut (*this).lines);
        StringBuilder::destroy(this as *mut StringBuilder);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiLineStringBuilderLine {
    pub data: *const i8,
    pub len: usize,
    pub bytecode_offset: u32,
}

impl MultiLineStringBuilderLine {
    #[inline]
    pub unsafe fn new(d: *const i8, length: usize, bytecode_offset: u32) -> Self {
        Self { data: d, len: length, bytecode_offset }
    }
}

impl MultiLineStringBuilder {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StringBuilder::construct_with_on_growth(this as *mut StringBuilder, OnGrowth::KeepOldChunks);
        (*this).lines = vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::new();
        (*this).pending_bytecode_offset = 0;
    }

    #[inline]
    pub unsafe fn next_line(this: *mut Self, byte_offset: u32) {
        *StringBuilder::allocate(this as *mut StringBuilder, 1) = b'\n' as i8;
        let len = StringBuilder::length(this as *const StringBuilder);
        vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::emplace_back_5::<
            *const i8,
            usize,
            u32,
        >(
            &raw mut (*this).lines,
            StringBuilder::start(this as *const StringBuilder),
            len,
            (*this).pending_bytecode_offset,
        );
        StringBuilder::start_here(this as *mut StringBuilder);
        (*this).pending_bytecode_offset = byte_offset;
    }

    #[inline]
    pub unsafe fn line_number(this: *mut Self) -> usize {
        vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::size(&raw const (*this).lines)
    }

    #[inline]
    pub unsafe fn set_current_line_bytecode_offset(this: *mut Self, offset: u32) {
        (*this).pending_bytecode_offset = offset;
    }

    #[inline]
    pub unsafe fn current_line_bytecode_offset(this: *mut Self) -> u32 { (*this).pending_bytecode_offset }

    /// Label backpatching support. Parameters:
    /// {label}: Information about where to insert the label. Fields {line_number},
    /// {offset}, and {length} must already be populated; {start} will be populated
    /// with the location where the inserted label was written in memory. Note that
    /// this will become stale/invalid if the same line is patched again!
    /// {label_source}: Pointer to the characters forming the snippet that is to
    /// be inserted into the position described by {label}. The length of this
    /// snippet is passed in {label.length}.
    #[inline]
    pub unsafe fn patch_label(this: *mut Self, label: *mut LabelInfo, mut label_source: *const i8) {
        // Step 1: Patching a line makes it longer, and we can't grow it in-place
        // because it's boxed in, so allocate space for its patched copy.
        let l = vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::index_mut(
            &raw mut (*this).lines,
            (*label).line_number,
        );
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
        let v = cursor;
        cursor = v.add(1);
        *v = b' ' as i8;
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
    pub unsafe fn write_to(
        this: *mut Self,
        out: *mut ostream,
        print_offsets: bool,
        collect_offsets: *mut vector<u32, allocator<u32>>,
    ) {
        if StringBuilder::length(this as *const StringBuilder) != 0 {
            Self::next_line(this, 0);
        }
        if vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::size(&raw const (*this).lines)
            == 0
        {
            return;
        }
        if print_offsets {
            // The last offset is expected to be the largest. However, when callers
            // emit multiple snippets (such as wami's --single-wat mode), this is
            // not always true. Approximate detection of that case.
            let mut largest_offset =
                (*vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::back_mut(
                    &raw mut (*this).lines,
                ))
                .bytecode_offset;
            if (*vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::index_mut(
                &raw mut (*this).lines,
                0,
            ))
            .bytecode_offset
                > largest_offset
            {
                for l in rt::each(
                    vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::begin_mut(
                        &raw mut (*this).lines,
                    )
                    .__i,
                    vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::end_mut(
                        &raw mut (*this).lines,
                    )
                    .__i,
                ) {
                    if (*l).bytecode_offset > largest_offset {
                        largest_offset = (*l).bytecode_offset;
                    }
                }
            }
            let width = get_num_digits(largest_offset);
            // We could have used std::setw(width), but this is faster.
            let buf_size: i32 = 12; // Enough for any uint32 plus '|'.
            let mut buffer: [i8; 12] = [32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, b'|' as i8];
            let buffer_end = (&raw mut buffer as *mut i8).offset(buf_size as isize).sub(1);
            let buffer_start = buffer_end.offset((width as isize).wrapping_neg());
            let mut prev_offset: u32 = 0;
            for l in rt::each(
                vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::begin_mut(
                    &raw mut (*this).lines,
                )
                .__i,
                vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::end_mut(
                    &raw mut (*this).lines,
                )
                .__i,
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
                    *ptr = (b'0' as u32 + offset % 10) as i8;
                    offset /= 10;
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
        let first = vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::index_mut(
            &raw mut (*this).lines,
            0,
        ) as *const MultiLineStringBuilderLine;
        let mut last_start = (*first).data;
        let mut len = (*first).len;
        let mut i: usize = 1;
        while i < vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::size(
            &raw const (*this).lines,
        ) {
            let l = vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::index_mut(
                &raw mut (*this).lines,
                i,
            ) as *const MultiLineStringBuilderLine;
            if last_start.add(len) == (*l).data {
                len = len.wrapping_add((*l).len);
            } else {
                ostream::write(out, last_start, len as isize);
                last_start = (*l).data;
                len = (*l).len;
            }
            i += 1;
        }
        ostream::write(out, last_start, len as isize);
        if !collect_offsets.is_null() {
            vector::<u32, allocator<u32>>::reserve(
                collect_offsets,
                vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::size(
                    &raw const (*this).lines,
                ),
            );
            for l in rt::each(
                vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::begin_mut(
                    &raw mut (*this).lines,
                )
                .__i,
                vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::end_mut(
                    &raw mut (*this).lines,
                )
                .__i,
            ) {
                vector::<u32, allocator<u32>>::push_back_copy(collect_offsets, (*l).bytecode_offset);
            }
        }
    }

    #[inline]
    pub unsafe fn approximate_size_mb(this: *mut Self) -> usize {
        StringBuilder::approximate_size_mb(this as *mut StringBuilder)
    }
}

impl rt::Destroy for MultiLineStringBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiLineStringBuilder) { MultiLineStringBuilder::destroy(this) }
}

rt::forward!(MultiLineStringBuilderLine as NewWith3T<*const i8, usize, u32, (), ()>: new(d: *const i8, length: usize, bytecode_offset: u32) -> Self = Self::new);
