// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// UNICODE, INC. LICENSE AGREEMENT - DATA FILES AND SOFTWARE
//
// See Terms of Use <https://www.unicode.org/copyright.html>
// for definitions of Unicode Inc.'s Data Files and Software.
//
// NOTICE TO USER: Carefully read the following legal agreement.
// BY DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING UNICODE INC.'S
// DATA FILES ("DATA FILES"), AND/OR SOFTWARE ("SOFTWARE"),
// YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
// TERMS AND CONDITIONS OF THIS AGREEMENT.
// IF YOU DO NOT AGREE, DO NOT DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE
// THE DATA FILES OR SOFTWARE.
//
// COPYRIGHT AND PERMISSION NOTICE
//
// Copyright (c) 1991-2022 Unicode, Inc. All rights reserved.
// Distributed under the Terms of Use in https://www.unicode.org/copyright.html.
//
// Permission is hereby granted, free of charge, to any person obtaining
// a copy of the Unicode data files and any associated documentation
// (the "Data Files") or Unicode software and any associated documentation
// (the "Software") to deal in the Data Files or Software
// without restriction, including without limitation the rights to use,
// copy, modify, merge, publish, distribute, and/or sell copies of
// the Data Files or Software, and to permit persons to whom the Data Files
// or Software are furnished to do so, provided that either
// (a) this copyright and permission notice appear with all copies
// of the Data Files or Software, or
// (b) this copyright and permission notice appear in associated
// Documentation.
//
// THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF
// ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
// WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
// NONINFRINGEMENT OF THIRD PARTY RIGHTS.
// IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS
// NOTICE BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL
// DAMAGES, OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE,
// DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
// TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
// PERFORMANCE OF THE DATA FILES OR SOFTWARE.
//
// Except as contained in this notice, the name of a copyright holder
// shall not be used in advertising or otherwise to promote the sale,
// use or other dealings in these Data Files or Software without prior
// written authorization of the copyright holder.
//
// From third_party/libc++/src/include/__format/buffer.h, third_party/libc++/src/include/__format/extended_grapheme_cluster_table.h, third_party/libc++/src/include/__format/format_arg.h, third_party/libc++/src/include/__format/format_arg_store.h, third_party/libc++/src/include/__format/format_args.h, third_party/libc++/src/include/__format/format_context.h, third_party/libc++/src/include/__format/format_error.h, third_party/libc++/src/include/__format/format_functions.h, third_party/libc++/src/include/__format/format_parse_context.h, third_party/libc++/src/include/__format/format_string.h, third_party/libc++/src/include/__format/formatter_bool.h, third_party/libc++/src/include/__format/formatter_bool_impl.h, third_party/libc++/src/include/__format/formatter_char.h, third_party/libc++/src/include/__format/formatter_floating_point.h, third_party/libc++/src/include/__format/formatter_integer.h, third_party/libc++/src/include/__format/formatter_integral.h, third_party/libc++/src/include/__format/formatter_output.h, third_party/libc++/src/include/__format/formatter_pointer.h, third_party/libc++/src/include/__format/formatter_string.h, third_party/libc++/src/include/__format/indic_conjunct_break_table.h, third_party/libc++/src/include/__format/parser_std_format_spec.h, third_party/libc++/src/include/__format/parser_std_format_spec_data.h, third_party/libc++/src/include/__format/unicode.h, third_party/libc++/src/include/__format/width_estimation_table.h, third_party/libc++/src/include/__format/write_escaped.h

use crate::imports::{
    __libcpp_verbose_abort, construct_12, construct_copy_locale, to_chars, to_chars_f64, to_chars_f64_with_fmt,
    to_chars_f64_with_fmt_and_precision, to_chars_rtf80, to_chars_rtf80_with_fmt,
    to_chars_rtf80_with_fmt_and_precision, to_chars_with_fmt, to_chars_with_fmt_and_precision,
};
use crate::lib::{algorithm, charconv, type_traits};
use crate::lib::algorithm::{copy_n_str, fill_n, find_ptr, rotate};
use crate::lib::array::array;
use crate::lib::charconv::{
    ToCharsIntegral, __complement_usize, __hex_to_upper, chars_format, chars_format_, to_chars_with_base,
};
use crate::lib::compare::{CmpUnspecifiedParam, le_2, lt_strong_ordering_2};
use crate::lib::functional::{invoke, invoke_2, invoke_3};
use crate::lib::iterator::{
    Cmp, Sub, __wrap_iter, back_insert_iterator, begin_const, cmp, cmp_ptr, end_const, eq_reverse_iterator,
    eq_wrap_iter_wrap_iter, reverse_iterator, sub_wrap_iter, sub_wrap_iter_ptr_ptr___wrap_iter,
};
use crate::lib::locale_dir::{locale, numpunct};
use crate::lib::math::{isfinite, isfinite_f64, isfinite_rtf80, isnan, isnan_f64, isnan_rtf80};
use crate::lib::memory::{__allocate_at_least_ref_allocator, allocator, to_address};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseLocale, OptionalStorageBaseStringBasicString, OptionalStringBasicString, optional_2,
};
use crate::lib::string::{CharTraitsI8, add_move_str, basic_string};
use crate::lib::string_view::{New, basic_string_view, eq};
use crate::lib::type_traits::__to_unsigned_like_i32;
use crate::lib::utility::__libcpp_unreachable;
use crate::lib::variant::monostate;
use crate::src::base::container_utils;
use crate::src::base::small_vector::PushBack;
use crate::src::compiler::js_operator;
use crate::src::copies::lib::math::{signbit, signbit_f64};
use crate::test_::shared::copies::lib::math;
use crate::test_::shared::copies::lib::algorithm::{copy_n_i8, transform_i8_ptr, transform_i8_ptr___wrap_iter};
use crate::test_::shared::copies::lib::bit::countl_one;
use crate::test_::shared::copies::lib::charconv::__complement;
use crate::test_::shared::copies::lib::chrono::__statically_widen;
use crate::test_::shared::copies::lib::functional::{
    invoke_i32, invoke_i64, invoke_monostate, invoke_rtf80, invoke_u32, invoke_u64,
};
use crate::test_::shared::copies::lib::locale_dir::use_facet;
use crate::test_::shared::copies::lib::type_traits::__to_unsigned_like;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::lib::format::__create_format_arg;

/// A helper to limit the total size of code units written.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __max_output_size {
    pub __max_size: usize,
    /// The code units that would have been written if there was no limit.
    /// format_to_n returns this value.
    pub __code_units_written: usize,
}

impl __max_output_size {
    /// This function adjusts the size of a (bulk) write operations. It ensures the
    /// number of code units written by a __output_buffer never exceeds
    /// __max_size_ code units.
    #[inline]
    pub unsafe fn __write_request(this: *mut Self, __code_units: usize) -> usize {
        let result: usize = if (*this).__code_units_written < (*this).__max_size {
            __code_units.min((*this).__max_size.wrapping_sub((*this).__code_units_written))
        } else {
            0
        };
        (*this).__code_units_written = (*this).__code_units_written.wrapping_add(__code_units);
        result
    }
}

/// A "buffer" that handles writing to the proper iterator.
///
/// This helper is used together with the @ref back_insert_iterator to offer
/// type-erasure for the formatting functions. This reduces the number to
/// template instantiations.
///
/// The design is the following:
/// - There is an external object that connects the buffer to the output.
/// - This buffer object:
///   - inherits publicly from this class.
///   - has a static or dynamic buffer.
///   - has a static member function to make space in its buffer write
///     operations. This can be done by increasing the size of the internal
///     buffer or by writing the contents of the buffer to the output iterator.
///
///     This member function is a constructor argument, so its name is not
///     fixed. The code uses the name __prepare_write.
/// - The number of output code units can be limited by a __max_output_size
///   object. This is used in format_to_n This object:
///   - Contains the maximum number of code units to be written.
///   - Contains the number of code units that are requested to be written.
///     This number is returned to the user of format_to_n.
///   - The write functions call the object's __request_write member function.
///     This function:
///     - Updates the number of code units that are requested to be written.
///     - Returns the number of code units that can be written without
///       exceeding the maximum number of code units to be written.
///
/// Documentation for the buffer usage members:
/// - __ptr_
///   The start of the buffer.
/// - __capacity_
///   The number of code units that can be written. This means
///   [__ptr_, __ptr_ + __capacity_) is a valid range to write to.
/// - __size_
///   The number of code units written in the buffer. The next code unit will
///   be written at __ptr_ + __size_. This __size_ may NOT contain the total
///   number of code units written by the __output_buffer. Whether or not it
///   does depends on the sub-class used. Typically the total number of code
///   units written is not interesting. It is interesting for format_to_n which
///   has its own way to track this number.
///
/// Documentation for the modifying buffer operations:
/// The subclasses have a function with the following signature:
///
///   static void __prepare_write(
///     __output_buffer<_CharT>& __buffer, size_t __code_units);
///
/// This function is called when a write function writes more code units than
/// the buffer's available space. When an __max_output_size object is provided
/// the number of code units is the number of code units returned from
/// __max_output_size::__request_write function.
///
/// - The __buffer contains *this. Since the class containing this function
///   inherits from __output_buffer it's safe to cast it to the subclass being
///   used.
/// - The __code_units is the number of code units the caller will write + 1.
///   - This value does not take the available space of the buffer into account.
///   - The push_back function is more efficient when writing before resizing,
///     this means the buffer should always have room for one code unit. Hence
///     the + 1 is the size.
/// - When the function returns there is room for at least one additional code
///   unit. There is no requirement there is room for __code_units code units:
///   - The class has some "bulk" operations. For example, __copy which copies
///     the contents of a basic_string_view to the output. If the sub-class has
///     a fixed size buffer the size of the basic_string_view may be larger
///     than the buffer. In that case it's impossible to honor the requested
///     size.
///   - When the buffer has room for at least one code unit the function may be
///     a no-op.
/// - When the function makes space for more code units it uses one for these
///   functions to signal the change:
///   - __buffer_flushed()
///     - This function is typically used for a fixed sized buffer.
///     - The current contents of [__ptr_, __ptr_ + __size_) have been
///       processed.
///     - __ptr_ remains unchanged.
///     - __capacity_ remains unchanged.
///     - __size_ will be set to 0.
///   - __buffer_moved(_CharT* __ptr, size_t __capacity)
///     - This function is typically used for a dynamic sized buffer. There the
///       location of the buffer changes due to reallocations.
///     - __ptr_ will be set to __ptr. (This value may be the old value of
///       __ptr_).
///     - __capacity_ will be set to __capacity. (This value may be the old
///       value of __capacity_).
///     - __size_ remains unchanged,
///     - The range [__ptr, __ptr + __size_) contains the original data of the
///       range [__ptr_, __ptr_ + __size_).
///
/// The push_back function expects a valid buffer and a capacity of at least 1.
/// This means:
/// - The class is constructed with a valid buffer,
/// - __buffer_moved is called with a valid buffer is used before the first
///   write operation,
/// - no write function is ever called, or
/// - the class is constructed with a __max_output_size object with __max_size 0.
///
/// The latter option allows formatted_size to use the output buffer without
/// ever writing anything to the buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __output_buffer {
    pub __ptr: *mut i8,
    pub __capacity: usize,
    pub __size: usize,
    pub __prepare_write: Option<unsafe fn(*mut __output_buffer, usize)>,
    pub __max_output_size: *mut __max_output_size,
}

impl __output_buffer {
    #[inline]
    pub unsafe fn new(
        __ptr: *mut i8,
        __capacity: usize,
        __function: Option<unsafe fn(*mut Self, usize)>,
        __max_output_size: *mut __max_output_size,
    ) -> Self {
        Self { __ptr, __capacity, __size: 0, __prepare_write: __function, __max_output_size }
    }

    #[inline]
    pub unsafe fn __buffer_moved(this: *mut Self, __ptr: *mut i8, __capacity: usize) {
        (*this).__ptr = __ptr;
        (*this).__capacity = __capacity;
    }

    #[inline]
    pub unsafe fn __make_output_iterator(this: *mut Self) -> back_insert_iterator<Self> {
        back_insert_iterator::<Self>::new(this)
    }

    /// Used in std::back_insert_iterator.
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __c: i8) {
        if !(*this).__max_output_size.is_null() && __max_output_size::__write_request((*this).__max_output_size, 1) == 0
        {
            return;
        }
        *(*this).__ptr.add({
            let v = (*this).__size;
            (*this).__size = v.wrapping_add(1);
            v
        }) = __c;
        // Profiling showed flushing after adding is more efficient than flushing
        // when entering the function.
        if (*this).__size == (*this).__capacity {
            Self::__prepare_write(this, 0);
        }
    }

    /// Copies the input __str to the buffer.
    ///
    /// Since some of the input is generated by std::to_chars, there needs to be a
    /// conversion when _CharT is wchar_t.
    #[inline]
    pub unsafe fn __copy(this: *mut Self, __str: basic_string_view<i8, CharTraitsI8>) {
        // When the underlying iterator is a simple iterator the __capacity_ is
        // infinite. For a string or container back_inserter it isn't. This means
        // that adding a large string to the buffer can cause some overhead. In that
        // case a better approach could be:
        // - flush the buffer
        // - container.append(__str.begin(), __str.end());
        // The same holds true for the fill.
        // For transform it might be slightly harder, however the use case for
        // transform is slightly less common; it converts hexadecimal values to
        // upper case. For integral these strings are short.
        // TODO FMT Look at the improvements above.
        let mut n = __str.size();
        if !(*this).__max_output_size.is_null() {
            n = __max_output_size::__write_request((*this).__max_output_size, n);
            if n == 0 {
                return;
            }
        }
        let mut first = __str.data();
        loop {
            Self::__prepare_write(this, n);
            let chunk = n.min(Self::__available(this));
            copy_n_str::<i8>(first, chunk, (*this).__ptr.add((*this).__size));
            (*this).__size = (*this).__size.wrapping_add(chunk);
            first = first.add(chunk);
            n = n.wrapping_sub(chunk);
            if n == 0 {
                break;
            }
        }
    }

    /// A std::transform wrapper.
    ///
    /// Like @ref __copy it may need to do type conversion.
    #[inline]
    pub unsafe fn __transform(
        this: *mut Self,
        mut __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __operation: Option<unsafe fn(i8) -> i8>,
    ) {
        let mut n = sub_wrap_iter_ptr_ptr___wrap_iter::<i8>(__last, __first) as usize;
        if !(*this).__max_output_size.is_null() {
            n = __max_output_size::__write_request((*this).__max_output_size, n);
            if n == 0 {
                return;
            }
        }
        loop {
            Self::__prepare_write(this, n);
            let chunk = n.min(Self::__available(this));
            transform_i8_ptr___wrap_iter(
                __first,
                __first.add(chunk as isize),
                (*this).__ptr.add((*this).__size),
                __operation,
            );
            (*this).__size = (*this).__size.wrapping_add(chunk);
            __wrap_iter::<*mut i8>::add_assign(&raw mut __first, chunk as isize);
            n = n.wrapping_sub(chunk);
            if n == 0 {
                break;
            }
        }
    }

    /// A \c fill_n wrapper.
    #[inline]
    pub unsafe fn __fill(this: *mut Self, mut __n: usize, __value: i8) {
        if !(*this).__max_output_size.is_null() {
            __n = __max_output_size::__write_request((*this).__max_output_size, __n);
            if __n == 0 {
                return;
            }
        }
        loop {
            Self::__prepare_write(this, __n);
            let chunk = __n.min(Self::__available(this));
            fill_n::<*mut i8, usize, i8>((*this).__ptr.add((*this).__size), chunk, &raw const __value);
            (*this).__size = (*this).__size.wrapping_add(chunk);
            __n = __n.wrapping_sub(chunk);
            if __n == 0 {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn __available(this: *const Self) -> usize { (*this).__capacity.wrapping_sub((*this).__size) }

    #[inline]
    pub unsafe fn __prepare_write(this: *mut Self, mut __code_units: usize) {
        // Always have space for one additional code unit. This is a precondition of the push_back function.
        __code_units = __code_units.wrapping_add(1);
        if Self::__available(this) < __code_units {
            rt::known((*this).__prepare_write)(this, __code_units.wrapping_add(1));
        }
    }
}

impl PushBack<i8, 0> for __output_buffer {
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, __c: i8) { __output_buffer::push_back(this, __c) }
}

/// A dynamically growing buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocating_buffer {
    pub base: __output_buffer,
    pub __small_buffer: [i8; 256],
    pub __ptr: *mut i8,
}

impl __allocating_buffer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Self::construct_with_max_output_size(this, std::ptr::null_mut::<__max_output_size>());
    }

    #[inline]
    pub unsafe fn construct_with_max_output_size(this: *mut Self, __max_output_size: *mut __max_output_size) {
        *(this as *mut __output_buffer) = __output_buffer::new(
            &raw mut (*this).__small_buffer as *mut i8,
            256,
            Some(Self::__prepare_write_i8),
            __max_output_size,
        );
        (*this).__ptr = &raw mut (*this).__small_buffer as *mut i8;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).__ptr != &raw mut (*this).__small_buffer as *mut i8 {
            allocator::<i8>::deallocate(
                &mut rt::zeroed!(allocator<i8>),
                (*this).__ptr,
                __output_buffer::__capacity(this as *const __output_buffer),
            );
        }
    }

    #[inline]
    pub unsafe fn __view(this: *mut Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8>::with_s(
            (*this).__ptr,
            __output_buffer::__size(this as *const __output_buffer),
        )
    }

    #[inline]
    pub unsafe fn __grow_buffer(this: *mut Self, __capacity: usize) {
        if __capacity < 256 {
            return;
        }
        // _CharT is an implicit lifetime type so can be used without explicit
        // construction or destruction.
        let mut alloc_ = rt::room!(allocator<i8>);
        let result = __allocate_at_least_ref_allocator::<i8>(&raw mut alloc_, __capacity);
        copy_n_i8((*this).__ptr, __output_buffer::__size(this as *const __output_buffer), result.ptr);
        if (*this).__ptr != &raw mut (*this).__small_buffer as *mut i8 {
            allocator::<i8>::deallocate(
                &raw mut alloc_,
                (*this).__ptr,
                __output_buffer::__capacity(this as *const __output_buffer),
            );
        }
        (*this).__ptr = result.ptr;
        __output_buffer::__buffer_moved(this as *mut __output_buffer, (*this).__ptr, result.count);
    }

    #[inline]
    pub unsafe fn __prepare_write(this: *mut Self, __size_hint: usize) {
        Self::__grow_buffer(
            this,
            __output_buffer::__capacity(this as *const __output_buffer)
                .wrapping_add(__size_hint)
                .max(rt::f64_to_usize(__output_buffer::__capacity(this as *const __output_buffer) as f64 * 1.6)),
        );
    }

    #[inline]
    pub unsafe fn __prepare_write_i8(__buffer: *mut __output_buffer, __size_hint: usize) {
        Self::__prepare_write(__buffer as *mut Self, __size_hint);
    }
}

impl rt::Destroy for __allocating_buffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocating_buffer) { __allocating_buffer::destroy(this) }
}

pub type __property = u8;
pub mod __property_ {
    /// Values generated from the data files.
    pub const __CR: u8 = 0;
    pub const CONTROL: u8 = 1;
    pub const EXTEND: u8 = 2;
    pub const EXTENDED_PICTOGRAPHIC: u8 = 3;
    pub const __L: u8 = 4;
    pub const __LF: u8 = 5;
    pub const __LV: u8 = 6;
    pub const __LVT: u8 = 7;
    pub const PREPEND: u8 = 8;
    pub const REGIONAL_INDICATOR: u8 = 9;
    pub const SPACING_MARK: u8 = 10;
    pub const __T: u8 = 11;
    pub const __V: u8 = 12;
    pub const __ZWJ: u8 = 13;
    // The properies below aren't stored in the "database".

    /// Text position properties.
    pub const SOT: u8 = 14;
    pub const EOT: u8 = 15;
    /// The code unit has none of above properties.
    pub const NONE: u8 = 16;
}

/// The entries of the extended grapheme cluster bondary property table.
///
/// The data is generated from
/// - https://www.unicode.org/Public/UCD/latest/ucd/auxiliary/GraphemeBreakProperty.txt
/// - https://www.unicode.org/Public/UCD/latest/ucd/emoji/emoji-data.txt
///
/// The data has 3 values
/// - bits [0, 3] The property. One of the values generated from the datafiles
///   of \ref __property
/// - bits [4, 10] The size of the range.
/// - bits [11, 31] The lower bound code point of the range. The upper bound of
///   the range is lower bound + size.
///
/// The 7 bits for the size allow a maximum range of 128 elements. Some ranges
/// in the Unicode tables are larger. They are stored in multiple consecutive
/// ranges in the data table. An alternative would be to store the sizes in a
/// separate 16-bit value. The original MSVC STL code had such an approach, but
/// this approach uses less space for the data and is about 4% faster in the
/// following benchmark.
/// libcxx/benchmarks/std_format_spec_string_unicode.bench.cpp
/// clang-format off
pub static ENTRIES: rt::Const<[u32; 1501]> = rt::Const::new([
    145, 20485, 22545, 26624, 28945, 260609, 346115, 354305, 356355, 1574642, 2365538, 2919106, 3012610, 3016722,
    3022866, 3028994, 3145816, 3178658, 3203073, 3299650, 3375106, 3584098, 3598344, 3602514, 3618834, 3625010,
    3700744, 3704834, 3768738, 4010146, 4151426, 4188162, 4239410, 4249730, 4270114, 4278338, 4376610, 4489240,
    4503682, 4608370, 4657160, 4659698, 4724746, 4837378, 4839434, 4841474, 4845610, 4851826, 4868154, 4876290,
    4878362, 4884578, 4919314, 4982786, 4984858, 5103618, 5107714, 5109786, 5113906, 5126170, 5134362, 5138434,
    5158914, 5181458, 5238786, 5244946, 5249034, 5365762, 5369898, 5376018, 5388306, 5396514, 5408770, 5472274,
    5482498, 5507090, 5511178, 5627906, 5632042, 5638210, 5650450, 5654538, 5658650, 5662722, 5705746, 5754962,
    5769218, 5771290, 5890050, 5894162, 5898250, 5900338, 5912602, 5920794, 5924866, 5941282, 5967890, 6033410,
    6156290, 6158346, 6160386, 6162458, 6172714, 6180906, 6187010, 6207490, 6291458, 6293546, 6299650, 6414338,
    6418466, 6424634, 6434850, 6443058, 6465554, 6492178, 6555650, 6557722, 6676482, 6680586, 6682642, 6686730,
    6688770, 6690842, 6696994, 6705202, 6727698, 6754322, 6789130, 6815762, 6819866, 6936594, 6942722, 6944794,
    6948914, 6959146, 6967338, 6973442, 6975496, 6993922, 7016466, 7079938, 7082010, 7229442, 7239682, 7241754,
    7245858, 7254018, 7258218, 7272450, 7311386, 7440386, 7444490, 7446626, 7485554, 7702530, 7706634, 7708802,
    7749730, 7913490, 7972866, 7976962, 7981058, 7991322, 8095954, 8124426, 8126530, 8138770, 8153250, 8178226,
    8269826, 8480818, 8488970, 8491090, 8505362, 8509466, 8513554, 8564762, 8568850, 8581154, 8620082, 8654850,
    8658954, 8661010, 8677378, 8710146, 8914420, 9110652, 9258363, 10151970, 12095538, 12161058, 12226578, 12292114,
    12427282, 12431370, 12433506, 12447866, 12464130, 12466202, 12470434, 12511234, 12605474, 12611585, 12613634,
    12855314, 12929026, 13172770, 13178938, 13187090, 13191210, 13205530, 13209602, 13211738, 13223970, 13678610,
    13682714, 13686786, 13805578, 13807618, 13809674, 13811810, 13828098, 13832194, 13838450, 13854810, 13867154,
    13891586, 13992418, 14155826, 14163978, 14262418, 14282810, 14290978, 14375042, 14417938, 14422026, 14485514,
    14487602, 14495770, 14499922, 14626818, 14628874, 14630930, 14635050, 14641154, 14643210, 14645314, 14753914,
    14770290, 14786586, 14790674, 15106082, 15114434, 15140874, 15143010, 15165442, 15179778, 15185930, 15187986,
    15598578, 16799745, 16801794, 16803853, 16805905, 16859233, 16900099, 16926723, 16974065, 17203714, 17371139,
    17418243, 17604691, 17647635, 18403347, 18432003, 18628611, 18774019, 18827427, 18858019, 19271683, 19746835,
    19771395, 19791875, 19912755, 19923027, 19937459, 19965715, 20219731, 20463779, 20488195, 20492291, 20506627,
    20514819, 20529155, 20551699, 20586499, 20592643, 20602883, 20606979, 20617251, 20625411, 20650051, 20752419,
    20776963, 20807683, 20838403, 21602323, 22554659, 22599699, 22708227, 22718467, 23558178, 23853058, 24052210,
    25251922, 25264131, 25290755, 25479186, 26523651, 26527747, 87259186, 87269522, 87355410, 87523346, 88084482,
    88092674, 88102914, 88152090, 88156178, 88160266, 88170498, 88342554, 88449274, 88481810, 88539410, 88602626,
    88682610, 88750242, 88772618, 88774658, 88801732, 88866850, 88872970, 88971266, 88973338, 88977458, 88985626,
    88989714, 88993818, 88997890, 89073666, 89213010, 89225242, 89229330, 89233434, 89237522, 89266178, 89284610,
    89286666, 89382914, 89489410, 89493538, 89503762, 89518098, 89524226, 89610250, 89612306, 89616410, 89630730,
    89632770, 90118170, 90122242, 90124314, 90128386, 90130458, 90136586, 90138626, 90177542, 90180007, 90234886,
    90237351, 90292230, 90294695, 90349574, 90352039, 90406918, 90409383, 90464262, 90466727, 90521606, 90524071,
    90578950, 90581415, 90636294, 90638759, 90693638, 90696103, 90750982, 90753447, 90808326, 90810791, 90865670,
    90868135, 90923014, 90925479, 90980358, 90982823, 91037702, 91040167, 91095046, 91097511, 91152390, 91154855,
    91209734, 91212199, 91267078, 91269543, 91324422, 91326887, 91381766, 91384231, 91439110, 91441575, 91496454,
    91498919, 91553798, 91556263, 91611142, 91613607, 91668486, 91670951, 91725830, 91728295, 91783174, 91785639,
    91840518, 91842983, 91897862, 91900327, 91955206, 91957671, 92012550, 92015015, 92069894, 92072359, 92127238,
    92129703, 92184582, 92187047, 92241926, 92244391, 92299270, 92301735, 92356614, 92359079, 92413958, 92416423,
    92471302, 92473767, 92528646, 92531111, 92585990, 92588455, 92643334, 92645799, 92700678, 92703143, 92758022,
    92760487, 92815366, 92817831, 92872710, 92875175, 92930054, 92932519, 92987398, 92989863, 93044742, 93047207,
    93102086, 93104551, 93159430, 93161895, 93216774, 93219239, 93274118, 93276583, 93331462, 93333927, 93388806,
    93391271, 93446150, 93448615, 93503494, 93505959, 93560838, 93563303, 93618182, 93620647, 93675526, 93677991,
    93732870, 93735335, 93790214, 93792679, 93847558, 93850023, 93904902, 93907367, 93962246, 93964711, 94019590,
    94022055, 94076934, 94079399, 94134278, 94136743, 94191622, 94194087, 94248966, 94251431, 94306310, 94308775,
    94363654, 94366119, 94420998, 94423463, 94478342, 94480807, 94535686, 94538151, 94593030, 94595495, 94650374,
    94652839, 94707718, 94710183, 94765062, 94767527, 94822406, 94824871, 94879750, 94882215, 94937094, 94939559,
    94994438, 94996903, 95051782, 95054247, 95109126, 95111591, 95166470, 95168935, 95223814, 95226279, 95281158,
    95283623, 95338502, 95340967, 95395846, 95398311, 95453190, 95455655, 95510534, 95512999, 95567878, 95570343,
    95625222, 95627687, 95682566, 95685031, 95739910, 95742375, 95797254, 95799719, 95854598, 95857063, 95911942,
    95914407, 95969286, 95971751, 96026630, 96029095, 96083974, 96086439, 96141318, 96143783, 96198662, 96201127,
    96256006, 96258471, 96313350, 96315815, 96370694, 96373159, 96428038, 96430503, 96485382, 96487847, 96542726,
    96545191, 96600070, 96602535, 96657414, 96659879, 96714758, 96717223, 96772102, 96774567, 96829446, 96831911,
    96886790, 96889255, 96944134, 96946599, 97001478, 97003943, 97058822, 97061287, 97116166, 97118631, 97173510,
    97175975, 97230854, 97233319, 97288198, 97290663, 97345542, 97348007, 97402886, 97405351, 97460230, 97462695,
    97517574, 97520039, 97574918, 97577383, 97632262, 97634727, 97689606, 97692071, 97746950, 97749415, 97804294,
    97806759, 97861638, 97864103, 97918982, 97921447, 97976326, 97978791, 98033670, 98036135, 98091014, 98093479,
    98148358, 98150823, 98205702, 98208167, 98263046, 98265511, 98320390, 98322855, 98377734, 98380199, 98435078,
    98437543, 98492422, 98494887, 98549766, 98552231, 98607110, 98609575, 98664454, 98666919, 98721798, 98724263,
    98779142, 98781607, 98836486, 98838951, 98893830, 98896295, 98951174, 98953639, 99008518, 99010983, 99065862,
    99068327, 99123206, 99125671, 99180550, 99183015, 99237894, 99240359, 99295238, 99297703, 99352582, 99355047,
    99409926, 99412391, 99467270, 99469735, 99524614, 99527079, 99581958, 99584423, 99639302, 99641767, 99696646,
    99699111, 99753990, 99756455, 99811334, 99813799, 99868678, 99871143, 99926022, 99928487, 99983366, 99985831,
    100040710, 100043175, 100098054, 100100519, 100155398, 100157863, 100212742, 100215207, 100270086, 100272551,
    100327430, 100329895, 100384774, 100387239, 100442118, 100444583, 100499462, 100501927, 100556806, 100559271,
    100614150, 100616615, 100671494, 100673959, 100728838, 100731303, 100786182, 100788647, 100843526, 100845991,
    100900870, 100903335, 100958214, 100960679, 101015558, 101018023, 101072902, 101075367, 101130246, 101132711,
    101187590, 101190055, 101244934, 101247399, 101302278, 101304743, 101359622, 101362087, 101416966, 101419431,
    101474310, 101476775, 101531654, 101534119, 101588998, 101591463, 101646342, 101648807, 101703686, 101706151,
    101761030, 101763495, 101818374, 101820839, 101875718, 101878183, 101933062, 101935527, 101990406, 101992871,
    102047750, 102050215, 102105094, 102107559, 102162438, 102164903, 102219782, 102222247, 102277126, 102279591,
    102334470, 102336935, 102391814, 102394279, 102449158, 102451623, 102506502, 102508967, 102563846, 102566311,
    102621190, 102623655, 102678534, 102680999, 102735878, 102738343, 102793222, 102795687, 102850566, 102853031,
    102907910, 102910375, 102965254, 102967719, 103022598, 103025063, 103079942, 103082407, 103137286, 103139751,
    103194630, 103197095, 103251974, 103254439, 103309318, 103311783, 103366662, 103369127, 103424006, 103426471,
    103481350, 103483815, 103538694, 103541159, 103596038, 103598503, 103653382, 103655847, 103710726, 103713191,
    103768070, 103770535, 103825414, 103827879, 103882758, 103885223, 103940102, 103942567, 103997446, 103999911,
    104054790, 104057255, 104112134, 104114599, 104169478, 104171943, 104226822, 104229287, 104284166, 104286631,
    104341510, 104343975, 104398854, 104401319, 104456198, 104458663, 104513542, 104516007, 104570886, 104573351,
    104628230, 104630695, 104685574, 104688039, 104742918, 104745383, 104800262, 104802727, 104857606, 104860071,
    104914950, 104917415, 104972294, 104974759, 105029638, 105032103, 105086982, 105089447, 105144326, 105146791,
    105201670, 105204135, 105259014, 105261479, 105316358, 105318823, 105373702, 105376167, 105431046, 105433511,
    105488390, 105490855, 105545734, 105548199, 105603078, 105605543, 105660422, 105662887, 105717766, 105720231,
    105775110, 105777575, 105832454, 105834919, 105889798, 105892263, 105947142, 105949607, 106004486, 106006951,
    106061830, 106064295, 106119174, 106121639, 106176518, 106178983, 106233862, 106236327, 106291206, 106293671,
    106348550, 106351015, 106405894, 106408359, 106463238, 106465703, 106520582, 106523047, 106577926, 106580391,
    106635270, 106637735, 106692614, 106695079, 106749958, 106752423, 106807302, 106809767, 106864646, 106867111,
    106921990, 106924455, 106979334, 106981799, 107036678, 107039143, 107094022, 107096487, 107151366, 107153831,
    107208710, 107211175, 107266054, 107268519, 107323398, 107325863, 107380742, 107383207, 107438086, 107440551,
    107495430, 107497895, 107552774, 107555239, 107610118, 107612583, 107667462, 107669927, 107724806, 107727271,
    107782150, 107784615, 107839494, 107841959, 107896838, 107899303, 107954182, 107956647, 108011526, 108013991,
    108068870, 108071335, 108126214, 108128679, 108183558, 108186023, 108240902, 108243367, 108298246, 108300711,
    108355590, 108358055, 108412934, 108415399, 108470278, 108472743, 108527622, 108530087, 108584966, 108587431,
    108642310, 108644775, 108699654, 108702119, 108756998, 108759463, 108814342, 108816807, 108871686, 108874151,
    108929030, 108931495, 108986374, 108988839, 109043718, 109046183, 109101062, 109103527, 109158406, 109160871,
    109215750, 109218215, 109273094, 109275559, 109330438, 109332903, 109387782, 109390247, 109445126, 109447591,
    109502470, 109504935, 109559814, 109562279, 109617158, 109619623, 109674502, 109676967, 109731846, 109734311,
    109789190, 109791655, 109846534, 109848999, 109903878, 109906343, 109961222, 109963687, 110018566, 110021031,
    110075910, 110078375, 110133254, 110135719, 110190598, 110193063, 110247942, 110250407, 110305286, 110307751,
    110362630, 110365095, 110419974, 110422439, 110477318, 110479783, 110534662, 110537127, 110592006, 110594471,
    110649350, 110651815, 110706694, 110709159, 110764038, 110766503, 110821382, 110823847, 110878726, 110881191,
    110936070, 110938535, 110993414, 110995879, 111050758, 111053223, 111108102, 111110567, 111165446, 111167911,
    111222790, 111225255, 111280134, 111282599, 111337478, 111339943, 111394822, 111397287, 111452166, 111454631,
    111509510, 111511975, 111566854, 111569319, 111624198, 111626663, 111681542, 111684007, 111738886, 111741351,
    111796230, 111798695, 111853574, 111856039, 111910918, 111913383, 111968262, 111970727, 112025606, 112028071,
    112082950, 112085415, 112140294, 112142759, 112197638, 112200103, 112254982, 112257447, 112312326, 112314791,
    112369670, 112372135, 112427014, 112429479, 112484358, 112486823, 112541702, 112544167, 112599046, 112601511,
    112656390, 112658855, 112713734, 112716199, 112771078, 112773543, 112828422, 112830887, 112885766, 112888231,
    112943110, 112945575, 113000454, 113002919, 113082732, 113138443, 131657730, 133169394, 133234930, 133691393,
    134017042, 134185137, 135260162, 135725058, 136032322, 139462690, 139470866, 139485234, 139575330, 139589634,
    139929618, 141107250, 141248578, 141907986, 142073906, 142225570, 142348338, 142606346, 142608386, 142610442,
    142721250, 142835714, 142841874, 142866466, 142872586, 142966826, 142972978, 142981146, 142985234, 142993416,
    143003650, 143026184, 143130658, 143210562, 143220746, 143222898, 143271962, 143366146, 143392786, 143396874,
    143497258, 143503490, 143521802, 143523842, 143527960, 143542322, 143552522, 143554562, 143745066, 143751202,
    143757338, 143761458, 143781890, 143788034, 144111618, 144113706, 144119922, 144179218, 144183322, 144300050,
    144306178, 144308234, 144310274, 144312378, 144324634, 144332826, 144336898, 144357378, 144379930, 144388194,
    144408642, 144556034, 144558106, 144562258, 144576514, 144582658, 144586786, 144592906, 144597018, 144601122,
    144607240, 144609282, 144640018, 144812074, 144818290, 144834586, 144838690, 144844810, 144846850, 144896002,
    145063938, 145066010, 145070162, 145082378, 145084418, 145086490, 145090562, 145092618, 145094674, 145098762,
    145100818, 145586178, 145588250, 145592370, 145604666, 145612818, 145616906, 145618962, 145678354, 145850410,
    145856626, 145872922, 145876994, 145879050, 145881106, 146102274, 146104330, 146106370, 146108442, 146112626,
    146335746, 146337802, 146339842, 146346034, 146354186, 146356290, 146890794, 146897026, 146915338, 146917394,
    147423234, 147425354, 147437594, 147445810, 147453960, 147456010, 147458056, 147460106, 147462146, 147753002,
    147759154, 147771410, 147775546, 147783682, 147791882, 147851410, 147953746, 147965962, 147968008, 147970098,
    147994626, 148015186, 148027418, 148031522, 148119640, 148132034, 148158474, 148160530, 148994058, 148996194,
    149012562, 149024778, 149026818, 149197138, 149243914, 149246050, 149260298, 149262354, 149266442, 149268498,
    149522514, 149540866, 149544978, 149551202, 149565448, 149567490, 149704778, 149717010, 149723162, 149727234,
    149729290, 149731330, 150444050, 150448154, 150470674, 150474760, 150476810, 150577178, 150581314, 150597658,
    150601762, 150654978, 161579249, 161611778, 161626338, 185135282, 185159722, 185165858, 190283842, 190414946,
    191567884, 191576124, 192575490, 192580458, 192706610, 192880642, 192905234, 233105426, 233111601, 242746066,
    242844002, 244000834, 244017234, 244029553, 244045938, 244066402, 244142130, 244453410, 248513378, 248634130,
    248752130, 248782850, 248830018, 248842466, 251658338, 251674882, 251713634, 251729938, 251736130, 251951106,
    252280930, 253063170, 253190194, 254238770, 254767122, 256278626, 256516194, 260048883, 260311027, 260597795,
    260667395, 260792403, 260829203, 260861955, 260868243, 260926339, 261042585, 261097699, 261148675, 261191683,
    261197955, 261218355, 261246963, 261509107, 261771251, 262032147, 262133826, 262146035, 262408179, 262669267,
    262813683, 263075827, 263336083, 263456755, 263954611, 264153763, 264265779, 264388723, 264425555, 264519795,
    264598803, 264790755, 264888467, 264912883, 265175027, 265437171, 265698179, 266340339, 266602483, 266864627,
    267126771, 267388915, 267651059, 267913203, 268175315, 1879048689, 1879115250, 1879312369, 1879574514, 1879836402,
    1880066033, 1880328177, 1880590321, 1880852465, 1881114609, 1881376753, 1881638897, 1881901041, 1882163185,
    1882425329, 1882687473, 1882949617, 1883211761, 1883473905, 1883736049, 1883998193, 1884260337, 1884522481,
    1884784625, 1885046769, 1885308913, 1885571057, 1885833201, 1886095345, 1886357489, 1886619633, 1886881777,
    1887143921, 1887404273,
]);

#[inline]
pub unsafe fn __get_property(__code_point: u32) -> __property {
    // The algorithm searches for the upper bound of the range and, when found,
    // steps back one entry. This algorithm is used since the code point can be
    // anywhere in the range. After a lower bound is found the next step is to
    // compare whether the code unit is indeed in the range.
    //
    // Since the entry contains a code unit, size, and property the code point
    // being sought needs to be adjusted. Just shifting the code point to the
    // proper position doesn't work; suppose an entry has property 0, size 1,
    // and lower bound 3. This results in the entry 0x1810.
    // When searching for code point 3 it will search for 0x1800, find 0x1810
    // and moves to the previous entry. Thus the lower bound value will never
    // be found.
    // The simple solution is to set the bits belonging to the property and
    // size. Then the upper bound for code point 3 will return the entry after
    // 0x1810. After moving to the previous entry the algorithm arrives at the
    // correct entry.
    let mut i: isize = rt::ptr_diff(
        algorithm::upper_bound::<*const u32, u32>(
            begin_const::<u32, 1501>(ENTRIES.p()),
            end_const::<u32, 1501>(ENTRIES.p()),
            &((__code_point << 11) | 0x7ff),
        ),
        ENTRIES.p() as *const u32,
    );
    if i == 0 {
        return __property_::NONE;
    }
    i = i.wrapping_sub(1);
    let upper_bound =
        (*(ENTRIES.p() as *const u32).offset(i) >> 11) + ((*(ENTRIES.p() as *const u32).offset(i) >> 4) & 0x7f);
    if __code_point <= upper_bound {
        return (*(ENTRIES.p() as *const u32).offset(i) & 0xf) as __property;
    }
    __property_::NONE
}

/// The type stored in @ref basic_format_arg.
///
/// @note The 128-bit types are unconditionally in the list to avoid the values
/// of the enums to depend on the availability of 128-bit integers.
///
/// @note The value is stored as a 5-bit value in the __packed_arg_t_bits. This
/// limits the maximum number of elements to 32.
/// When modifying update the test
/// test/libcxx/utilities/format/format.arguments/format.arg/arg_t.compile.pass.cpp
/// It could be packed in 4-bits but that means a new type directly becomes an
/// ABI break. The packed type is 64-bit so this reduces the maximum number of
/// packed elements from 16 to 12.
///
/// @note Some members of this enum are an extension. These extensions need
/// special behaviour in visit_format_arg. There they need to be wrapped in a
/// handle to satisfy the user observable behaviour. The internal function
/// __visit_format_arg doesn't do this wrapping. So in the format functions
/// this function is used to avoid unneeded overhead.
pub type __arg_t = u8;
pub mod __arg_t_ {
    pub const NONE: u8 = 0;
    pub const BOOLEAN: u8 = 1;
    pub const CHAR_TYPE: u8 = 2;
    pub const INT: u8 = 3;
    pub const LONG_LONG: u8 = 4;
    /// extension
    pub const I128: u8 = 5;
    pub const UNSIGNED: u8 = 6;
    pub const UNSIGNED_LONG_LONG: u8 = 7;
    /// extension
    pub const U128: u8 = 8;
    pub const FLOAT: u8 = 9;
    pub const DOUBLE: u8 = 10;
    pub const LONG_DOUBLE: u8 = 11;
    pub const CONST_CHAR_TYPE_PTR: u8 = 12;
    pub const STRING_VIEW: u8 = 13;
    pub const PTR: u8 = 14;
    pub const HANDLE: u8 = 15;
}

pub const PACKED_ARG_T_BITS: u32 = 5;

pub const PACKED_ARG_T_MASK: u8 = 0x1f;

pub const PACKED_TYPES_STORAGE_BITS: u32 = 64;

pub const PACKED_TYPES_MAX: u32 = PACKED_TYPES_STORAGE_BITS / PACKED_ARG_T_BITS;

#[inline]
pub unsafe fn __use_packed_format_arg_store(__size: usize) -> bool { __size <= PACKED_TYPES_MAX as usize }

#[inline]
pub unsafe fn __get_packed_type(mut __types: usize, __id: usize) -> __arg_t {
    if __id > 0 {
        __types = __types.wrapping_shr(__id.wrapping_mul(PACKED_ARG_T_BITS as usize) as u32);
    }
    __types as __arg_t & PACKED_ARG_T_MASK
}

/// This function is not user observable, so it can directly use the non-standard
/// types of the "variant". See __arg_t for more details.
pub unsafe fn __visit_format_arg_handle_replacement_field_closure(
    __vis: *mut HandleReplacementFieldClosure,
    mut __arg: basic_format_arg,
) {
    match __arg.__type {
        __arg_t_::NONE => {
            invoke::<HandleReplacementFieldClosure, monostate, monostate>(__vis, monostate { _empty: 0 });
            return;
        }
        __arg_t_::BOOLEAN => {
            invoke::<HandleReplacementFieldClosure, bool, bool>(__vis, *__arg.__value.__boolean());
            return;
        }
        __arg_t_::CHAR_TYPE => {
            invoke::<HandleReplacementFieldClosure, i8, i8>(__vis, *__arg.__value.__char_type());
            return;
        }
        __arg_t_::INT => {
            invoke::<HandleReplacementFieldClosure, i32, i32>(__vis, *__arg.__value.__int());
            return;
        }
        __arg_t_::LONG_LONG => {
            invoke::<HandleReplacementFieldClosure, i64, i64>(__vis, *__arg.__value.__long_long());
            return;
        }
        __arg_t_::I128 => {
            invoke::<HandleReplacementFieldClosure, i128, i128>(__vis, __arg.__value.__i128);
            return;
        }
        __arg_t_::UNSIGNED => {
            invoke::<HandleReplacementFieldClosure, u32, u32>(__vis, *__arg.__value.__unsigned());
            return;
        }
        __arg_t_::UNSIGNED_LONG_LONG => {
            invoke::<HandleReplacementFieldClosure, u64, u64>(__vis, *__arg.__value.__unsigned_long_long());
            return;
        }
        __arg_t_::U128 => {
            invoke::<HandleReplacementFieldClosure, u128, u128>(__vis, *__arg.__value.__u128());
            return;
        }
        __arg_t_::FLOAT => {
            invoke::<HandleReplacementFieldClosure, f32, f32>(__vis, *__arg.__value.__float());
            return;
        }
        __arg_t_::DOUBLE => {
            invoke::<HandleReplacementFieldClosure, f64, f64>(__vis, *__arg.__value.__double());
            return;
        }
        __arg_t_::LONG_DOUBLE => {
            invoke_rtf80(__vis, __arg.__value.__long_double());
            return;
        }
        __arg_t_::CONST_CHAR_TYPE_PTR => {
            invoke::<HandleReplacementFieldClosure, *const i8, *const i8>(
                __vis,
                *__arg.__value.__const_char_type_ptr(),
            );
            return;
        }
        __arg_t_::STRING_VIEW => {
            invoke::<
                HandleReplacementFieldClosure,
                basic_string_view<i8, CharTraitsI8>,
                basic_string_view<i8, CharTraitsI8>,
            >(__vis, *__arg.__value.__string_view());
            return;
        }
        __arg_t_::PTR => {
            invoke::<HandleReplacementFieldClosure, *const rt::c_void, *const rt::c_void>(
                __vis,
                *__arg.__value.__ptr(),
            );
            return;
        }
        __arg_t_::HANDLE => {
            invoke::<HandleReplacementFieldClosure, basic_format_arg_handle, basic_format_arg_handle>(
                __vis,
                basic_format_arg_handle::new(__arg.__value.__handle()),
            );
            return;
        }
        _ => {}
    }
    __libcpp_unreachable()
}

pub unsafe fn __visit_format_arg_substitute_arg_id_closure(
    __vis: *mut SubstituteArgIdClosure,
    mut __arg: basic_format_arg,
) -> u32 {
    match __arg.__type {
        __arg_t_::NONE => return invoke_monostate(__vis, monostate { _empty: 0 }),
        __arg_t_::BOOLEAN => {
            return invoke_3::<SubstituteArgIdClosure, bool, u32, bool>(__vis, *__arg.__value.__boolean());
        }
        __arg_t_::CHAR_TYPE => {
            return invoke_3::<SubstituteArgIdClosure, i8, u32, i8>(__vis, *__arg.__value.__char_type());
        }
        __arg_t_::INT => return invoke_i32(__vis, *__arg.__value.__int()),
        __arg_t_::LONG_LONG => return invoke_i64(__vis, *__arg.__value.__long_long()),
        __arg_t_::I128 => return invoke_3::<SubstituteArgIdClosure, i128, u32, i128>(__vis, __arg.__value.__i128),
        __arg_t_::UNSIGNED => return invoke_u32(__vis, *__arg.__value.__unsigned()),
        __arg_t_::UNSIGNED_LONG_LONG => return invoke_u64(__vis, *__arg.__value.__unsigned_long_long()),
        __arg_t_::U128 => return invoke_3::<SubstituteArgIdClosure, u128, u32, u128>(__vis, *__arg.__value.__u128()),
        __arg_t_::FLOAT => return invoke_3::<SubstituteArgIdClosure, f32, u32, f32>(__vis, *__arg.__value.__float()),
        __arg_t_::DOUBLE => return invoke_3::<SubstituteArgIdClosure, f64, u32, f64>(__vis, *__arg.__value.__double()),
        __arg_t_::LONG_DOUBLE => {
            return invoke_2::<*mut SubstituteArgIdClosure, *mut rt::f80, u32, SubstituteArgIdClosure, 0>(
                __vis,
                __arg.__value.__long_double(),
            );
        }
        __arg_t_::CONST_CHAR_TYPE_PTR => {
            return invoke_3::<SubstituteArgIdClosure, *const i8, u32, *const i8>(
                __vis,
                *__arg.__value.__const_char_type_ptr(),
            );
        }
        __arg_t_::STRING_VIEW => {
            return invoke_3::<
                SubstituteArgIdClosure,
                basic_string_view<i8, CharTraitsI8>,
                u32,
                basic_string_view<i8, CharTraitsI8>,
            >(__vis, *__arg.__value.__string_view());
        }
        __arg_t_::PTR => {
            return invoke_3::<SubstituteArgIdClosure, *const rt::c_void, u32, *const rt::c_void>(
                __vis,
                *__arg.__value.__ptr(),
            );
        }
        __arg_t_::HANDLE => {
            return invoke_3::<SubstituteArgIdClosure, basic_format_arg_handle, u32, basic_format_arg_handle>(
                __vis,
                basic_format_arg_handle::new(__arg.__value.__handle()),
            );
        }
        _ => {}
    }
    __libcpp_unreachable()
}

/// Contains the values used in basic_format_arg.
///
/// This is a separate type so it's possible to store the values and types in
/// separate arrays.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __basic_format_arg_value {
    pub __i128: i128,
}

impl __basic_format_arg_value {
    #[inline(always)]
    pub unsafe fn __monostate(&self) -> *mut monostate { &raw const self.__i128 as *mut monostate }

    #[inline(always)]
    pub unsafe fn __boolean(&self) -> *mut bool { &raw const self.__i128 as *mut bool }

    #[inline(always)]
    pub unsafe fn __char_type(&self) -> *mut i8 { &raw const self.__i128 as *mut i8 }

    #[inline(always)]
    pub unsafe fn __int(&self) -> *mut i32 { &raw const self.__i128 as *mut i32 }

    #[inline(always)]
    pub unsafe fn __unsigned(&self) -> *mut u32 { &raw const self.__i128 as *mut u32 }

    #[inline(always)]
    pub unsafe fn __long_long(&self) -> *mut i64 { &raw const self.__i128 as *mut i64 }

    #[inline(always)]
    pub unsafe fn __unsigned_long_long(&self) -> *mut u64 { &raw const self.__i128 as *mut u64 }

    #[inline(always)]
    pub unsafe fn __u128(&self) -> *mut u128 { &raw const self.__i128 as *mut u128 }

    #[inline(always)]
    pub unsafe fn __float(&self) -> *mut f32 { &raw const self.__i128 as *mut f32 }

    #[inline(always)]
    pub unsafe fn __double(&self) -> *mut f64 { &raw const self.__i128 as *mut f64 }

    #[inline(always)]
    pub unsafe fn __long_double(&self) -> *mut rt::f80 { &raw const self.__i128 as *mut rt::f80 }

    #[inline(always)]
    pub unsafe fn __const_char_type_ptr(&self) -> *mut *const i8 { &raw const self.__i128 as *mut *const i8 }

    #[inline(always)]
    pub unsafe fn __string_view(&self) -> *mut basic_string_view<i8, CharTraitsI8> {
        &raw const self.__i128 as *mut basic_string_view<i8, CharTraitsI8>
    }

    #[inline(always)]
    pub unsafe fn __ptr(&self) -> *mut *const rt::c_void { &raw const self.__i128 as *mut *const rt::c_void }

    #[inline(always)]
    pub unsafe fn __handle(&self) -> *mut __basic_format_arg_value_handle {
        &raw const self.__i128 as *mut __basic_format_arg_value_handle
    }
}

/// Contains the implementation for basic_format_arg::handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __basic_format_arg_value_handle {
    pub __ptr: *const rt::c_void,
    pub __format: Option<unsafe fn(*mut basic_format_parse_context, *mut basic_format_context, *const rt::c_void)>,
}

impl __basic_format_arg_value {
    // These constructors contain the exact storage type used. If adjustments are
    // required, these will be done in __create_format_arg.

    #[inline]
    pub unsafe fn new() -> Self { Self { __i128: 0 } }

    #[inline]
    pub unsafe fn from_string_view(__value: basic_string_view<i8, CharTraitsI8>) -> Self {
        let mut this = Self { __i128: 0 };
        *this.__string_view() = __value;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_arg {
    // TODO FMT Implement constrain [format.arg]/4
    // Constraints: The template specialization
    //   typename Context::template formatter_type<T>
    // meets the Formatter requirements ([formatter.requirements]).  The extent
    // to which an implementation determines that the specialization meets the
    // Formatter requirements is unspecified, except that as a minimum the
    // expression
    //   typename Context::template formatter_type<T>()
    //    .format(declval<const T&>(), declval<Context&>())
    // shall be well-formed when treated as an unevaluated operand.
    pub __value: __basic_format_arg_value,
    pub __type: __arg_t,
}

impl basic_format_arg {
    #[inline]
    pub unsafe fn new() -> Self { Self { __value: __basic_format_arg_value::new(), __type: __arg_t_::NONE } }

    #[inline]
    pub unsafe fn with_type(__type: __arg_t, __value: __basic_format_arg_value) -> Self { Self { __value, __type } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_arg_handle {
    pub __handle: *mut __basic_format_arg_value_handle,
}

impl basic_format_arg_handle {
    #[inline]
    pub unsafe fn format(self, __parse_ctx: *mut basic_format_parse_context, __ctx: *mut basic_format_context) {
        rt::known((*self.__handle).__format)(__parse_ctx, __ctx, (*self.__handle).__ptr);
    }

    #[inline]
    pub unsafe fn new(__handle: *mut __basic_format_arg_value_handle) -> Self { Self { __handle } }
}

pub trait CreateFormatArg: Sized {
    unsafe fn __create_format_arg(__value: Self) -> basic_format_arg;
}

/// Pseudo constuctor for basic_format_arg
///
/// Modeled after template<class T> explicit basic_format_arg(T& v) noexcept;
/// [format.arg]/4-6
pub unsafe fn __create_format_arg_i8(__value: *const [i8; 1]) -> basic_format_arg {
    let arg = __arg_t_::STRING_VIEW;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    // Using std::size on a character array will add the NUL-terminator to the size.
    // When the _Traits or _Allocator are different an implicit conversion will fail.
    let pbegin = begin_const::<i8, 1>(__value);
    let pzero = CharTraitsI8::find_2(pbegin, 1, 0);
    rt::check!(!pzero.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"format_arg_store.h:204: libc++ Hardening assertion __pzero != nullptr failed: formatting a non-null-terminated array\n".as_ptr()));
    basic_format_arg::with_type(
        arg,
        __basic_format_arg_value::from_string_view(basic_string_view::<i8, CharTraitsI8>::with_s(
            pbegin,
            rt::ptr_diff(pzero, pbegin) as usize,
        )),
    )
}

pub unsafe fn __create_format_arg_string(__value: *mut basic_string<i8>) -> basic_format_arg {
    let arg = __arg_t_::STRING_VIEW;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    // Using std::size on a character array will add the NUL-terminator to the size.
    // When the _Traits or _Allocator are different an implicit conversion will fail.
    basic_format_arg::with_type(
        arg,
        __basic_format_arg_value::from_string_view(basic_string_view::<i8, CharTraitsI8>::with_s(
            <basic_string<i8>>::data_mut(__value),
            <basic_string<i8>>::size(__value),
        )),
    )
}

pub unsafe fn __create_format_arg_string_view(__value: basic_string_view<i8, CharTraitsI8>) -> basic_format_arg {
    let arg = __arg_t_::STRING_VIEW;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    // Using std::size on a character array will add the NUL-terminator to the size.
    // When the _Traits or _Allocator are different an implicit conversion will fail.
    basic_format_arg::with_type(
        arg,
        __basic_format_arg_value::from_string_view(basic_string_view::<i8, CharTraitsI8>::with_s(
            __value.data(),
            __value.size(),
        )),
    )
}

#[cfg(feature = "cctest")]
impl CreateFormatArg for *const i8 {
    #[inline(always)]
    unsafe fn __create_format_arg(__value: Self) -> basic_format_arg { __create_format_arg(__value) }
}

impl CreateFormatArg for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn __create_format_arg(__value: Self) -> basic_format_arg { __create_format_arg_string_view(__value) }
}

pub unsafe fn __create_packed_storage<_Args0: Copy, _Args1: Copy>(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value,
    __args: *mut _Args0,
    __args_4: *mut _Args1,
) where
    CreatePackedStorageClosure<_Args0, _Args1>: Call,
    CreatePackedStorageClosure<_Args0, _Args1, _Args1>: Call,
{
    let mut shift: i32 = 0;
    let t = CreatePackedStorageClosure::<_Args0, _Args1, _Args0> {
        __args,
        __shift: &raw mut shift,
        __types,
        __values: &raw mut __values,
        _of: std::marker::PhantomData,
    };
    <CreatePackedStorageClosure<_Args0, _Args1> as Call>::call(&raw const t);
    <CreatePackedStorageClosure<_Args0, _Args1, _Args1> as Call>::call(&CreatePackedStorageClosure::<
        _Args0,
        _Args1,
        _Args1,
    > {
        __args: __args_4,
        __shift: &raw mut shift,
        __types,
        __values: &raw mut __values,
        _of: std::marker::PhantomData,
    });
}

pub unsafe fn __create_packed_storage_i8(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value,
    __args: *const [i8; 1],
) {
    let mut shift: i32 = 0;
    CreatePackedStorageClosureI8::call(&CreatePackedStorageClosureI8 {
        __args,
        __shift: &raw mut shift,
        __types,
        __values: &raw mut __values,
    });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreatePackedStorageClosureI8 {
    pub __args: *const [i8; 1],
    pub __shift: *mut i32,
    pub __types: *mut usize,
    pub __values: *mut *mut __basic_format_arg_value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreatePackedStorageClosure<_Args0, _Args1, T = _Args0> {
    pub __args: *mut T,
    pub __shift: *mut i32,
    pub __types: *mut usize,
    pub __values: *mut *mut __basic_format_arg_value,
    pub _of: std::marker::PhantomData<(_Args0, _Args1)>,
}

impl CreatePackedStorageClosureI8 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let arg = __create_format_arg_i8((*this).__args);
        if *(*this).__shift != 0 {
            *(*this).__types |= (arg.__type as usize).wrapping_shl(*(*this).__shift as u32);
        } else {
            // Assigns the initial value.
            *(*this).__types = arg.__type as usize;
        }
        *(*this).__shift = (*(*this).__shift).wrapping_add(PACKED_ARG_T_BITS as i32);
        let v = *(*this).__values;
        *(*this).__values = v.add(1);
        *v = arg.__value;
    }
}

impl<_Args0: Copy, _Args1: Copy> CreatePackedStorageClosure<_Args0, _Args1> {
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        _Args0: CreateFormatArg,
    {
        let arg = <_Args0 as CreateFormatArg>::__create_format_arg(*(*this).__args);
        if *(*this).__shift != 0 {
            *(*this).__types |= (arg.__type as usize).wrapping_shl(*(*this).__shift as u32);
        } else {
            // Assigns the initial value.
            *(*this).__types = arg.__type as usize;
        }
        *(*this).__shift = (*(*this).__shift).wrapping_add(PACKED_ARG_T_BITS as i32);
        let v = *(*this).__values;
        *(*this).__values = v.add(1);
        *v = arg.__value;
    }
}

impl<_Args0: Copy> CreatePackedStorageClosure<_Args0, basic_string<i8>, basic_string<i8>> {
    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let arg = __create_format_arg_string((*this).__args);
        if *(*this).__shift != 0 {
            *(*this).__types |= (arg.__type as usize).wrapping_shl(*(*this).__shift as u32);
        } else {
            // Assigns the initial value.
            *(*this).__types = arg.__type as usize;
        }
        *(*this).__shift = (*(*this).__shift).wrapping_add(PACKED_ARG_T_BITS as i32);
        let v = *(*this).__values;
        *(*this).__values = v.add(1);
        *v = arg.__value;
    }
}

pub type CreatePackedStorageClosureStringViewStringView =
    CreatePackedStorageClosure<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>;

pub type CreatePackedStorageClosureStringViewString_2 =
    CreatePackedStorageClosure<basic_string_view<i8, CharTraitsI8>, basic_string<i8>>;

pub type CreatePackedStorageClosureString = CreatePackedStorageClosure<basic_string<i8>, basic_string<i8>>;

pub type CreatePackedStorageClosureStringViewString =
    CreatePackedStorageClosure<basic_string_view<i8, CharTraitsI8>, basic_string<i8>, basic_string<i8>>;

pub trait Call: Sized {
    unsafe fn call(this: *const Self);
}

#[cfg(feature = "cctest")]
impl Call for CreatePackedStorageClosure<*const i8, *const i8> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { <CreatePackedStorageClosure<*const i8, *const i8>>::call(this) }
}

impl<T: Copy> Call for CreatePackedStorageClosure<basic_string_view<i8, CharTraitsI8>, T> {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        <CreatePackedStorageClosure<basic_string_view<i8, CharTraitsI8>, T>>::call(this)
    }
}

impl<_Args0: Copy> Call for CreatePackedStorageClosure<_Args0, basic_string<i8>, basic_string<i8>> {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        CreatePackedStorageClosure::<_Args0, basic_string<i8>, basic_string<i8>>::call_2(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __packed_format_arg_store<const NP: usize> {
    pub __values: [__basic_format_arg_value; NP],
    pub __types: usize,
}

impl<const NP: usize> __packed_format_arg_store<NP> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __values: {
                let mut v = rt::room::<[__basic_format_arg_value; NP]>();
                rt::construct_array(&raw mut v as *mut __basic_format_arg_value, rt::len(&raw const v), |e_2| {
                    *e_2 = __basic_format_arg_value::new()
                });
                v
            },
            __types: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format_arg_store<_Args0, _Args1> {
    pub __storage: __packed_format_arg_store<2>,
    pub _of: std::marker::PhantomData<(_Args0, _Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatArgStoreI8 {
    pub __storage: __packed_format_arg_store<1>,
}

pub type FormatArgStoreString = __format_arg_store<basic_string<i8>, basic_string<i8>>;

pub type FormatArgStoreStringViewString = __format_arg_store<basic_string_view<i8, CharTraitsI8>, basic_string<i8>>;

pub type FormatArgStoreStringViewStringView =
    __format_arg_store<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>;

impl<_Args0: Copy, _Args1: Copy> __format_arg_store<_Args0, _Args1> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __args: *mut _Args0, __args_2: *mut _Args1)
    where
        CreatePackedStorageClosure<_Args0, _Args1>: Call,
        CreatePackedStorageClosure<_Args0, _Args1, _Args1>: Call,
    {
        (*this).__storage = __packed_format_arg_store::<2>::new();
        __create_packed_storage::<_Args0, _Args1>(
            &raw mut (*this).__storage.__types,
            &raw mut (*this).__storage.__values as *mut __basic_format_arg_value,
            __args,
            __args_2,
        );
    }
}

impl FormatArgStoreI8 {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __args: *const [i8; 1]) {
        (*this).__storage = __packed_format_arg_store::<1>::new();
        __create_packed_storage_i8(
            &raw mut (*this).__storage.__types,
            &raw mut (*this).__storage.__values as *mut __basic_format_arg_value,
            __args,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_args {
    pub __size: usize,
    pub __values: *const __basic_format_arg_value,
    pub __types: usize,
}

impl basic_format_args {
    #[inline(always)]
    pub unsafe fn __args(&self) -> *mut *const basic_format_arg {
        &raw const self.__values as *mut *const basic_format_arg
    }
}

impl basic_format_args {
    #[inline]
    pub unsafe fn new<_Args0: Copy, _Args1: Copy>(__store: *const __format_arg_store<_Args0, _Args1>) -> Self {
        let mut this = Self { __size: 2, __values: std::ptr::null::<__basic_format_arg_value>(), __types: 0 };
        this.__values = &raw const (*__store).__storage.__values as *const __basic_format_arg_value;
        this.__types = (*__store).__storage.__types;
        this
    }

    #[inline]
    pub unsafe fn from_i8(__store: *const FormatArgStoreI8) -> Self {
        let mut this = Self { __size: 1, __values: std::ptr::null::<__basic_format_arg_value>(), __types: 0 };
        this.__values = &raw const (*__store).__storage.__values as *const __basic_format_arg_value;
        this.__types = (*__store).__storage.__types;
        this
    }

    #[inline]
    pub unsafe fn get(this: *const Self, __id: usize) -> basic_format_arg {
        if __id >= (*this).__size {
            return basic_format_arg::new();
        }
        if __use_packed_format_arg_store((*this).__size) {
            return basic_format_arg::with_type(__get_packed_type((*this).__types, __id), *(*this).__values.add(__id));
        }
        *(*(*this).__args()).add(__id)
    }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size }
}

/// *
/// Helper to create a basic_format_context.
///
/// This is needed since the constructor is private.
pub unsafe fn __format_context_create(
    ret: *mut basic_format_context,
    __out_it: back_insert_iterator<__output_buffer>,
    __args: basic_format_args,
    __loc: *mut optional_2<locale, OptionalMoveBaseLocale>,
) {
    basic_format_context::construct(ret, __out_it, __args, __loc);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_context {
    pub __out_it: back_insert_iterator<__output_buffer>,
    pub __args: basic_format_args,
    /// The Standard doesn't specify how the locale is stored.
    /// [format.context]/6
    /// std::locale locale();
    ///   Returns: The locale passed to the formatting function if the latter
    ///   takes one, and std::locale() otherwise.
    /// This is done by storing the locale of the constructor in this optional. If
    /// locale() is called and the optional has no value the value will be created.
    /// This allows the implementation to lazily create the locale.
    /// TODO FMT Validate whether lazy creation is the best solution.
    pub __loc: optional_2<locale, OptionalMoveBaseLocale>,
}

impl basic_format_context {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<locale, OptionalMoveBaseLocale>::destroy_locale(&raw mut (*this).__loc);
    }

    #[inline]
    pub unsafe fn arg(this: *const Self, __id: usize) -> basic_format_arg {
        basic_format_args::get(&raw const (*this).__args, __id)
    }

    #[inline]
    pub unsafe fn locale(ret: *mut locale, this: *mut Self) {
        if !optional_2::<locale, OptionalMoveBaseLocale>::to_bool(&raw const (*this).__loc) {
            {
                rt::temp!(t, locale);
                construct_12(t.p());
                optional_2::<locale, OptionalMoveBaseLocale>::assign_v_locale(&raw mut (*this).__loc, t.live());
            }
        }
        construct_copy_locale(ret, optional_2::<locale, OptionalMoveBaseLocale>::deref_mut(&raw mut (*this).__loc));
    }

    #[inline]
    pub unsafe fn out(this: *mut Self) -> back_insert_iterator<__output_buffer> { (*this).__out_it }

    #[inline]
    pub unsafe fn advance_to(this: *mut Self, __it: back_insert_iterator<__output_buffer>) { (*this).__out_it = __it; }

    /// Note: the Standard doesn't specify the required constructors.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __out_it: back_insert_iterator<__output_buffer>,
        __args: basic_format_args,
        __loc: *mut optional_2<locale, OptionalMoveBaseLocale>,
    ) {
        (*this).__out_it = __out_it;
        (*this).__args = __args;
        optional_2::<locale, OptionalMoveBaseLocale>::construct_move_locale(&raw mut (*this).__loc, __loc);
    }
}

impl rt::Destroy for basic_format_context {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_format_context) { basic_format_context::destroy(this) }
}

#[inline]
pub unsafe fn __throw_format_error(__s: *const i8) -> ! {
    __libcpp_verbose_abort(c"format_error was thrown in -fno-exceptions mode with message \"%s\"".as_ptr(), __s)
}

pub unsafe fn make_format_args<_Args0: Copy, _Args1: Copy>(
    __args: *mut _Args0,
    __args_2: *mut _Args1,
) -> __format_arg_store<_Args0, _Args1>
where
    CreatePackedStorageClosure<_Args0, _Args1>: Call,
    CreatePackedStorageClosure<_Args0, _Args1, _Args1>: Call,
{
    rt::local!(v = __format_arg_store::<_Args0, _Args1>::construct(__args, __args_2));
    *v
}

pub unsafe fn make_format_args_i8(__args: *const [i8; 1]) -> FormatArgStoreI8 {
    rt::local!(v = FormatArgStoreI8::construct(__args));
    *v
}

#[inline]
pub unsafe fn __handle_replacement_field(
    mut __begin: __wrap_iter<*const i8>,
    __end: __wrap_iter<*const i8>,
    __parse_ctx: *mut basic_format_parse_context,
    __ctx: *mut basic_format_context,
) -> __wrap_iter<*const i8> {
    let r = __parse_arg_id(__begin, __end, __parse_ctx);
    if eq_wrap_iter_wrap_iter::<i8>(r.__last, __end) {
        __throw_format_error(c"The argument index should end with a ':' or a '}'".as_ptr());
    }
    let mut parse = *r.__last.deref() as u8 == b':';
    match *r.__last.deref() {
        58 => {
            // The arg-id has a format-specifier, advance the input to the format-spec.
            basic_format_parse_context::advance_to(__parse_ctx, r.__last.add(1));
        }
        125 => {
            // The arg-id has no format-specifier.
            basic_format_parse_context::advance_to(__parse_ctx, r.__last);
        }
        _ => {
            __throw_format_error(c"The argument index should end with a ':' or a '}'".as_ptr());
        }
    }
    __visit_format_arg_handle_replacement_field_closure(
        &mut HandleReplacementFieldClosure { __parse_ctx, __ctx, __parse: &raw mut parse },
        basic_format_context::arg(__ctx, r.__value as usize),
    );
    __begin = basic_format_parse_context::begin(__parse_ctx);
    if eq_wrap_iter_wrap_iter::<i8>(__begin, __end) || *__begin.deref() as u8 != b'}' {
        __throw_format_error(c"The replacement field misses a terminating '}'".as_ptr());
    }
    *__wrap_iter::<*const i8>::inc(&raw mut __begin)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleReplacementFieldClosure {
    pub __parse_ctx: *mut basic_format_parse_context,
    pub __ctx: *mut basic_format_context,
    pub __parse: *mut bool,
}

impl HandleReplacementFieldClosure {
    #[inline]
    pub unsafe fn call_i128(this: *const Self, __arg: i128) {
        let mut formatter = FormatterI128::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.base.format::<i128>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_bool(this: *const Self, __arg: bool) {
        let mut formatter = FormatterBool::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                FormatterBool::parse(&raw mut formatter, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.format(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_i8(this: *const Self, __arg: i8) {
        let mut formatter = FormatterI8::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_char::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.base.format(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_str(this: *const Self, __arg: *const i8) {
        let mut formatter = FormatterStr::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_string::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.format(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_void(this: *const Self, __arg: *const rt::c_void) {
        let mut formatter = FormatterVoid::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_pointer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.base.format(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_f64(this: *const Self, __arg: f64) {
        let mut formatter = FormatterF64::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_floating_point::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.base.format::<f64>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_f32(this: *const Self, __arg: f32) {
        let mut formatter = FormatterF32::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_floating_point::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.base.format::<f32>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_i32(this: *const Self, __arg: i32) {
        let mut formatter = FormatterI32::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.base.format::<i32>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_rtf80(this: *const Self, __arg: rt::f80) {
        let mut formatter = FormatterRtf80::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_floating_point::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.base.format::<rt::f80>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_i64(this: *const Self, __arg: i64) {
        let mut formatter = FormatterI64::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.base.format_i64(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_basic_format_arg_handle(this: *const Self, __arg: basic_format_arg_handle) {
        __arg.format((*this).__parse_ctx, (*this).__ctx);
    }

    #[inline]
    pub unsafe fn call_monostate(this: *const Self, __arg: monostate) {
        __throw_format_error(c"The argument index value is too large for the number of arguments supplied".as_ptr())
    }

    #[inline]
    pub unsafe fn call_string_view(this: *const Self, __arg: basic_string_view<i8, CharTraitsI8>) {
        let mut formatter = FormatterStringView::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_string::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.format(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_u128(this: *const Self, __arg: u128) {
        let mut formatter = FormatterU128::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.base.format_2::<u128>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, __arg: u32) {
        let mut formatter = FormatterU32::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.base.format_2::<u32>(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_u64(this: *const Self, __arg: u64) {
        let mut formatter = FormatterU64::new();
        if *(*this).__parse {
            basic_format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer::parse(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        basic_format_context::advance_to((*this).__ctx, formatter.base.format_u64(__arg, (*this).__ctx));
    }
}

impl js_operator::Call<i128, i128, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: i128) { HandleReplacementFieldClosure::call_i128(this, __arg) }
}

impl js_operator::Call<bool, bool, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: bool) { HandleReplacementFieldClosure::call_bool(this, __arg) }
}

impl js_operator::Call<i8, i8, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: i8) { HandleReplacementFieldClosure::call_i8(this, __arg) }
}

impl js_operator::Call<*const i8, *const i8, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: *const i8) { HandleReplacementFieldClosure::call_str(this, __arg) }
}

impl js_operator::Call<*const rt::c_void, *const rt::c_void, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: *const rt::c_void) {
        HandleReplacementFieldClosure::call_void(this, __arg)
    }
}

impl js_operator::Call<f64, f64, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: f64) { HandleReplacementFieldClosure::call_f64(this, __arg) }
}

impl js_operator::Call<f32, f32, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: f32) { HandleReplacementFieldClosure::call_f32(this, __arg) }
}

impl js_operator::Call<i32, i32, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: i32) { HandleReplacementFieldClosure::call_i32(this, __arg) }
}

impl js_operator::Call<i64, i64, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: i64) { HandleReplacementFieldClosure::call_i64(this, __arg) }
}

impl js_operator::Call<basic_format_arg_handle, basic_format_arg_handle, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: basic_format_arg_handle) {
        HandleReplacementFieldClosure::call_basic_format_arg_handle(this, __arg)
    }
}

impl js_operator::Call<monostate, monostate, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: monostate) { HandleReplacementFieldClosure::call_monostate(this, __arg) }
}

impl js_operator::Call<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>, 0, 0, ()>
    for HandleReplacementFieldClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: basic_string_view<i8, CharTraitsI8>) {
        HandleReplacementFieldClosure::call_string_view(this, __arg)
    }
}

impl js_operator::Call<u128, u128, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: u128) { HandleReplacementFieldClosure::call_u128(this, __arg) }
}

impl js_operator::Call<u32, u32, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: u32) { HandleReplacementFieldClosure::call_u32(this, __arg) }
}

impl js_operator::Call<u64, u64, 0, 0, ()> for HandleReplacementFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: u64) { HandleReplacementFieldClosure::call_u64(this, __arg) }
}

#[inline]
pub unsafe fn __vformat_to(
    __parse_ctx: *mut basic_format_parse_context,
    __ctx: *mut basic_format_context,
) -> back_insert_iterator<__output_buffer> {
    let mut begin = basic_format_parse_context::begin(__parse_ctx);
    let end = basic_format_parse_context::end(__parse_ctx);
    let mut out_it = basic_format_context::out(__ctx);
    while !eq_wrap_iter_wrap_iter::<i8>(begin, end) {
        match *begin.deref() {
            123 => {
                __wrap_iter::<*const i8>::inc(&raw mut begin);
                if eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                    __throw_format_error(c"The format string terminates at a '{'".as_ptr());
                }
                if *begin.deref() as u8 != b'{' {
                    basic_format_context::advance_to(__ctx, out_it);
                    begin = __handle_replacement_field(begin, end, __parse_ctx, __ctx);
                    out_it = basic_format_context::out(__ctx);
                    // The output is written and __begin points to the next character. So
                    // start the next iteration.
                    continue;
                }
            }
            125 => {
                __wrap_iter::<*const i8>::inc(&raw mut begin);
                if eq_wrap_iter_wrap_iter::<i8>(begin, end) || *begin.deref() as u8 != b'}' {
                    __throw_format_error(c"The format string contains an invalid escape sequence".as_ptr());
                }
            }
            _ => {}
        }
        // Copy the character to the output verbatim.
        let p = __wrap_iter::<*const i8>::post_inc(&raw mut begin, 0).deref();
        back_insert_iterator::<__output_buffer>::assign::<i8>(
            back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                &raw mut out_it,
                0,
            )),
            *p,
        );
    }
    out_it
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_string_2 {
    pub __str: basic_string_view<i8, CharTraitsI8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_string<_Args0, _Args1> {
    pub __str: basic_string_view<i8, CharTraitsI8>,
    pub _of: std::marker::PhantomData<(_Args0, _Args1)>,
}

pub type BasicFormatStringStringRef = basic_format_string<*mut basic_string<i8>, *mut basic_string<i8>>;

pub type BasicFormatStringStringBasicString =
    basic_format_string<*mut basic_string_view<i8, CharTraitsI8>, basic_string<i8>>;

pub type BasicFormatStringStringView =
    basic_format_string<*mut basic_string_view<i8, CharTraitsI8>, *mut basic_string_view<i8, CharTraitsI8>>;

impl basic_format_string_2 {
    #[inline]
    pub unsafe fn get(self) -> basic_string_view<i8, CharTraitsI8> { self.__str }
}

impl<_Args0: Copy, _Args1: Copy> basic_format_string<_Args0, _Args1> {
    #[inline]
    pub unsafe fn get(self) -> basic_string_view<i8, CharTraitsI8> { self.__str }
}

pub unsafe fn __vformat_to_i8(
    __out_it: back_insert_iterator<__output_buffer>,
    __fmt: basic_string_view<i8, CharTraitsI8>,
    __args: basic_format_args,
) -> back_insert_iterator<__output_buffer> {
    rt::temp!(t, optional_2<locale, OptionalMoveBaseLocale>);
    rt::temp!(t_2, basic_format_context);
    __vformat_to(&mut basic_format_parse_context::new(__fmt, basic_format_args::__size(&raw const __args)), {
        __format_context_create(t_2.p(), __out_it, __args, {
            *t.p() = optional_2::<locale, OptionalMoveBaseLocale>::from_nullopt_t(NULLOPT);
            t.live()
        });
        t_2.live()
    })
}

/// The function is _LIBCPP_ALWAYS_INLINE since the compiler is bad at inlining
/// https://reviews.llvm.org/D110499#inline-1180704
/// TODO FMT Evaluate whether we want to file a Clang bug report regarding this.
#[inline(always)]
pub unsafe fn vformat_to(
    __out_it: back_insert_iterator<__output_buffer>,
    __fmt: basic_string_view<i8, CharTraitsI8>,
    __args: basic_format_args,
) -> back_insert_iterator<__output_buffer> {
    __vformat_to_i8(__out_it, __fmt, __args)
}

// Try constant folding the format string instead of going through the whole formatting machinery. If there is no
// constant folding no extra code should be emitted (with optimizations enabled) and the function returns nullopt. When
// constant folding is successful, the formatting is performed and the resulting string is returned.

pub unsafe fn __try_constant_folding(
    ret: *mut OptionalStringBasicString,
    __fmt: basic_string_view<i8, CharTraitsI8>,
    __args: basic_format_args,
) {
    // Fold strings not containing '{' or '}' to just return the string
    // Make sure the compiler knows this call can be eliminated
    // Fold '{}' to the appropriate conversion function
    eq(
        __fmt,
        basic_string_view::<i8, CharTraitsI8>::from_s(__statically_widen(
            c"{}".as_ptr(),
            (const { &[123, 125, 0i32] }).as_ptr(),
        )),
    );
    *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
}

/// TODO FMT This needs to be a template or std::to_chars(floating-point) availability markup
/// fires too eagerly, see http://llvm.org/PR61563.
#[inline(always)]
pub unsafe fn vformat(
    ret: *mut basic_string<i8>,
    __fmt: basic_string_view<i8, CharTraitsI8>,
    __args: basic_format_args,
) {
    let mut result = rt::room!(OptionalStringBasicString);
    __try_constant_folding(&raw mut result, __fmt, __args);
    let _result = rt::guard(&raw mut result);
    if OptionalStorageBaseStringBasicString::has_value_2(&raw const result.base.base.base.base.base) {
        <basic_string<i8>>::construct_move(ret, OptionalStringBasicString::deref_mut_6(&raw mut result));
        return;
    }
    rt::object!(buffer = __allocating_buffer::construct());
    vformat_to(__output_buffer::__make_output_iterator(buffer as *mut __output_buffer), __fmt, __args);
    <basic_string<i8>>::construct_with_t(ret, __allocating_buffer::__view(buffer), rt::zeroed!(allocator<i8>));
}

#[inline(always)]
pub unsafe fn format_i8(ret: *mut basic_string<i8>, __fmt: basic_format_string_2, __args: *const [i8; 1]) {
    vformat(ret, __fmt.get(), basic_format_args::from_i8(&make_format_args_i8(__args)));
}

#[inline(always)]
pub unsafe fn format<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    __fmt: basic_format_string<_Args0, _Args1>,
    __args: *mut T,
    __args_3: *mut U,
) where
    CreatePackedStorageClosure<T, U>: Call,
    CreatePackedStorageClosure<T, U, U>: Call,
{
    vformat(ret, __fmt.get(), basic_format_args::new::<T, U>(&make_format_args::<T, U>(__args, __args_3)));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_parse_context {
    pub __begin: __wrap_iter<*const i8>,
    pub __end: __wrap_iter<*const i8>,
    pub __indexing: BasicFormatParseContextIndexing,
    pub __next_arg_id: usize,
    pub __num_args: usize,
}

pub type BasicFormatParseContextIndexing = u32;
impl basic_format_parse_context {
    pub const UNKNOWN: BasicFormatParseContextIndexing = 0;
    pub const MANUAL: BasicFormatParseContextIndexing = 1;
    pub const AUTOMATIC: BasicFormatParseContextIndexing = 2;

    #[inline]
    pub unsafe fn new(__fmt: basic_string_view<i8, CharTraitsI8>, __num_args: usize) -> Self {
        Self { __begin: __fmt.begin(), __end: __fmt.end(), __indexing: Self::UNKNOWN, __next_arg_id: 0, __num_args }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter<*const i8> { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter<*const i8> { (*this).__end }

    #[inline]
    pub unsafe fn advance_to(this: *mut Self, __it: __wrap_iter<*const i8>) { (*this).__begin = __it; }

    #[inline]
    pub unsafe fn next_arg_id(this: *mut Self) -> usize {
        if (*this).__indexing == Self::MANUAL {
            __throw_format_error(c"Using automatic argument numbering in manual argument numbering mode".as_ptr());
        }
        if (*this).__indexing == Self::UNKNOWN {
            (*this).__indexing = Self::AUTOMATIC;
        }
        // Throws an exception to make the expression a non core constant
        // expression as required by:
        // [format.parse.ctx]/8
        //   Remarks: Let cur-arg-id be the value of next_arg_id prior to this
        //   call. Call expressions where cur-arg-id >= num_args_ is true are not
        //   core constant expressions (7.7 [expr.const]).
        // Note: the Throws clause [format.parse.ctx]/9 doesn't specify the
        // behavior when id >= num_args.
        let v = (*this).__next_arg_id;
        (*this).__next_arg_id = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn check_arg_id(this: *mut Self, __id: usize) {
        if (*this).__indexing == Self::AUTOMATIC {
            __throw_format_error(c"Using manual argument numbering in automatic argument numbering mode".as_ptr());
        }
        if (*this).__indexing == Self::UNKNOWN {
            (*this).__indexing = Self::MANUAL;
        }
        // Throws an exception to make the expression a non core constant
        // expression as required by:
        // [format.parse.ctx]/11
        //   Remarks: Call expressions where id >= num_args are not core constant
        //   expressions ([expr.const]).
        // Note: the Throws clause [format.parse.ctx]/10 doesn't specify the
        // behavior when id >= num_args.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __parse_number_result {
    pub __last: __wrap_iter<*const i8>,
    pub __value: u32,
}

/// *
/// The maximum value of a numeric argument.
///
/// This is used for:
/// * arg-id
/// * width as value or arg-id.
/// * precision as value or arg-id.
///
/// The value is compatible with the maximum formatting width and precision
/// using the `%*` syntax on a 32-bit system.
pub const NUMBER_MAX: u32 = 2147483647;

#[inline]
pub unsafe fn __parse_zero(
    mut __begin: __wrap_iter<*const i8>,
    p2: __wrap_iter<*const i8>,
    __parse_ctx: *mut basic_format_parse_context,
) -> __parse_number_result {
    basic_format_parse_context::check_arg_id(__parse_ctx, 0);
    // can never be larger than the maximum.
    __parse_number_result { __last: *__wrap_iter::<*const i8>::inc(&raw mut __begin), __value: 0 }
}

#[inline]
pub unsafe fn __parse_automatic(
    __begin: __wrap_iter<*const i8>,
    p2: __wrap_iter<*const i8>,
    __parse_ctx: *mut basic_format_parse_context,
) -> __parse_number_result {
    let value = basic_format_parse_context::next_arg_id(__parse_ctx);
    rt::check!(value <= NUMBER_MAX as usize, __libcpp_verbose_abort(c"%s".as_ptr(), c"format_string.h:68: libc++ Hardening assertion __value <= __number_max failed: Compilers don't support this number of arguments\n".as_ptr()));
    __parse_number_result { __last: __begin, __value: value as u32 }
}

#[inline]
pub unsafe fn __parse_manual(
    __begin: __wrap_iter<*const i8>,
    __end: __wrap_iter<*const i8>,
    __parse_ctx: *mut basic_format_parse_context,
) -> __parse_number_result {
    let r = __parse_number(__begin, __end);
    basic_format_parse_context::check_arg_id(__parse_ctx, r.__value as usize);
    r
}

/// *
/// Parses a number.
///
/// The number is used for the 31-bit values @em width and @em precision. This
/// allows a maximum value of 2147483647.
#[inline]
pub unsafe fn __parse_number(
    mut __begin: __wrap_iter<*const i8>,
    __end_input: __wrap_iter<*const i8>,
) -> __parse_number_result {
    // Limit the input to 9 digits, otherwise we need two checks during every
    // iteration:
    // - Are we at the end of the input?
    // - Does the value exceed width of an uint32_t? (Switching to uint64_t would
    //  have the same issue, but with a higher maximum.)
    let end: __wrap_iter<*const i8> =
        if sub_wrap_iter::<i8>(__end_input, __begin) > 9 { __begin.add(9) } else { __end_input };
    let mut value = (*__begin.deref() as u32).wrapping_sub(b'0' as u32);
    while !eq_wrap_iter_wrap_iter::<i8>(*__wrap_iter::<*const i8>::inc(&raw mut __begin), end) {
        if *__begin.deref() < b'0' as i8 || *__begin.deref() > b'9' as i8 {
            return __parse_number_result { __last: __begin, __value: value };
        }
        value = value.wrapping_mul(10).wrapping_add(*__begin.deref() as u32).wrapping_sub(b'0' as u32);
    }
    if !eq_wrap_iter_wrap_iter::<i8>(__begin, __end_input)
        && *__begin.deref() >= b'0' as i8
        && *__begin.deref() <= b'9' as i8
    {
        // There are more than 9 digits, do additional validations:
        // - Does the 10th digit exceed the maximum allowed value?
        // - Are there more than 10 digits?
        // (More than 10 digits always overflows the maximum.)
        let v = (value as usize * 10)
            .wrapping_add(*__wrap_iter::<*const i8>::post_inc(&raw mut __begin, 0).deref() as usize)
            .wrapping_sub(b'0' as usize);
        if v > NUMBER_MAX as usize
            || (!eq_wrap_iter_wrap_iter::<i8>(__begin, __end_input)
                && *__begin.deref() >= b'0' as i8
                && *__begin.deref() <= b'9' as i8)
        {
            __throw_format_error(c"The numeric value of the format specifier is too large".as_ptr());
        }
        value = v as u32;
    }
    __parse_number_result { __last: __begin, __value: value }
}

/// *
/// Multiplexer for all parse functions.
///
/// The parser will return a pointer beyond the last consumed character. This
/// should be the closing '}' of the arg-id.
#[inline]
pub unsafe fn __parse_arg_id(
    __begin: __wrap_iter<*const i8>,
    __end: __wrap_iter<*const i8>,
    __parse_ctx: *mut basic_format_parse_context,
) -> __parse_number_result {
    match *__begin.deref() {
        48 => return __parse_zero(__begin, __end, __parse_ctx),
        // This case is conditionally valid. It's allowed in an arg-id in the
        // replacement-field, but not in the std-format-spec. The caller can
        // provide a better diagnostic, so accept it here unconditionally.
        58 | 125 => return __parse_automatic(__begin, __end, __parse_ctx),
        _ => {}
    }
    if *__begin.deref() < b'0' as i8 || *__begin.deref() > b'9' as i8 {
        __throw_format_error(c"The argument index starts with an invalid character".as_ptr());
    }
    __parse_manual(__begin, __end, __parse_ctx)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterBool {
    pub __parser: __parser_data,
}

impl FormatterBool {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser: __parser_data::new() } }

    #[inline]
    pub unsafe fn parse(this: *mut Self, __ctx: *mut basic_format_parse_context) -> __wrap_iter<*const i8> {
        __formatter_bool_parse(&raw mut (*this).__parser, __ctx)
    }

    #[inline]
    pub unsafe fn format(
        self,
        __value: bool,
        __ctx: *mut basic_format_context,
    ) -> back_insert_iterator<__output_buffer> {
        __formatter_bool_format(__value, self.__parser, __ctx)
    }
}

// These functions are separated from formatter<bool> to avoid pulling in a bunch of code from <format> that we aren't
// required to provide in other headers where we need formatter<bool> itself to be complete.

#[inline]
pub unsafe fn __formatter_bool_parse(
    __parser_data: *mut __parser_data,
    __ctx: *mut basic_format_parse_context,
) -> __wrap_iter<*const i8> {
    let mut parser = __parser::from_i8(*__parser_data);
    let result = __parser::__parse(&raw mut parser, __ctx, FIELDS_INTEGRAL);
    __process_parsed_bool(&raw mut parser, c"a bool".as_ptr());
    *__parser_data = parser.base;
    result
}

pub unsafe fn __formatter_bool_format(
    __value: bool,
    __parser_data: __parser_data,
    __ctx: *mut basic_format_context,
) -> back_insert_iterator<__output_buffer> {
    let parser = __parser::from_i8(__parser_data);
    match parser.base.__type {
        __type_::DEFAULT | __type_::STRING => {
            __format_bool(__value, __ctx, parser.__get_parsed_std_specifications(__ctx))
        }
        __type_::BINARY_LOWER_CASE
        | __type_::BINARY_UPPER_CASE
        | __type_::OCTAL
        | __type_::DECIMAL
        | __type_::HEXADECIMAL_LOWER_CASE
        | __type_::HEXADECIMAL_UPPER_CASE => {
            // Promotes bool to an integral type. This reduces the number of
            // instantiations of __format_integer reducing code size.
            __format_integer_with_negative_u32(
                __value as u32,
                __ctx,
                parser.__get_parsed_std_specifications(__ctx),
                false,
            )
        }
        _ => __libcpp_unreachable(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_char {
    pub __parser: __parser,
}

impl __formatter_char {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser: __parser::new() } }

    #[inline]
    pub unsafe fn parse(this: *mut Self, __ctx: *mut basic_format_parse_context) -> __wrap_iter<*const i8> {
        let result = __parser::__parse(&raw mut (*this).__parser, __ctx, FIELDS_INTEGRAL);
        __process_parsed_char(&raw mut (*this).__parser, c"a character".as_ptr());
        result
    }

    #[inline]
    pub unsafe fn format(self, __value: i8, __ctx: *mut basic_format_context) -> back_insert_iterator<__output_buffer> {
        if self.__parser.base.__type == __type_::DEFAULT || self.__parser.base.__type == __type_::CHAR {
            return __format_char_i8(
                __value,
                basic_format_context::out(__ctx),
                self.__parser.__get_parsed_std_specifications(__ctx),
            );
        }
        __format_integer_with_negative_u32(
            __value as u8 as u32,
            __ctx,
            self.__parser.__get_parsed_std_specifications(__ctx),
            false,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterI8 {
    pub base: __formatter_char,
}

impl FormatterI8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_char::new() } }
}

pub trait ToBuffer_3<_Tp>: Sized {
    unsafe fn __to_buffer(__first: *mut i8, __last: *mut i8, __value: _Tp) -> *mut i8;
}

pub unsafe fn __to_buffer_f64(__first: *mut i8, __last: *mut i8, __value: f64) -> *mut i8 {
    let r = to_chars_f64(__first, __last, __value);
    r.ptr
}

pub unsafe fn __to_buffer_f32(__first: *mut i8, __last: *mut i8, __value: f32) -> *mut i8 {
    let r = to_chars(__first, __last, __value);
    r.ptr
}

pub unsafe fn __to_buffer_rtf80(__first: *mut i8, __last: *mut i8, __value: rt::f80) -> *mut i8 {
    let r = to_chars_rtf80(__first, __last, rt::same_bytes(__value));
    r.ptr
}

impl ToBuffer_3<f64> for *mut i8 {
    #[inline(always)]
    unsafe fn __to_buffer(__first: Self, __last: Self, __value: f64) -> Self {
        __to_buffer_f64(__first, __last, __value)
    }
}

impl ToBuffer_3<f32> for *mut i8 {
    #[inline(always)]
    unsafe fn __to_buffer(__first: Self, __last: Self, __value: f32) -> Self {
        __to_buffer_f32(__first, __last, __value)
    }
}

impl ToBuffer_3<rt::f80> for *mut i8 {
    #[inline(always)]
    unsafe fn __to_buffer(__first: Self, __last: Self, __value: rt::f80) -> Self {
        __to_buffer_rtf80(__first, __last, __value)
    }
}

pub trait ToBuffer_2<_Tp>: Sized {
    unsafe fn __to_buffer(__first: *mut i8, __last: *mut i8, __value: _Tp, __fmt: chars_format) -> *mut i8;
}

pub unsafe fn __to_buffer_with_fmt_f64(
    __first: *mut i8,
    __last: *mut i8,
    __value: f64,
    __fmt: chars_format,
) -> *mut i8 {
    let r = to_chars_f64_with_fmt(__first, __last, __value, __fmt);
    r.ptr
}

pub unsafe fn __to_buffer_with_fmt_f32(
    __first: *mut i8,
    __last: *mut i8,
    __value: f32,
    __fmt: chars_format,
) -> *mut i8 {
    let r = to_chars_with_fmt(__first, __last, __value, __fmt);
    r.ptr
}

pub unsafe fn __to_buffer_with_fmt_rtf80(
    __first: *mut i8,
    __last: *mut i8,
    __value: rt::f80,
    __fmt: chars_format,
) -> *mut i8 {
    let r = to_chars_rtf80_with_fmt(__first, __last, rt::same_bytes(__value), __fmt);
    r.ptr
}

impl ToBuffer_2<f64> for *mut i8 {
    #[inline(always)]
    unsafe fn __to_buffer(__first: Self, __last: Self, __value: f64, __fmt: chars_format) -> Self {
        __to_buffer_with_fmt_f64(__first, __last, __value, __fmt)
    }
}

impl ToBuffer_2<f32> for *mut i8 {
    #[inline(always)]
    unsafe fn __to_buffer(__first: Self, __last: Self, __value: f32, __fmt: chars_format) -> Self {
        __to_buffer_with_fmt_f32(__first, __last, __value, __fmt)
    }
}

impl ToBuffer_2<rt::f80> for *mut i8 {
    #[inline(always)]
    unsafe fn __to_buffer(__first: Self, __last: Self, __value: rt::f80, __fmt: chars_format) -> Self {
        __to_buffer_with_fmt_rtf80(__first, __last, __value, __fmt)
    }
}

pub trait ToBuffer<_Tp>: Sized {
    unsafe fn __to_buffer(
        __first: *mut i8,
        __last: *mut i8,
        __value: _Tp,
        __fmt: chars_format,
        __precision: i32,
    ) -> *mut i8;
}

pub unsafe fn __to_buffer_with_fmt_and_precision_f64(
    __first: *mut i8,
    __last: *mut i8,
    __value: f64,
    __fmt: chars_format,
    __precision: i32,
) -> *mut i8 {
    let r = to_chars_f64_with_fmt_and_precision(__first, __last, __value, __fmt, __precision);
    r.ptr
}

pub unsafe fn __to_buffer_with_fmt_and_precision_f32(
    __first: *mut i8,
    __last: *mut i8,
    __value: f32,
    __fmt: chars_format,
    __precision: i32,
) -> *mut i8 {
    let r = to_chars_with_fmt_and_precision(__first, __last, __value, __fmt, __precision);
    r.ptr
}

pub unsafe fn __to_buffer_with_fmt_and_precision_rtf80(
    __first: *mut i8,
    __last: *mut i8,
    __value: rt::f80,
    __fmt: chars_format,
    __precision: i32,
) -> *mut i8 {
    let r = to_chars_rtf80_with_fmt_and_precision(__first, __last, rt::same_bytes(__value), __fmt, __precision);
    r.ptr
}

impl ToBuffer<f64> for *mut i8 {
    #[inline(always)]
    unsafe fn __to_buffer(__first: Self, __last: Self, __value: f64, __fmt: chars_format, __precision: i32) -> Self {
        __to_buffer_with_fmt_and_precision_f64(__first, __last, __value, __fmt, __precision)
    }
}

impl ToBuffer<f32> for *mut i8 {
    #[inline(always)]
    unsafe fn __to_buffer(__first: Self, __last: Self, __value: f32, __fmt: chars_format, __precision: i32) -> Self {
        __to_buffer_with_fmt_and_precision_f32(__first, __last, __value, __fmt, __precision)
    }
}

impl ToBuffer<rt::f80> for *mut i8 {
    #[inline(always)]
    unsafe fn __to_buffer(
        __first: Self,
        __last: Self,
        __value: rt::f80,
        __fmt: chars_format,
        __precision: i32,
    ) -> Self {
        __to_buffer_with_fmt_and_precision_rtf80(__first, __last, __value, __fmt, __precision)
    }
}

#[inline]
pub unsafe fn __float_buffer_size<const N: i32, const M: i32>(__precision: i32) -> usize {
    (4 + N).wrapping_add(__precision).wrapping_add(M) as usize
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraitsF32 {
    pub _empty: u8,
}

impl TraitsF32 {
    pub const MAX_INTEGRAL: i32 = 38;

    pub const MAX_FRACTIONAL: i32 = 149;

    pub const MAX_FRACTIONAL_VALUE: i32 = 3;

    pub const STACK_BUFFER_SIZE: usize = 256;

    pub const HEX_PRECISION_DIGITS: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraitsF64 {
    pub _empty: u8,
}

impl TraitsF64 {
    pub const MAX_INTEGRAL: i32 = 308;

    pub const MAX_FRACTIONAL: i32 = 1074;

    pub const MAX_FRACTIONAL_VALUE: i32 = 4;

    pub const STACK_BUFFER_SIZE: usize = 1024;

    pub const HEX_PRECISION_DIGITS: i32 = 4;
}

/// Helper class to store the conversion buffer.
///
/// Depending on the maximum size required for a value, the buffer is allocated
/// on the stack or the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __float_buffer<_Fp, const N: usize> {
    pub __precision: i32,
    pub __num_trailing_zeros: i32,
    pub __size: usize,
    pub __begin: *mut i8,
    pub __buffer: [i8; N],
    pub _of: std::marker::PhantomData<_Fp>,
}

impl<_Fp: Copy, const N: usize> __float_buffer<_Fp, N> {
    /// TODO FMT Improve this constructor to do a better estimate.
    /// When using a scientific formatting with a precision of 6 a stack buffer
    /// will always suffice. At the moment that isn't important since floats and
    /// doubles use a stack buffer, unless the precision used in the format string
    /// is large.
    /// When supporting long doubles the __max_integral part becomes 4932 which
    /// may be too much for some platforms. For these cases a better estimate is
    /// required.
    #[inline]
    pub unsafe fn construct<const M: i32, const K: i32, const L: i32, const N2: usize>(
        this: *mut Self,
        __precision: i32,
    ) {
        (*this).__precision = if __precision != -1 { __precision } else { M };
        (*this).__num_trailing_zeros = 0;
        // When the precision is larger than _Traits::__max_fractional the digits in
        // the range (_Traits::__max_fractional, precision] will contain the value
        // zero. There's no need to request to_chars to write these zeros:
        // - When the value is large a temporary heap buffer needs to be allocated.
        // - When to_chars writes the values they need to be "copied" to the output:
        //   - char: std::fill on the output iterator is faster than std::copy.
        //   - wchar_t: same argument as char, but additional std::copy won't work.
        //     The input is always a char buffer, so every char in the buffer needs
        //     to be converted from a char to a wchar_t.
        if (*this).__precision > M {
            (*this).__num_trailing_zeros = (*this).__precision.wrapping_sub(M);
            (*this).__precision = M;
        }
        (*this).__size = __float_buffer_size::<K, L>((*this).__precision);
        if (*this).__size > N2 {
            // The allocated buffer's contents don't need initialization.
            (*this).__begin = allocator::<i8>::allocate_2(&mut rt::zeroed!(allocator<i8>), (*this).__size);
        } else {
            (*this).__begin = &raw mut (*this).__buffer as *mut i8;
        }
    }

    #[inline]
    pub unsafe fn destroy<const M: usize>(this: *mut Self) {
        if (*this).__size > M {
            allocator::<i8>::deallocate(&mut rt::zeroed!(allocator<i8>), (*this).__begin, (*this).__size);
        }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut i8 { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut i8 { (*this).__begin.add((*this).__size) }

    #[inline]
    pub unsafe fn __precision(this: *const Self) -> i32 { (*this).__precision }

    #[inline]
    pub unsafe fn __num_trailing_zeros(this: *const Self) -> i32 { (*this).__num_trailing_zeros }

    #[inline]
    pub unsafe fn __remove_trailing_zeros(this: *mut Self) { (*this).__num_trailing_zeros = 0; }

    #[inline]
    pub unsafe fn __add_trailing_zeros(this: *mut Self, __zeros: i32) {
        (*this).__num_trailing_zeros = (*this).__num_trailing_zeros.wrapping_add(__zeros);
    }
}

impl rt::Destroy for __float_buffer<f64, 1024> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __float_buffer<f64, 1024>) {
        __float_buffer::<f64, 1024>::destroy::<{ TraitsF64::STACK_BUFFER_SIZE }>(this)
    }
}

impl rt::Destroy for __float_buffer<f32, 256> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __float_buffer<f32, 256>) {
        __float_buffer::<f32, 256>::destroy::<{ TraitsF32::STACK_BUFFER_SIZE }>(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __float_result {
    /// Points at the beginning of the integral part in the buffer.
    ///
    /// When there's no sign character this points at the start of the buffer.
    pub __integral: *mut i8,
    /// Points at the radix point, when not present it's the same as \ref __last.
    pub __radix_point: *mut i8,
    /// Points at the exponent character, when not present it's the same as \ref __last.
    pub __exponent: *mut i8,
    /// Points beyond the last written element in the buffer.
    pub __last: *mut i8,
}

/// Finds the position of the exponent character 'e' at the end of the buffer.
///
/// Assuming there is an exponent the input will terminate with
/// eSdd and eSdddd (S = sign, d = digit)
///
/// \returns a pointer to the exponent or __last when not found.
#[inline]
pub unsafe fn __find_exponent(mut __first: *mut i8, __last: *mut i8) -> *mut i8 {
    let size: isize = rt::ptr_diff(__last, __first);
    if size >= 4 {
        __first = __last.offset(size.min(6).wrapping_neg());
        while __first != __last.sub(3) {
            if *__first as u8 == b'e' {
                return __first;
            }
            __first = __first.add(1);
        }
    }
    __last
}

pub unsafe fn __format_buffer_default<_Fp: Copy, const N: usize, _Tp: Copy>(
    __buffer: *const __float_buffer<_Fp, N>,
    __value: _Tp,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBuffer_3<_Tp>,
{
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last =
        <*mut i8 as ToBuffer_3<_Tp>>::__to_buffer(__integral, __float_buffer::<_Fp, N>::end(__buffer), __value);
    result.__exponent = __find_exponent(result.__integral, result.__last);
    // Constrains:
    // - There's at least one decimal digit before the radix point.
    // - The radix point, when present, is placed before the exponent.
    result.__radix_point = find_ptr::<*mut i8, i8, i8>(result.__integral.add(1), result.__exponent, b'.' as i8);
    // When the radix point isn't found its position is the exponent instead of
    // __result.__last.
    if result.__radix_point == result.__exponent {
        result.__radix_point = result.__last;
    }
    // clang-format off
    // clang-format on

    result
}

pub unsafe fn __format_buffer_hexadecimal_lower_case<_Fp: Copy, const N: usize, _Tp: Copy, const M: i32>(
    __buffer: *const __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBuffer_2<_Tp> + ToBuffer<_Tp>,
{
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    if __precision == -1 {
        result.__last = <*mut i8 as ToBuffer_2<_Tp>>::__to_buffer(
            __integral,
            __float_buffer::<_Fp, N>::end(__buffer),
            __value,
            chars_format_::HEX,
        );
    } else {
        result.__last = <*mut i8 as ToBuffer<_Tp>>::__to_buffer(
            __integral,
            __float_buffer::<_Fp, N>::end(__buffer),
            __value,
            chars_format_::HEX,
            __precision,
        );
    }
    // H = one or more hex-digits
    // S = sign
    // D = one or more decimal-digits
    // When the fractional part is zero and no precision the output is 0p+0
    // else the output is                                              0.HpSD
    // So testing the second position can differentiate between these two cases.
    let mut first = __integral.add(1);
    if *first as u8 == b'.' {
        result.__radix_point = first;
        // One digit is the minimum
        // 0.hpSd
        //       ^-- last
        //     ^---- integral = end of search
        // ^-------- start of search
        // 0123456
        //
        // Four digits is the maximum
        // 0.hpSdddd
        //          ^-- last
        //        ^---- integral = end of search
        //    ^-------- start of search
        // 0123456789
        let last = result.__last.sub(2);
        first = last.offset((M as isize).wrapping_neg());
        result.__exponent = find_ptr::<*mut i8, i8, i8>(first, last, b'p' as i8);
    } else {
        result.__radix_point = result.__last;
        result.__exponent = first;
    }
    // clang-format off
    // clang-format on

    result
}

pub unsafe fn __format_buffer_hexadecimal_upper_case<_Fp: Copy, const N: usize, _Tp: Copy, const M: i32>(
    __buffer: *const __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBuffer_2<_Tp> + ToBuffer<_Tp>,
{
    let result = __format_buffer_hexadecimal_lower_case::<_Fp, N, _Tp, M>(__buffer, __value, __precision, __integral);
    transform_i8_ptr(result.__integral, result.__exponent, result.__integral, Some(__hex_to_upper));
    *result.__exponent = b'P' as i8;
    result
}

pub unsafe fn __format_buffer_scientific_lower_case<_Fp: Copy, const N: usize, _Tp: Copy>(
    __buffer: *const __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBuffer<_Tp>,
{
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = <*mut i8 as ToBuffer<_Tp>>::__to_buffer(
        __integral,
        __float_buffer::<_Fp, N>::end(__buffer),
        __value,
        chars_format_::SCIENTIFIC,
        __precision,
    );
    let first = __integral.add(1);
    if *first as u8 == b'.' {
        result.__radix_point = first;
        result.__exponent = __find_exponent(first.add(1), result.__last);
    } else {
        result.__radix_point = result.__last;
        result.__exponent = first;
    }
    // clang-format off
    // clang-format on
    result
}

pub unsafe fn __format_buffer_scientific_upper_case<_Fp: Copy, const N: usize, _Tp: Copy>(
    __buffer: *const __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBuffer<_Tp>,
{
    let result = __format_buffer_scientific_lower_case::<_Fp, N, _Tp>(__buffer, __value, __precision, __integral);
    *result.__exponent = b'E' as i8;
    result
}

pub unsafe fn __format_buffer_fixed<_Fp: Copy, const N: usize, _Tp: Copy>(
    __buffer: *const __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBuffer<_Tp>,
{
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = <*mut i8 as ToBuffer<_Tp>>::__to_buffer(
        __integral,
        __float_buffer::<_Fp, N>::end(__buffer),
        __value,
        chars_format_::FIXED,
        __precision,
    );
    // When there's no precision there's no radix point.
    // Else the radix point is placed at __precision + 1 from the end.
    // By converting __precision to a bool the subtraction can be done
    // unconditionally.
    result.__radix_point =
        result.__last.offset((__precision.wrapping_add((__precision != 0) as i32) as isize).wrapping_neg());
    result.__exponent = result.__last;
    // clang-format off
    // clang-format on
    result
}

pub unsafe fn __format_buffer_general_lower_case<_Fp: Copy, const N: usize, _Tp: Copy>(
    __buffer: *mut __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBuffer<_Tp>,
{
    __float_buffer::<_Fp, N>::__remove_trailing_zeros(__buffer);
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = <*mut i8 as ToBuffer<_Tp>>::__to_buffer(
        __integral,
        __float_buffer::<_Fp, N>::end(__buffer),
        __value,
        chars_format_::GENERAL,
        __precision,
    );
    let first = __integral.add(1);
    if first == result.__last {
        result.__radix_point = result.__last;
        result.__exponent = result.__last;
    } else {
        result.__exponent = __find_exponent(first, result.__last);
        if result.__exponent != result.__last {
            // In scientific mode if there's a radix point it will always be after
            // the first digit. (This is the position __first points at).
            result.__radix_point = if *first as u8 == b'.' { first } else { result.__last };
        } else {
            // In fixed mode the algorithm truncates trailing spaces and possibly the
            // radix point. There's no good guess for the position of the radix point
            // therefore scan the output after the first digit.
            result.__radix_point = find_ptr::<*mut i8, i8, i8>(first, result.__last, b'.' as i8);
        }
    }
    // clang-format off
    // clang-format on

    result
}

pub unsafe fn __format_buffer_general_upper_case<_Fp: Copy, const N: usize, _Tp: Copy>(
    __buffer: *mut __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBuffer<_Tp>,
{
    let result = __format_buffer_general_lower_case::<_Fp, N, _Tp>(__buffer, __value, __precision, __integral);
    if result.__exponent != result.__last {
        *result.__exponent = b'E' as i8;
    }
    result
}

/// Fills the buffer with the data based on the requested formatting.
///
/// This function, when needed, turns the characters to upper case and
/// determines the "interesting" locations which are returned to the caller.
///
/// This means the caller never has to convert the contents of the buffer to
/// upper case or search for radix points and the location of the exponent.
/// This gives a bit of overhead. The original code didn't do that, but due
/// to the number of possible additional work needed to turn this number to
/// the proper output the code was littered with tests for upper cases and
/// searches for radix points and exponents.
/// - When a precision larger than the type's precision is selected
///   additional zero characters need to be written before the exponent.
/// - alternate form needs to add a radix point when not present.
/// - localization needs to do grouping in the integral part.
pub unsafe fn __format_buffer<_Fp: Copy, const N: usize, _Tp: Copy, const M: i32>(
    __buffer: *mut __float_buffer<_Fp, N>,
    __value: _Tp,
    __negative: bool,
    __has_precision: bool,
    __sign: __sign,
    __type: __type,
) -> __float_result
where
    *mut i8: ToBuffer<_Tp> + ToBuffer_3<_Tp> + ToBuffer_2<_Tp>,
{
    let first = __insert_sign_i8_ptr(__float_buffer::<_Fp, N>::begin(__buffer), __negative, __sign);
    match __type {
        __type_::DEFAULT => {
            if __has_precision {
                __format_buffer_general_lower_case::<_Fp, N, _Tp>(
                    __buffer,
                    __value,
                    __float_buffer::<_Fp, N>::__precision(__buffer),
                    first,
                )
            } else {
                __format_buffer_default::<_Fp, N, _Tp>(__buffer, __value, first)
            }
        }
        __type_::HEXFLOAT_LOWER_CASE => __format_buffer_hexadecimal_lower_case::<_Fp, N, _Tp, M>(
            __buffer,
            __value,
            if __has_precision { __float_buffer::<_Fp, N>::__precision(__buffer) } else { -1 },
            first,
        ),
        __type_::HEXFLOAT_UPPER_CASE => __format_buffer_hexadecimal_upper_case::<_Fp, N, _Tp, M>(
            __buffer,
            __value,
            if __has_precision { __float_buffer::<_Fp, N>::__precision(__buffer) } else { -1 },
            first,
        ),
        __type_::SCIENTIFIC_LOWER_CASE => __format_buffer_scientific_lower_case::<_Fp, N, _Tp>(
            __buffer,
            __value,
            __float_buffer::<_Fp, N>::__precision(__buffer),
            first,
        ),
        __type_::SCIENTIFIC_UPPER_CASE => __format_buffer_scientific_upper_case::<_Fp, N, _Tp>(
            __buffer,
            __value,
            __float_buffer::<_Fp, N>::__precision(__buffer),
            first,
        ),
        __type_::FIXED_LOWER_CASE | __type_::FIXED_UPPER_CASE => __format_buffer_fixed::<_Fp, N, _Tp>(
            __buffer,
            __value,
            __float_buffer::<_Fp, N>::__precision(__buffer),
            first,
        ),
        __type_::GENERAL_LOWER_CASE => __format_buffer_general_lower_case::<_Fp, N, _Tp>(
            __buffer,
            __value,
            __float_buffer::<_Fp, N>::__precision(__buffer),
            first,
        ),
        __type_::GENERAL_UPPER_CASE => __format_buffer_general_upper_case::<_Fp, N, _Tp>(
            __buffer,
            __value,
            __float_buffer::<_Fp, N>::__precision(__buffer),
            first,
        ),
        _ => __libcpp_unreachable(),
    }
}

pub unsafe fn __format_locale_specific_form<_Fp: Copy, const N: usize>(
    mut __out_it: back_insert_iterator<__output_buffer>,
    __buffer: *const __float_buffer<_Fp, N>,
    __result: *const __float_result,
    __loc: *mut locale,
    mut __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    let np = use_facet(__loc);
    let mut grouping = rt::room!(basic_string<i8>);
    numpunct::grouping(&raw mut grouping, np);
    let _grouping = rt::guard(&raw mut grouping);
    let mut first = (*__result).__integral;
    // When no radix point or exponent are present __last will be __result.__last.
    let last: *mut i8 = rt::min((*__result).__radix_point, (*__result).__exponent);
    let digits: isize = rt::ptr_diff(last, first);
    if !<basic_string<i8>>::empty(&raw const grouping) {
        if digits <= *<basic_string<i8>>::index_mut(&raw mut grouping, 0) as isize {
            <basic_string<i8>>::clear(&raw mut grouping);
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                __determine_grouping(t.p(), digits, &raw const grouping);
                <basic_string<i8>>::assign_move(&raw mut grouping, t.live());
            }
        }
    }
    // Formatted string
    // Not yet rendered zeros
    // Grouping contains one
    let size: isize = rt::ptr_diff((*__result).__last, __float_buffer::<_Fp, N>::begin(__buffer))
        .wrapping_add(__float_buffer::<_Fp, N>::__num_trailing_zeros(__buffer) as isize)
        .wrapping_add(<basic_string<i8>>::size(&raw const grouping) as isize)
        .wrapping_sub(!<basic_string<i8>>::empty(&raw const grouping) as isize); // additional character
    let mut padding = __padding_size_result { __before: 0, __after: 0 };
    let zero_padding = __specs.__alignment() == __alignment_::ZERO_PADDING;
    if size < __specs.__width as isize {
        if zero_padding {
            __specs.set___alignment(__alignment_::RIGHT);
            __specs.__fill.__data[0] = b'0' as i8;
        }
        padding = __padding_size(size as usize, __specs.__width as usize, __specs.__alignment());
    }
    // sign and (zero padding or alignment)
    if zero_padding && first != __float_buffer::<_Fp, N>::begin(__buffer) {
        back_insert_iterator::<__output_buffer>::assign::<i8>(
            back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                &raw mut __out_it,
                0,
            )),
            *__float_buffer::<_Fp, N>::begin(__buffer),
        );
    }
    __out_it = __fill_code_point(__out_it, padding.__before, __specs.__fill);
    if !zero_padding && first != __float_buffer::<_Fp, N>::begin(__buffer) {
        back_insert_iterator::<__output_buffer>::assign::<i8>(
            back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                &raw mut __out_it,
                0,
            )),
            *__float_buffer::<_Fp, N>::begin(__buffer),
        );
    }
    // integral part
    if <basic_string<i8>>::empty(&raw const grouping) {
        __out_it = __copy_first_usize_i8_ptr(first, digits as usize, __out_it);
    } else {
        let mut r = <basic_string<i8>>::rbegin(&raw mut grouping);
        let e = <basic_string<i8>>::rend(&raw mut grouping).sub(1);
        let sep = numpunct::thousands_sep(np);
        // The output is divided in small groups of numbers to write:
        // - A group before the first separator.
        // - A separator and a group, repeated for the number of separators.
        // - A group after the last separator.
        // This loop achieves that process by testing the termination condition
        // midway in the loop.
        loop {
            __out_it = __copy_first_usize_i8_ptr(first, *r.deref_4() as usize, __out_it);
            first = first.offset(*r.deref_4() as isize);
            if eq_reverse_iterator::<i8>(r, e) {
                break;
            }
            reverse_iterator::<__wrap_iter<*mut i8>>::inc(&raw mut r);
            back_insert_iterator::<__output_buffer>::assign::<i8>(
                back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                    &raw mut __out_it,
                    0,
                )),
                sep,
            );
        }
    }
    // fractional part
    if (*__result).__radix_point != (*__result).__last {
        let a = numpunct::decimal_point(np);
        back_insert_iterator::<__output_buffer>::assign_move_move::<i8>(
            back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                &raw mut __out_it,
                0,
            )),
            a,
        );
        __out_it = __copy_first::<*mut i8>((*__result).__radix_point.add(1), (*__result).__exponent, __out_it);
        __out_it = __fill(__out_it, __float_buffer::<_Fp, N>::__num_trailing_zeros(__buffer) as usize, b'0' as i8);
    }
    // exponent
    if (*__result).__exponent != (*__result).__last {
        __out_it = __copy_first::<*mut i8>((*__result).__exponent, (*__result).__last, __out_it);
    }
    // alignment
    __fill_code_point(__out_it, padding.__after, __specs.__fill)
}

pub unsafe fn __format_floating_point_non_finite(
    __out_it: back_insert_iterator<__output_buffer>,
    mut __specs: __parsed_specifications,
    __negative: bool,
    __isnan: bool,
) -> back_insert_iterator<__output_buffer> {
    let mut buffer = rt::room!([i8; 4]);
    let mut last = __insert_sign_i8_ptr(&raw mut buffer as *mut i8, __negative, __specs.__std.__sign());
    // to_chars can return inf, infinity, nan, and nan(n-char-sequence).
    // The format library requires inf and nan.
    // All in one expression to avoid dangling references.
    let upper_case = __specs.__std.__type == __type_::HEXFLOAT_UPPER_CASE
        || __specs.__std.__type == __type_::SCIENTIFIC_UPPER_CASE
        || __specs.__std.__type == __type_::FIXED_UPPER_CASE
        || __specs.__std.__type == __type_::GENERAL_UPPER_CASE;
    last = rt::memmove_inline(
        last,
        c"infnanINFNAN".as_ptr().offset((6 * upper_case as i32 + 3 * __isnan as i32) as isize),
        3usize,
    )
    .add(3);
    // [format.string.std]/13
    // A zero (0) character preceding the width field pads the field with
    // leading zeros (following any indication of sign or base) to the field
    // width, except when applied to an infinity or NaN.
    if __specs.__alignment() == __alignment_::ZERO_PADDING {
        __specs.set___alignment(__alignment_::RIGHT);
    }
    __write_first_i8(&raw mut buffer as *mut i8, last, __out_it, __specs)
}

/// Writes additional zero's for the precision before the exponent.
/// This is used when the precision requested in the format string is larger
/// than the maximum precision of the floating-point type. These precision
/// digits are always 0.
///
/// \param __exponent           The location of the exponent character.
/// \param __num_trailing_zeros The number of 0's to write before the exponent
///                             character.
pub unsafe fn __write_using_trailing_zeros(
    __first: *const i8,
    __last: *const i8,
    mut __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
    __size: usize,
    __exponent: *const i8,
    __num_trailing_zeros: usize,
) -> back_insert_iterator<__output_buffer> {
    let padding =
        __padding_size(__size.wrapping_add(__num_trailing_zeros), __specs.__width as usize, __specs.__alignment());
    __out_it = __fill_code_point(__out_it, padding.__before, __specs.__fill);
    __out_it = __copy_first::<*const i8>(__first, __exponent, __out_it);
    __out_it = __fill(__out_it, __num_trailing_zeros, b'0' as i8);
    __out_it = __copy_first::<*const i8>(__exponent, __last, __out_it);
    __fill_code_point(__out_it, padding.__after, __specs.__fill)
}

pub trait FormatFloatingPoint: Sized {
    unsafe fn __format_floating_point(
        __value: Self,
        __ctx: *mut basic_format_context,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer>;
}

pub unsafe fn __format_floating_point_f64(
    mut __value: f64,
    __ctx: *mut basic_format_context,
    mut __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    let negative = signbit_f64(__value);
    if !isfinite_f64(__value) {
        return __format_floating_point_non_finite(
            basic_format_context::out(__ctx),
            __specs,
            negative,
            isnan_f64(__value),
        );
    }
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a non negative value.
    // The function @ref __insert_sign will insert a '-' when the value was
    // negative.

    if negative {
        __value = -__value;
    }
    // TODO FMT _Fp should just be _Tp when to_chars has proper long double support.
    // Force the type of the precision to avoid -1 to become an unsigned value.
    rt::object!(__float_buffer<f64, 1024>, buffer = __float_buffer::<f64, 1024>::construct::<{ TraitsF64::MAX_FRACTIONAL }, { TraitsF64::MAX_INTEGRAL }, { TraitsF64::MAX_FRACTIONAL_VALUE }, { TraitsF64::STACK_BUFFER_SIZE }>(__specs.__precision));
    let mut result = __format_buffer::<f64, 1024, f64, { TraitsF64::HEX_PRECISION_DIGITS }>(
        buffer,
        __value,
        negative,
        __specs.__has_precision(),
        __specs.__std.__sign(),
        __specs.__std.__type,
    );
    if __specs.__std.__alternate_form() {
        if result.__radix_point == result.__last {
            let v = result.__last;
            result.__last = v.add(1);
            *v = b'.' as i8;
            // When there is an exponent the point needs to be moved before the
            // exponent. When there's no exponent the rotate does nothing. Since
            // rotate tests whether the operation is a nop, call it unconditionally.
            rotate::<i8>(result.__exponent, result.__last.sub(1), result.__last);
            result.__radix_point = result.__exponent;
            // The radix point is always placed before the exponent.
            // - No exponent needs to point to the new last.
            // - An exponent needs to move one position to the right.
            // So it's safe to increment the value unconditionally.
            result.__exponent = result.__exponent.add(1);
        }
        // [format.string.std]/6
        //   In addition, for g and G conversions, trailing zeros are not removed
        //   from the result.
        //
        // If the type option for a floating-point type is none it may use the
        // general formatting, but it's not a g or G conversion. So in that case
        // the formatting should not append trailing zeros.
        let is_general =
            __specs.__std.__type == __type_::GENERAL_LOWER_CASE || __specs.__std.__type == __type_::GENERAL_UPPER_CASE;
        if is_general {
            // https://en.cppreference.com/w/c/io/fprintf
            // Let P equal the precision if nonzero, 6 if the precision is not
            // specified, or 1 if the precision is 0. Then, if a conversion with
            // style E would have an exponent of X:
            let mut p: i32 = (if __specs.__has_precision() { __specs.__precision } else { 6i32 }).max(1);
            if result.__exponent == result.__last {
                // if P > X >= -4, the conversion is with style f or F and precision P - 1 - X.
                // By including the radix point it calculates P - (1 + X)
                p = p.wrapping_sub(rt::ptr_diff(result.__radix_point, result.__integral) as i32);
            } else {
                // otherwise, the conversion is with style e or E and precision P - 1.
                p = p.wrapping_sub(1);
            }
            let precision: isize = rt::ptr_diff(result.__exponent, result.__radix_point).wrapping_sub(1);
            if precision < p as isize {
                __float_buffer::<f64, 1024>::__add_trailing_zeros(buffer, p.wrapping_sub(precision as i32));
            }
        }
    }
    if __specs.__std.__locale_specific_form() {
        return {
            rt::temp!(t, locale);
            __format_locale_specific_form::<f64, 1024>(
                basic_format_context::out(__ctx),
                buffer,
                &raw const result,
                {
                    basic_format_context::locale(t.p(), __ctx);
                    t.live()
                },
                __specs,
            )
        };
    }
    let size: isize = rt::ptr_diff(result.__last, __float_buffer::<f64, 1024>::begin(buffer));
    let num_trailing_zeros = __float_buffer::<f64, 1024>::__num_trailing_zeros(buffer);
    if size.wrapping_add(num_trailing_zeros as isize) >= __specs.__width as isize {
        if num_trailing_zeros != 0 && result.__exponent != result.__last {
            // Insert trailing zeros before exponent character.
            return __copy_first::<*mut i8>(
                result.__exponent,
                result.__last,
                __fill(
                    __copy_first::<*mut i8>(
                        __float_buffer::<f64, 1024>::begin(buffer),
                        result.__exponent,
                        basic_format_context::out(__ctx),
                    ),
                    num_trailing_zeros as usize,
                    b'0' as i8,
                ),
            );
        }
        return __fill(
            __copy_first::<*mut i8>(
                __float_buffer::<f64, 1024>::begin(buffer),
                result.__last,
                basic_format_context::out(__ctx),
            ),
            num_trailing_zeros as usize,
            b'0' as i8,
        );
    }
    let mut out_it = basic_format_context::out(__ctx);
    let mut first = __float_buffer::<f64, 1024>::begin(buffer);
    if __specs.__alignment() == __alignment_::ZERO_PADDING {
        // When there is a sign output it before the padding. Note the __size
        // doesn't need any adjustment, regardless whether the sign is written
        // here or in __formatter::__write.
        if first != result.__integral {
            back_insert_iterator::<__output_buffer>::assign::<i8>(
                back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                    &raw mut out_it,
                    0,
                )),
                *first,
            );
            first = first.add(1);
        }
        // After the sign is written, zero padding is the same a right alignment
        // with '0'.
        __specs.set___alignment(__alignment_::RIGHT);
        __specs.__fill.__data[0] = b'0' as i8;
    }
    if num_trailing_zeros != 0 {
        return __write_using_trailing_zeros(
            first,
            result.__last,
            out_it,
            __specs,
            size as usize,
            result.__exponent,
            num_trailing_zeros as usize,
        );
    }
    __write_first_with_size_i8(first, result.__last, out_it, __specs, size)
}

pub unsafe fn __format_floating_point_f32(
    mut __value: f32,
    __ctx: *mut basic_format_context,
    mut __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    let negative = signbit(__value);
    if !isfinite(__value) {
        return __format_floating_point_non_finite(basic_format_context::out(__ctx), __specs, negative, isnan(__value));
    }
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a non negative value.
    // The function @ref __insert_sign will insert a '-' when the value was
    // negative.

    if negative {
        __value = -__value;
    }
    // TODO FMT _Fp should just be _Tp when to_chars has proper long double support.
    // Force the type of the precision to avoid -1 to become an unsigned value.
    rt::object!(__float_buffer<f32, 256>, buffer = __float_buffer::<f32, 256>::construct::<{ TraitsF32::MAX_FRACTIONAL }, { TraitsF32::MAX_INTEGRAL }, { TraitsF32::MAX_FRACTIONAL_VALUE }, { TraitsF32::STACK_BUFFER_SIZE }>(__specs.__precision));
    let mut result = __format_buffer::<f32, 256, f32, { TraitsF32::HEX_PRECISION_DIGITS }>(
        buffer,
        __value,
        negative,
        __specs.__has_precision(),
        __specs.__std.__sign(),
        __specs.__std.__type,
    );
    if __specs.__std.__alternate_form() {
        if result.__radix_point == result.__last {
            let v = result.__last;
            result.__last = v.add(1);
            *v = b'.' as i8;
            // When there is an exponent the point needs to be moved before the
            // exponent. When there's no exponent the rotate does nothing. Since
            // rotate tests whether the operation is a nop, call it unconditionally.
            rotate::<i8>(result.__exponent, result.__last.sub(1), result.__last);
            result.__radix_point = result.__exponent;
            // The radix point is always placed before the exponent.
            // - No exponent needs to point to the new last.
            // - An exponent needs to move one position to the right.
            // So it's safe to increment the value unconditionally.
            result.__exponent = result.__exponent.add(1);
        }
        // [format.string.std]/6
        //   In addition, for g and G conversions, trailing zeros are not removed
        //   from the result.
        //
        // If the type option for a floating-point type is none it may use the
        // general formatting, but it's not a g or G conversion. So in that case
        // the formatting should not append trailing zeros.
        let is_general =
            __specs.__std.__type == __type_::GENERAL_LOWER_CASE || __specs.__std.__type == __type_::GENERAL_UPPER_CASE;
        if is_general {
            // https://en.cppreference.com/w/c/io/fprintf
            // Let P equal the precision if nonzero, 6 if the precision is not
            // specified, or 1 if the precision is 0. Then, if a conversion with
            // style E would have an exponent of X:
            let mut p: i32 = (if __specs.__has_precision() { __specs.__precision } else { 6i32 }).max(1);
            if result.__exponent == result.__last {
                // if P > X >= -4, the conversion is with style f or F and precision P - 1 - X.
                // By including the radix point it calculates P - (1 + X)
                p = p.wrapping_sub(rt::ptr_diff(result.__radix_point, result.__integral) as i32);
            } else {
                // otherwise, the conversion is with style e or E and precision P - 1.
                p = p.wrapping_sub(1);
            }
            let precision: isize = rt::ptr_diff(result.__exponent, result.__radix_point).wrapping_sub(1);
            if precision < p as isize {
                __float_buffer::<f32, 256>::__add_trailing_zeros(buffer, p.wrapping_sub(precision as i32));
            }
        }
    }
    if __specs.__std.__locale_specific_form() {
        return {
            rt::temp!(t, locale);
            __format_locale_specific_form::<f32, 256>(
                basic_format_context::out(__ctx),
                buffer,
                &raw const result,
                {
                    basic_format_context::locale(t.p(), __ctx);
                    t.live()
                },
                __specs,
            )
        };
    }
    let size: isize = rt::ptr_diff(result.__last, __float_buffer::<f32, 256>::begin(buffer));
    let num_trailing_zeros = __float_buffer::<f32, 256>::__num_trailing_zeros(buffer);
    if size.wrapping_add(num_trailing_zeros as isize) >= __specs.__width as isize {
        if num_trailing_zeros != 0 && result.__exponent != result.__last {
            // Insert trailing zeros before exponent character.
            return __copy_first::<*mut i8>(
                result.__exponent,
                result.__last,
                __fill(
                    __copy_first::<*mut i8>(
                        __float_buffer::<f32, 256>::begin(buffer),
                        result.__exponent,
                        basic_format_context::out(__ctx),
                    ),
                    num_trailing_zeros as usize,
                    b'0' as i8,
                ),
            );
        }
        return __fill(
            __copy_first::<*mut i8>(
                __float_buffer::<f32, 256>::begin(buffer),
                result.__last,
                basic_format_context::out(__ctx),
            ),
            num_trailing_zeros as usize,
            b'0' as i8,
        );
    }
    let mut out_it = basic_format_context::out(__ctx);
    let mut first = __float_buffer::<f32, 256>::begin(buffer);
    if __specs.__alignment() == __alignment_::ZERO_PADDING {
        // When there is a sign output it before the padding. Note the __size
        // doesn't need any adjustment, regardless whether the sign is written
        // here or in __formatter::__write.
        if first != result.__integral {
            back_insert_iterator::<__output_buffer>::assign::<i8>(
                back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                    &raw mut out_it,
                    0,
                )),
                *first,
            );
            first = first.add(1);
        }
        // After the sign is written, zero padding is the same a right alignment
        // with '0'.
        __specs.set___alignment(__alignment_::RIGHT);
        __specs.__fill.__data[0] = b'0' as i8;
    }
    if num_trailing_zeros != 0 {
        return __write_using_trailing_zeros(
            first,
            result.__last,
            out_it,
            __specs,
            size as usize,
            result.__exponent,
            num_trailing_zeros as usize,
        );
    }
    __write_first_with_size_i8(first, result.__last, out_it, __specs, size)
}

pub unsafe fn __format_floating_point_rtf80(
    mut __value: rt::f80,
    __ctx: *mut basic_format_context,
    mut __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    let negative = math::signbit(__value);
    if !isfinite_rtf80(__value) {
        return __format_floating_point_non_finite(
            basic_format_context::out(__ctx),
            __specs,
            negative,
            isnan_rtf80(__value),
        );
    }
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a non negative value.
    // The function @ref __insert_sign will insert a '-' when the value was
    // negative.

    if negative {
        __value = rt::f80_neg(__value);
    }
    // TODO FMT _Fp should just be _Tp when to_chars has proper long double support.
    // Force the type of the precision to avoid -1 to become an unsigned value.
    rt::object!(__float_buffer<f64, 1024>, buffer = __float_buffer::<f64, 1024>::construct::<{ TraitsF64::MAX_FRACTIONAL }, { TraitsF64::MAX_INTEGRAL }, { TraitsF64::MAX_FRACTIONAL_VALUE }, { TraitsF64::STACK_BUFFER_SIZE }>(__specs.__precision));
    let mut result = __format_buffer::<f64, 1024, rt::f80, { TraitsF64::HEX_PRECISION_DIGITS }>(
        buffer,
        __value,
        negative,
        __specs.__has_precision(),
        __specs.__std.__sign(),
        __specs.__std.__type,
    );
    if __specs.__std.__alternate_form() {
        if result.__radix_point == result.__last {
            let v = result.__last;
            result.__last = v.add(1);
            *v = b'.' as i8;
            // When there is an exponent the point needs to be moved before the
            // exponent. When there's no exponent the rotate does nothing. Since
            // rotate tests whether the operation is a nop, call it unconditionally.
            rotate::<i8>(result.__exponent, result.__last.sub(1), result.__last);
            result.__radix_point = result.__exponent;
            // The radix point is always placed before the exponent.
            // - No exponent needs to point to the new last.
            // - An exponent needs to move one position to the right.
            // So it's safe to increment the value unconditionally.
            result.__exponent = result.__exponent.add(1);
        }
        // [format.string.std]/6
        //   In addition, for g and G conversions, trailing zeros are not removed
        //   from the result.
        //
        // If the type option for a floating-point type is none it may use the
        // general formatting, but it's not a g or G conversion. So in that case
        // the formatting should not append trailing zeros.
        let is_general =
            __specs.__std.__type == __type_::GENERAL_LOWER_CASE || __specs.__std.__type == __type_::GENERAL_UPPER_CASE;
        if is_general {
            // https://en.cppreference.com/w/c/io/fprintf
            // Let P equal the precision if nonzero, 6 if the precision is not
            // specified, or 1 if the precision is 0. Then, if a conversion with
            // style E would have an exponent of X:
            let mut p: i32 = (if __specs.__has_precision() { __specs.__precision } else { 6i32 }).max(1);
            if result.__exponent == result.__last {
                // if P > X >= -4, the conversion is with style f or F and precision P - 1 - X.
                // By including the radix point it calculates P - (1 + X)
                p = p.wrapping_sub(rt::ptr_diff(result.__radix_point, result.__integral) as i32);
            } else {
                // otherwise, the conversion is with style e or E and precision P - 1.
                p = p.wrapping_sub(1);
            }
            let precision: isize = rt::ptr_diff(result.__exponent, result.__radix_point).wrapping_sub(1);
            if precision < p as isize {
                __float_buffer::<f64, 1024>::__add_trailing_zeros(buffer, p.wrapping_sub(precision as i32));
            }
        }
    }
    if __specs.__std.__locale_specific_form() {
        return {
            rt::temp!(t, locale);
            __format_locale_specific_form::<f64, 1024>(
                basic_format_context::out(__ctx),
                buffer,
                &raw const result,
                {
                    basic_format_context::locale(t.p(), __ctx);
                    t.live()
                },
                __specs,
            )
        };
    }
    let size: isize = rt::ptr_diff(result.__last, __float_buffer::<f64, 1024>::begin(buffer));
    let num_trailing_zeros = __float_buffer::<f64, 1024>::__num_trailing_zeros(buffer);
    if size.wrapping_add(num_trailing_zeros as isize) >= __specs.__width as isize {
        if num_trailing_zeros != 0 && result.__exponent != result.__last {
            // Insert trailing zeros before exponent character.
            return __copy_first::<*mut i8>(
                result.__exponent,
                result.__last,
                __fill(
                    __copy_first::<*mut i8>(
                        __float_buffer::<f64, 1024>::begin(buffer),
                        result.__exponent,
                        basic_format_context::out(__ctx),
                    ),
                    num_trailing_zeros as usize,
                    b'0' as i8,
                ),
            );
        }
        return __fill(
            __copy_first::<*mut i8>(
                __float_buffer::<f64, 1024>::begin(buffer),
                result.__last,
                basic_format_context::out(__ctx),
            ),
            num_trailing_zeros as usize,
            b'0' as i8,
        );
    }
    let mut out_it = basic_format_context::out(__ctx);
    let mut first = __float_buffer::<f64, 1024>::begin(buffer);
    if __specs.__alignment() == __alignment_::ZERO_PADDING {
        // When there is a sign output it before the padding. Note the __size
        // doesn't need any adjustment, regardless whether the sign is written
        // here or in __formatter::__write.
        if first != result.__integral {
            back_insert_iterator::<__output_buffer>::assign::<i8>(
                back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                    &raw mut out_it,
                    0,
                )),
                *first,
            );
            first = first.add(1);
        }
        // After the sign is written, zero padding is the same a right alignment
        // with '0'.
        __specs.set___alignment(__alignment_::RIGHT);
        __specs.__fill.__data[0] = b'0' as i8;
    }
    if num_trailing_zeros != 0 {
        return __write_using_trailing_zeros(
            first,
            result.__last,
            out_it,
            __specs,
            size as usize,
            result.__exponent,
            num_trailing_zeros as usize,
        );
    }
    __write_first_with_size_i8(first, result.__last, out_it, __specs, size)
}

impl FormatFloatingPoint for f64 {
    #[inline(always)]
    unsafe fn __format_floating_point(
        __value: Self,
        __ctx: *mut basic_format_context,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer> {
        __format_floating_point_f64(__value, __ctx, __specs)
    }
}

impl FormatFloatingPoint for f32 {
    #[inline(always)]
    unsafe fn __format_floating_point(
        __value: Self,
        __ctx: *mut basic_format_context,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer> {
        __format_floating_point_f32(__value, __ctx, __specs)
    }
}

impl FormatFloatingPoint for rt::f80 {
    #[inline(always)]
    unsafe fn __format_floating_point(
        __value: Self,
        __ctx: *mut basic_format_context,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer> {
        __format_floating_point_rtf80(__value, __ctx, __specs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_floating_point {
    pub __parser: __parser,
}

impl __formatter_floating_point {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser: __parser::new() } }

    #[inline]
    pub unsafe fn parse(this: *mut Self, __ctx: *mut basic_format_parse_context) -> __wrap_iter<*const i8> {
        let result = __parser::__parse(&raw mut (*this).__parser, __ctx, FIELDS_FLOATING_POINT);
        __process_parsed_floating_point(&raw mut (*this).__parser, c"a floating-point".as_ptr());
        result
    }

    #[inline]
    pub unsafe fn format<_Tp: Copy>(
        self,
        __value: _Tp,
        __ctx: *mut basic_format_context,
    ) -> back_insert_iterator<__output_buffer>
    where
        _Tp: FormatFloatingPoint,
    {
        <_Tp as FormatFloatingPoint>::__format_floating_point(
            __value,
            __ctx,
            self.__parser.__get_parsed_std_specifications(__ctx),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterF32 {
    pub base: __formatter_floating_point,
}

impl FormatterF32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_floating_point::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterF64 {
    pub base: __formatter_floating_point,
}

impl FormatterF64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_floating_point::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterRtf80 {
    pub base: __formatter_floating_point,
}

impl FormatterRtf80 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_floating_point::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_integer {
    pub __parser: __parser,
}

impl __formatter_integer {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser: __parser::new() } }

    #[inline]
    pub unsafe fn parse(this: *mut Self, __ctx: *mut basic_format_parse_context) -> __wrap_iter<*const i8> {
        let result = __parser::__parse(&raw mut (*this).__parser, __ctx, FIELDS_INTEGRAL);
        __process_parsed_integer(&raw mut (*this).__parser, c"an integer".as_ptr());
        result
    }

    #[inline]
    pub unsafe fn format<_Tp: Copy>(
        self,
        __value: _Tp,
        __ctx: *mut basic_format_context,
    ) -> back_insert_iterator<__output_buffer>
    where
        _Tp: FormatChar + FormatInteger_2,
    {
        let specs = self.__parser.__get_parsed_std_specifications(__ctx);
        if specs.__std.__type == __type_::CHAR {
            return <_Tp as FormatChar>::__format_char(__value, basic_format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        <_Tp as FormatInteger_2>::__format_integer(__value, __ctx, specs)
    }

    #[inline]
    pub unsafe fn format_i64(
        self,
        __value: i64,
        __ctx: *mut basic_format_context,
    ) -> back_insert_iterator<__output_buffer> {
        let specs = self.__parser.__get_parsed_std_specifications(__ctx);
        if specs.__std.__type == __type_::CHAR {
            return __format_char_i64(__value, basic_format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        __format_integer_isize(__value as isize, __ctx, specs)
    }

    #[inline]
    pub unsafe fn format_2<_Tp: Copy>(
        self,
        __value: _Tp,
        __ctx: *mut basic_format_context,
    ) -> back_insert_iterator<__output_buffer>
    where
        _Tp: FormatChar_2 + FormatInteger,
    {
        let specs = self.__parser.__get_parsed_std_specifications(__ctx);
        if specs.__std.__type == __type_::CHAR {
            return <_Tp as FormatChar_2>::__format_char(__value, basic_format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        <_Tp as FormatInteger>::__format_integer(__value, __ctx, specs, false)
    }

    #[inline]
    pub unsafe fn format_u64(
        self,
        __value: u64,
        __ctx: *mut basic_format_context,
    ) -> back_insert_iterator<__output_buffer> {
        let specs = self.__parser.__get_parsed_std_specifications(__ctx);
        if specs.__std.__type == __type_::CHAR {
            return __format_char_u64(__value, basic_format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        __format_integer_with_negative_usize(__value as usize, __ctx, specs, false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterI32 {
    pub base: __formatter_integer,
}

impl FormatterI32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterI64 {
    pub base: __formatter_integer,
}

impl FormatterI64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterI128 {
    pub base: __formatter_integer,
}

impl FormatterI128 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterU32 {
    pub base: __formatter_integer,
}

impl FormatterU32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterU64 {
    pub base: __formatter_integer,
}

impl FormatterU64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterU128 {
    pub base: __formatter_integer,
}

impl FormatterU128 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_integer::new() } }
}

//
// Generic
//

#[inline]
pub unsafe fn __insert_sign_i8_ptr(mut __buf: *mut i8, __negative: bool, __sign: __sign) -> *mut i8 {
    if __negative {
        let v = __buf;
        __buf = v.add(1);
        *v = b'-' as i8;
    } else {
        match __sign {
            __sign_::DEFAULT | __sign_::MINUS => {
                // No sign added.
            }
            __sign_::PLUS => {
                let v = __buf;
                __buf = v.add(1);
                *v = b'+' as i8;
            }
            __sign_::SPACE => {
                let v = __buf;
                __buf = v.add(1);
                *v = b' ' as i8;
            }
            _ => {}
        }
    }
    __buf
}

#[inline]
pub unsafe fn __insert_sign_i8_ptr___wrap_iter(
    mut __buf: __wrap_iter<*mut i8>,
    __negative: bool,
    __sign: __sign,
) -> __wrap_iter<*mut i8> {
    if __negative {
        *__wrap_iter::<*mut i8>::post_inc(&raw mut __buf, 0).deref() = b'-' as i8;
    } else {
        match __sign {
            __sign_::DEFAULT | __sign_::MINUS => {
                // No sign added.
            }
            __sign_::PLUS => {
                *__wrap_iter::<*mut i8>::post_inc(&raw mut __buf, 0).deref() = b'+' as i8;
            }
            __sign_::SPACE => {
                *__wrap_iter::<*mut i8>::post_inc(&raw mut __buf, 0).deref() = b' ' as i8;
            }
            _ => {}
        }
    }
    __buf
}

/// *
/// Determines the required grouping based on the size of the input.
///
/// The grouping's last element will be repeated. For simplicity this repeating
/// is unwrapped based on the length of the input. (When the input is short some
/// groups are not processed.)
///
/// @returns The size of the groups to write. This means the number of
/// separator characters written is size() - 1.
///
/// @note Since zero-sized groups cause issues they are silently ignored.
///
/// @note The grouping field of the locale is always a @c std::string,
/// regardless whether the @c std::numpunct's type is @c char or @c wchar_t.
#[inline]
pub unsafe fn __determine_grouping(ret: *mut basic_string<i8>, mut __size: isize, __grouping: *const basic_string<i8>) {
    <basic_string<i8>>::construct(ret);
    let _r = rt::guard(ret);
    let end = <basic_string<i8>>::end_const(__grouping).sub(1);
    let mut ptr = <basic_string<i8>>::begin_const(__grouping);
    loop {
        __size = __size.wrapping_sub(*ptr.deref() as isize);
        if __size > 0 {
            <basic_string<i8>>::push_back(ret, *ptr.deref());
        } else {
            // __size <= 0 so the value pushed will be <= *__ptr.
            <basic_string<i8>>::push_back(ret, (*ptr.deref()).wrapping_add(__size as i8));
            core::mem::forget(_r);
            return;
        }
        // Proceed to the next group.
        if !eq_wrap_iter_wrap_iter::<i8>(ptr, end) {
            loop {
                __wrap_iter::<*const i8>::inc(&raw mut ptr);
                // Skip grouping with a width of 0.
                if !(*ptr.deref() == 0 && !eq_wrap_iter_wrap_iter::<i8>(ptr, end)) {
                    break;
                }
            }
        }
    }
}

pub trait FormatChar: Sized {
    unsafe fn __format_char(
        __value: Self,
        __out_it: back_insert_iterator<__output_buffer>,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer>;
}

//
// Char
//

pub unsafe fn __format_char_i128(
    __value: i128,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // cmp_less and cmp_greater can't be used for character types.
    if __value < i8::MIN as i128 || __value > i8::MAX as i128 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_i8(
    __value: i8,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    let c = __value;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_i32(
    __value: i32,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // cmp_less and cmp_greater can't be used for character types.
    if __value < i8::MIN as i32 || __value > i8::MAX as i32 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_i64(
    __value: i64,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // cmp_less and cmp_greater can't be used for character types.
    if __value < i8::MIN as i64 || __value > i8::MAX as i64 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub trait FormatChar_2: Sized {
    unsafe fn __format_char(
        __value: Self,
        __out_it: back_insert_iterator<__output_buffer>,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer>;
}

pub unsafe fn __format_char_u128(
    __value: u128,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // cmp_less and cmp_greater can't be used for character types.
    // _CharT is signed _Tp is unsigned
    if __value > i8::MAX as u8 as u128 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_u32(
    __value: u32,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // cmp_less and cmp_greater can't be used for character types.
    // _CharT is signed _Tp is unsigned
    if __value > i8::MAX as u8 as u32 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_u64(
    __value: u64,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // cmp_less and cmp_greater can't be used for character types.
    // _CharT is signed _Tp is unsigned
    if __value > i8::MAX as u8 as u64 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_first_str(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

impl FormatChar for i128 {
    #[inline(always)]
    unsafe fn __format_char(
        __value: Self,
        __out_it: back_insert_iterator<__output_buffer>,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer> {
        __format_char_i128(__value, __out_it, __specs)
    }
}

impl FormatChar for i32 {
    #[inline(always)]
    unsafe fn __format_char(
        __value: Self,
        __out_it: back_insert_iterator<__output_buffer>,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer> {
        __format_char_i32(__value, __out_it, __specs)
    }
}

impl FormatChar_2 for u128 {
    #[inline(always)]
    unsafe fn __format_char(
        __value: Self,
        __out_it: back_insert_iterator<__output_buffer>,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer> {
        __format_char_u128(__value, __out_it, __specs)
    }
}

impl FormatChar_2 for u32 {
    #[inline(always)]
    unsafe fn __format_char(
        __value: Self,
        __out_it: back_insert_iterator<__output_buffer>,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer> {
        __format_char_u32(__value, __out_it, __specs)
    }
}

//
// Integer
//

/// * Wrapper around @ref to_chars, returning the output iterator.
pub unsafe fn __to_buffer_wrap_iter<_Tp: Copy>(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __value: _Tp,
    __base: i32,
) -> __wrap_iter<*mut i8>
where
    *mut i8: ToCharsIntegral<_Tp>,
{
    // TODO FMT Evaluate code overhead due to not calling the internal function
    // directly. (Should be zero overhead.)
    let r = to_chars_with_base::<_Tp>(to_address::<*mut i8>(__first), to_address::<*mut i8>(__last), __value, __base);
    let diff: isize = rt::ptr_diff(r.ptr, to_address::<*mut i8>(__first));
    __first.add(diff)
}

pub unsafe fn __write_using_decimal_separators(
    mut __out_it: back_insert_iterator<__output_buffer>,
    __begin: __wrap_iter<*mut i8>,
    mut __first: __wrap_iter<*mut i8>,
    mut __last: __wrap_iter<*mut i8>,
    __grouping: *mut basic_string<i8>,
    __sep: i8,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // [sign][prefix]
    // data
    let size = (sub_wrap_iter_ptr_ptr___wrap_iter::<i8>(__first, __begin)
        .wrapping_add(sub_wrap_iter_ptr_ptr___wrap_iter::<i8>(__last, __first)) as usize)
        .wrapping_add(<basic_string<i8>>::size(__grouping).wrapping_sub(1)) as i32; // number of separator characters
    let mut padding = __padding_size_result { __before: 0, __after: 0 };
    if __specs.__alignment() == __alignment_::ZERO_PADDING {
        // Write [sign][prefix].
        __out_it = __copy_first::<__wrap_iter<*mut i8>>(__begin, __first, __out_it);
        if __specs.__width > size {
            // Write zero padding.
            padding.__before = __specs.__width.wrapping_sub(size) as usize;
            __out_it = __fill(__out_it, __specs.__width.wrapping_sub(size) as usize, b'0' as i8);
        }
    } else {
        if __specs.__width > size {
            // Determine padding and write padding.
            padding = __padding_size(size as usize, __specs.__width as usize, __specs.__alignment());
            __out_it = __fill_code_point(__out_it, padding.__before, __specs.__fill);
        }
        // Write [sign][prefix].
        __out_it = __copy_first::<__wrap_iter<*mut i8>>(__begin, __first, __out_it);
    }
    let mut r = <basic_string<i8>>::rbegin(__grouping);
    let e = <basic_string<i8>>::rend(__grouping).sub(1);
    // The output is divided in small groups of numbers to write:
    // - A group before the first separator.
    // - A separator and a group, repeated for the number of separators.
    // - A group after the last separator.
    // This loop achieves that process by testing the termination condition
    // midway in the loop.
    //
    // TODO FMT This loop evaluates the loop invariant `__parser.__type !=
    // _Flags::_Type::__hexadecimal_upper_case` for every iteration. (This test
    // happens in the __write call.) Benchmark whether making two loops and
    // hoisting the invariant is worth the effort.
    loop {
        if __specs.__std.__type == __type_::HEXADECIMAL_UPPER_CASE {
            __last = __first.add(*r.deref_4() as isize);
            __out_it = __transform(__first, __last, __out_it, Some(__hex_to_upper));
            __first = __last;
        } else {
            __out_it = __copy_first_usize_i8_ptr___wrap_iter(__first, *r.deref_4() as usize, __out_it);
            __wrap_iter::<*mut i8>::add_assign(&raw mut __first, *r.deref_4() as isize);
        }
        if eq_reverse_iterator::<i8>(r, e) {
            break;
        }
        reverse_iterator::<__wrap_iter<*mut i8>>::inc(&raw mut r);
        back_insert_iterator::<__output_buffer>::assign::<i8>(
            back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                &raw mut __out_it,
                0,
            )),
            __sep,
        );
    }
    __fill_code_point(__out_it, padding.__after, __specs.__fill)
}

pub unsafe fn __format_integer_with_negative_and_begin<_Tp: Copy>(
    __value: _Tp,
    __ctx: *mut basic_format_context,
    mut __specs: __parsed_specifications,
    __negative: bool,
    __begin: __wrap_iter<*mut i8>,
    __end: __wrap_iter<*mut i8>,
    mut __prefix: *const i8,
    __base: i32,
) -> back_insert_iterator<__output_buffer>
where
    *mut i8: ToCharsIntegral<_Tp>,
{
    let mut first = __insert_sign_i8_ptr___wrap_iter(__begin, __negative, __specs.__std.__sign());
    if __specs.__std.__alternate_form() && !__prefix.is_null() {
        while *__prefix != 0 {
            *__wrap_iter::<*mut i8>::post_inc(&raw mut first, 0).deref() = *__prefix;
            __prefix = __prefix.add(1);
        }
    }
    let last = __to_buffer_wrap_iter::<_Tp>(first, __end, __value, __base);
    if __specs.__std.__locale_specific_form() {
        let np: *const numpunct = {
            rt::temp!(t, locale);
            basic_format_context::locale(t.p(), __ctx);
            use_facet(t.live())
        };
        let mut grouping = rt::room!(basic_string<i8>);
        numpunct::grouping(&raw mut grouping, np);
        let _grouping = rt::guard(&raw mut grouping);
        let size = sub_wrap_iter_ptr_ptr___wrap_iter::<i8>(last, first);
        // Writing the grouped form has more overhead than the normal output
        // routines. If there will be no separators written the locale-specific
        // form is identical to the normal routine. Test whether to grouped form
        // is required.
        if !<basic_string<i8>>::empty(&raw const grouping)
            && size > *<basic_string<i8>>::index_mut(&raw mut grouping, 0) as isize
        {
            return {
                rt::temp!(t, basic_string<i8>);
                __write_using_decimal_separators(
                    basic_format_context::out(__ctx),
                    __begin,
                    first,
                    last,
                    {
                        __determine_grouping(t.p(), size, &raw const grouping);
                        t.live()
                    },
                    numpunct::thousands_sep(np),
                    __specs,
                )
            };
        }
    }
    let mut out_it = basic_format_context::out(__ctx);
    if __specs.__alignment() != __alignment_::ZERO_PADDING {
        first = __begin;
    } else {
        // __buf contains [sign][prefix]data
        //                              ^ location of __first
        // The zero padding is done like:
        // - Write [sign][prefix]
        // - Write data right aligned with '0' as fill character.
        out_it = __copy_first::<__wrap_iter<*mut i8>>(__begin, first, out_it);
        __specs.set___alignment(__alignment_::RIGHT);
        __specs.__fill.__data[0] = b'0' as i8;
        let size = sub_wrap_iter_ptr_ptr___wrap_iter::<i8>(first, __begin) as i32;
        __specs.__width = __specs.__width.wrapping_sub(size.min(__specs.__width));
    }
    if __specs.__std.__type != __type_::HEXADECIMAL_UPPER_CASE {
        return __write_first::<*mut i8>(first, last, basic_format_context::out(__ctx), __specs);
    }
    __write_transformed(first, last, basic_format_context::out(__ctx), __specs, Some(__hex_to_upper))
}

pub trait FormatInteger: Sized {
    unsafe fn __format_integer(
        __value: Self,
        __ctx: *mut basic_format_context,
        __specs: __parsed_specifications,
        __negative: bool,
    ) -> back_insert_iterator<__output_buffer>;
}

pub unsafe fn __format_integer_with_negative_u128(
    __value: u128,
    __ctx: *mut basic_format_context,
    __specs: __parsed_specifications,
    __negative: bool,
) -> back_insert_iterator<__output_buffer> {
    match __specs.__std.__type {
        __type_::BINARY_LOWER_CASE => {
            rt::local!(array, array<i8, 131>);
            __format_integer_with_negative_and_begin::<u128>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 131>::begin(array),
                array::<i8, 131>::end(array),
                c"0b".as_ptr(),
                2,
            )
        }
        __type_::BINARY_UPPER_CASE => {
            rt::local!(array, array<i8, 131>);
            __format_integer_with_negative_and_begin::<u128>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 131>::begin(array),
                array::<i8, 131>::end(array),
                c"0B".as_ptr(),
                2,
            )
        }
        __type_::OCTAL => {
            // Octal is special; if __value == 0 there's no prefix.
            rt::local!(array, array<i8, 45>);
            __format_integer_with_negative_and_begin::<u128>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 45>::begin(array),
                array::<i8, 45>::end(array),
                if __value != 0 { c"0".as_ptr() } else { std::ptr::null::<i8>() },
                8,
            )
        }
        __type_::DEFAULT | __type_::DECIMAL => {
            rt::local!(array, array<i8, 40>);
            __format_integer_with_negative_and_begin::<u128>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 40>::begin(array),
                array::<i8, 40>::end(array),
                std::ptr::null::<i8>(),
                10,
            )
        }
        __type_::HEXADECIMAL_LOWER_CASE => {
            rt::local!(array, array<i8, 35>);
            __format_integer_with_negative_and_begin::<u128>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 35>::begin(array),
                array::<i8, 35>::end(array),
                c"0x".as_ptr(),
                16,
            )
        }
        __type_::HEXADECIMAL_UPPER_CASE => {
            rt::local!(array, array<i8, 35>);
            __format_integer_with_negative_and_begin::<u128>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 35>::begin(array),
                array::<i8, 35>::end(array),
                c"0X".as_ptr(),
                16,
            )
        }
        _ => __libcpp_unreachable(),
    }
}

pub unsafe fn __format_integer_with_negative_u32(
    __value: u32,
    __ctx: *mut basic_format_context,
    __specs: __parsed_specifications,
    __negative: bool,
) -> back_insert_iterator<__output_buffer> {
    match __specs.__std.__type {
        __type_::BINARY_LOWER_CASE => {
            rt::local!(array, array<i8, 35>);
            __format_integer_with_negative_and_begin::<u32>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 35>::begin(array),
                array::<i8, 35>::end(array),
                c"0b".as_ptr(),
                2,
            )
        }
        __type_::BINARY_UPPER_CASE => {
            rt::local!(array, array<i8, 35>);
            __format_integer_with_negative_and_begin::<u32>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 35>::begin(array),
                array::<i8, 35>::end(array),
                c"0B".as_ptr(),
                2,
            )
        }
        __type_::OCTAL => {
            // Octal is special; if __value == 0 there's no prefix.
            rt::local!(array, array<i8, 13>);
            __format_integer_with_negative_and_begin::<u32>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 13>::begin(array),
                array::<i8, 13>::end(array),
                if __value != 0 { c"0".as_ptr() } else { std::ptr::null::<i8>() },
                8,
            )
        }
        __type_::DEFAULT | __type_::DECIMAL => {
            rt::local!(array, array<i8, 11>);
            __format_integer_with_negative_and_begin::<u32>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 11>::begin(array),
                array::<i8, 11>::end(array),
                std::ptr::null::<i8>(),
                10,
            )
        }
        __type_::HEXADECIMAL_LOWER_CASE => {
            rt::local!(array, array<i8, 11>);
            __format_integer_with_negative_and_begin::<u32>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 11>::begin(array),
                array::<i8, 11>::end(array),
                c"0x".as_ptr(),
                16,
            )
        }
        __type_::HEXADECIMAL_UPPER_CASE => {
            rt::local!(array, array<i8, 11>);
            __format_integer_with_negative_and_begin::<u32>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 11>::begin(array),
                array::<i8, 11>::end(array),
                c"0X".as_ptr(),
                16,
            )
        }
        _ => __libcpp_unreachable(),
    }
}

pub unsafe fn __format_integer_with_negative_usize(
    __value: usize,
    __ctx: *mut basic_format_context,
    __specs: __parsed_specifications,
    __negative: bool,
) -> back_insert_iterator<__output_buffer> {
    match __specs.__std.__type {
        __type_::BINARY_LOWER_CASE => {
            rt::local!(array, array<i8, 67>);
            __format_integer_with_negative_and_begin::<usize>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 67>::begin(array),
                array::<i8, 67>::end(array),
                c"0b".as_ptr(),
                2,
            )
        }
        __type_::BINARY_UPPER_CASE => {
            rt::local!(array, array<i8, 67>);
            __format_integer_with_negative_and_begin::<usize>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 67>::begin(array),
                array::<i8, 67>::end(array),
                c"0B".as_ptr(),
                2,
            )
        }
        __type_::OCTAL => {
            // Octal is special; if __value == 0 there's no prefix.
            rt::local!(array, array<i8, 24>);
            __format_integer_with_negative_and_begin::<usize>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 24>::begin(array),
                array::<i8, 24>::end(array),
                if __value != 0 { c"0".as_ptr() } else { std::ptr::null::<i8>() },
                8,
            )
        }
        __type_::DEFAULT | __type_::DECIMAL => {
            rt::local!(array, array<i8, 21>);
            __format_integer_with_negative_and_begin::<usize>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 21>::begin(array),
                array::<i8, 21>::end(array),
                std::ptr::null::<i8>(),
                10,
            )
        }
        __type_::HEXADECIMAL_LOWER_CASE => {
            rt::local!(array, array<i8, 19>);
            __format_integer_with_negative_and_begin::<usize>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 19>::begin(array),
                array::<i8, 19>::end(array),
                c"0x".as_ptr(),
                16,
            )
        }
        __type_::HEXADECIMAL_UPPER_CASE => {
            rt::local!(array, array<i8, 19>);
            __format_integer_with_negative_and_begin::<usize>(
                __value,
                __ctx,
                __specs,
                __negative,
                array::<i8, 19>::begin(array),
                array::<i8, 19>::end(array),
                c"0X".as_ptr(),
                16,
            )
        }
        _ => __libcpp_unreachable(),
    }
}

impl FormatInteger for u128 {
    #[inline(always)]
    unsafe fn __format_integer(
        __value: Self,
        __ctx: *mut basic_format_context,
        __specs: __parsed_specifications,
        __negative: bool,
    ) -> back_insert_iterator<__output_buffer> {
        __format_integer_with_negative_u128(__value, __ctx, __specs, __negative)
    }
}

impl FormatInteger for u32 {
    #[inline(always)]
    unsafe fn __format_integer(
        __value: Self,
        __ctx: *mut basic_format_context,
        __specs: __parsed_specifications,
        __negative: bool,
    ) -> back_insert_iterator<__output_buffer> {
        __format_integer_with_negative_u32(__value, __ctx, __specs, __negative)
    }
}

pub trait FormatInteger_2: Sized {
    unsafe fn __format_integer(
        __value: Self,
        __ctx: *mut basic_format_context,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer>;
}

pub unsafe fn __format_integer_i128(
    __value: i128,
    __ctx: *mut basic_format_context,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - alternate form may insert a prefix string.
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a positive unsigned value.
    // The function @ref __insert_sign will a '-' when the value was negative.
    let mut r = __to_unsigned_like(__value);
    let negative = __value < 0;
    if negative {
        r = __complement(r);
    }
    __format_integer_with_negative_u128(r, __ctx, __specs, negative)
}

pub unsafe fn __format_integer_i32(
    __value: i32,
    __ctx: *mut basic_format_context,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - alternate form may insert a prefix string.
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a positive unsigned value.
    // The function @ref __insert_sign will a '-' when the value was negative.
    let mut r = __to_unsigned_like_i32(__value);
    let negative = __value < 0;
    if negative {
        r = charconv::__complement(r);
    }
    __format_integer_with_negative_u32(r, __ctx, __specs, negative)
}

pub unsafe fn __format_integer_isize(
    __value: isize,
    __ctx: *mut basic_format_context,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - alternate form may insert a prefix string.
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a positive unsigned value.
    // The function @ref __insert_sign will a '-' when the value was negative.
    let mut r = type_traits::__to_unsigned_like(__value);
    let negative = __value < 0;
    if negative {
        r = __complement_usize(r);
    }
    __format_integer_with_negative_usize(r, __ctx, __specs, negative)
}

impl FormatInteger_2 for i128 {
    #[inline(always)]
    unsafe fn __format_integer(
        __value: Self,
        __ctx: *mut basic_format_context,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer> {
        __format_integer_i128(__value, __ctx, __specs)
    }
}

impl FormatInteger_2 for i32 {
    #[inline(always)]
    unsafe fn __format_integer(
        __value: Self,
        __ctx: *mut basic_format_context,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer> {
        __format_integer_i32(__value, __ctx, __specs)
    }
}

pub static BOOL_STRINGS_TRUE: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"true".as_ptr(),
        __size: 4,
        _of: std::marker::PhantomData,
    });

pub static BOOL_STRINGS_FALSE: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"false".as_ptr(),
        __size: 5,
        _of: std::marker::PhantomData,
    });

pub unsafe fn __format_bool(
    __value: bool,
    __ctx: *mut basic_format_context,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    if __specs.__std.__locale_specific_form() {
        let np: *const numpunct = {
            rt::temp!(t, locale);
            basic_format_context::locale(t.p(), __ctx);
            use_facet(t.live())
        };
        let mut str_ = rt::room!(basic_string<i8>);
        if __value {
            numpunct::truename(&raw mut str_, np);
        } else {
            numpunct::falsename(&raw mut str_, np);
        }
        let _str = rt::guard(&raw mut str_);
        return __write_string_no_precision(
            <basic_string<i8>>::to_string_view(&raw const str_),
            basic_format_context::out(__ctx),
            __specs,
        );
    }
    let mut str_: basic_string_view<i8, CharTraitsI8> =
        if __value { *BOOL_STRINGS_TRUE.p() } else { *BOOL_STRINGS_FALSE.p() };
    __write_first::<*const i8>(str_.begin(), str_.end(), basic_format_context::out(__ctx), __specs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __padding_size_result {
    pub __before: usize,
    pub __after: usize,
}

#[inline]
pub unsafe fn __padding_size(__size: usize, __width: usize, __align: __alignment) -> __padding_size_result {
    let fill = __width.wrapping_sub(__size);
    match __align {
        __alignment_::ZERO_PADDING => {
            __libcpp_unreachable();
        }
        __alignment_::LEFT => return __padding_size_result { __before: 0, __after: fill },
        __alignment_::CENTER => {
            // The extra padding is divided per [format.string.std]/3
            // __before = floor(__fill, 2);
            // __after = ceil(__fill, 2);
            let before = fill / 2;
            let after = fill.wrapping_sub(before);
            return __padding_size_result { __before: before, __after: after };
        }
        __alignment_::DEFAULT | __alignment_::RIGHT => return __padding_size_result { __before: fill, __after: 0 },
        _ => {}
    }
    __libcpp_unreachable()
}

/// Copy wrapper.
///
/// This uses a "mass output function" of __format::__output_buffer when possible.
pub unsafe fn __copy(
    __str: basic_string_view<i8, CharTraitsI8>,
    __out_it: back_insert_iterator<__output_buffer>,
) -> back_insert_iterator<__output_buffer> {
    __output_buffer::__copy(__out_it.__get_container(), __str);
    __out_it
}

pub unsafe fn __copy_first<_Iterator: Copy>(
    __first: _Iterator,
    __last: _Iterator,
    __out_it: back_insert_iterator<__output_buffer>,
) -> back_insert_iterator<__output_buffer>
where
    basic_string_view<i8, CharTraitsI8>: New<_Iterator>,
{
    __copy(<basic_string_view<i8, CharTraitsI8> as New<_Iterator>>::new(__first, __last), __out_it)
}

pub unsafe fn __copy_first_usize_i8_ptr(
    __first: *mut i8,
    __n: usize,
    __out_it: back_insert_iterator<__output_buffer>,
) -> back_insert_iterator<__output_buffer> {
    __copy(basic_string_view::<i8, CharTraitsI8>::with_s(__first, __n), __out_it)
}

pub unsafe fn __copy_first_usize_i8_ptr___wrap_iter(
    __first: __wrap_iter<*mut i8>,
    __n: usize,
    __out_it: back_insert_iterator<__output_buffer>,
) -> back_insert_iterator<__output_buffer> {
    __copy(basic_string_view::<i8, CharTraitsI8>::with_s(to_address::<*mut i8>(__first), __n), __out_it)
}

/// Transform wrapper.
///
/// This uses a "mass output function" of __format::__output_buffer when possible.
pub unsafe fn __transform(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __out_it: back_insert_iterator<__output_buffer>,
    __operation: Option<unsafe fn(i8) -> i8>,
) -> back_insert_iterator<__output_buffer> {
    __output_buffer::__transform(__out_it.__get_container(), __first, __last, __operation);
    __out_it
}

/// Fill wrapper.
///
/// This uses a "mass output function" of __format::__output_buffer when possible.
pub unsafe fn __fill(
    __out_it: back_insert_iterator<__output_buffer>,
    __n: usize,
    __value: i8,
) -> back_insert_iterator<__output_buffer> {
    __output_buffer::__fill(__out_it.__get_container(), __n, __value);
    __out_it
}

pub unsafe fn __fill_code_point(
    mut __out_it: back_insert_iterator<__output_buffer>,
    __n: usize,
    mut __value: __code_point,
) -> back_insert_iterator<__output_buffer> {
    let bytes = countl_one(__value.__data[0] as u8) as usize;
    if bytes == 0 {
        return __fill(__out_it, __n, __value.__data[0]);
    }
    for _ in 0..__n {
        __out_it =
            __copy_first::<*mut i8>(&raw mut __value.__data[0], (&raw mut __value.__data[0]).add(bytes), __out_it);
    }
    __out_it
}

/// Writes the input to the output with the required padding.
///
/// Since the output column width is specified the function can be used for
/// ASCII and Unicode output.
///
/// \pre \a __size <= \a __width. Using this function when this pre-condition
///      doesn't hold incurs an unwanted overhead.
///
/// \param __str       The string to write.
/// \param __out_it    The output iterator to write to.
/// \param __specs     The parsed formatting specifications.
/// \param __size      The (estimated) output column width. When the elements
///                    to be written are ASCII the following condition holds
///                    \a __size == \a __last - \a __first.
///
/// \returns           An iterator pointing beyond the last element written.
///
/// \note The type of the elements in range [\a __first, \a __last) can differ
/// from the type of \a __specs. Integer output uses \c std::to_chars for its
/// conversion, which means the [\a __first, \a __last) always contains elements
/// of the type \c char.
pub unsafe fn __write(
    __str: basic_string_view<i8, CharTraitsI8>,
    mut __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
    __size: isize,
) -> back_insert_iterator<__output_buffer> {
    if __size >= __specs.__width as isize {
        return __copy(__str, __out_it);
    }
    let padding = __padding_size(__size as usize, __specs.__width as usize, __specs.__std.__alignment());
    __out_it = __fill_code_point(__out_it, padding.__before, __specs.__fill);
    __out_it = __copy(__str, __out_it);
    __fill_code_point(__out_it, padding.__after, __specs.__fill)
}

pub unsafe fn __write_first_with_size_i8(
    __first: *mut i8,
    __last: *mut i8,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
    __size: isize,
) -> back_insert_iterator<__output_buffer> {
    rt::check!(
        __first <= __last,
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:233: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write(basic_string_view::<i8, CharTraitsI8>::with_begin(__first, __last), __out_it, __specs, __size)
}

pub unsafe fn __write_first_with_size_str(
    __first: *const i8,
    __last: *const i8,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
    __size: isize,
) -> back_insert_iterator<__output_buffer> {
    rt::check!(
        __first <= __last,
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:233: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write(basic_string_view::<i8, CharTraitsI8>::with_begin_str(__first, __last), __out_it, __specs, __size)
}

pub unsafe fn __write_first_with_size<T: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
    __size: isize,
) -> back_insert_iterator<__output_buffer>
where
    __wrap_iter<T>: Cmp,
    basic_string_view<i8, CharTraitsI8>: New<__wrap_iter<T>>,
{
    rt::check!(
        le_2(<__wrap_iter<T> as Cmp>::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }),
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:233: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write(
        <basic_string_view<i8, CharTraitsI8> as New<__wrap_iter<T>>>::new(__first, __last),
        __out_it,
        __specs,
        __size,
    )
}

/// \overload
///
/// Calls the function above where \a __size = \a __last - \a __first.
pub unsafe fn __write_first_i8(
    __first: *mut i8,
    __last: *mut i8,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    rt::check!(
        __first <= __last,
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:246: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_first_with_size_i8(__first, __last, __out_it, __specs, rt::ptr_diff(__last, __first))
}

pub unsafe fn __write_first_str(
    __first: *const i8,
    __last: *const i8,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    rt::check!(
        __first <= __last,
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:246: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_first_with_size_str(__first, __last, __out_it, __specs, rt::ptr_diff(__last, __first))
}

pub unsafe fn __write_first<T: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer>
where
    __wrap_iter<T>: Cmp + Sub<T>,
    basic_string_view<i8, CharTraitsI8>: New<__wrap_iter<T>>,
{
    rt::check!(
        le_2(<__wrap_iter<T> as Cmp>::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }),
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:246: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_first_with_size::<T>(__first, __last, __out_it, __specs, <__wrap_iter<T> as Sub<T>>::sub(__last, __first))
}

pub unsafe fn __write_transformed(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
    __op: Option<unsafe fn(i8) -> i8>,
) -> back_insert_iterator<__output_buffer> {
    rt::check!(
        le_2(cmp_ptr::<i8>(__first, __last), CmpUnspecifiedParam { _empty: 0 }),
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:260: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    let size = sub_wrap_iter_ptr_ptr___wrap_iter::<i8>(__last, __first);
    if size >= __specs.__width as isize {
        return __transform(__first, __last, __out_it, __op);
    }
    let padding = __padding_size(size as usize, __specs.__width as usize, __specs.__alignment());
    __out_it = __fill_code_point(__out_it, padding.__before, __specs.__fill);
    __out_it = __transform(__first, __last, __out_it, __op);
    __fill_code_point(__out_it, padding.__after, __specs.__fill)
}

/// Writes a string using format's width estimation algorithm.
///
/// \pre !__specs.__has_precision()
///
/// \note When \c _LIBCPP_HAS_UNICODE is false the function assumes the input is ASCII.
pub unsafe fn __write_string_no_precision(
    __str: basic_string_view<i8, CharTraitsI8>,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    // No padding -> copy the string
    if !__specs.__has_width() {
        return __copy(__str, __out_it);
    }
    // Note when the estimated width is larger than size there's no padding. So
    // there's no reason to get the real size when the estimate is larger than or
    // equal to the minimum field width.
    let size = __estimate_column_width(__str, __specs.__width as usize, __column_width_rounding_::UP).__width;
    __write(__str, __out_it, __specs, size as isize)
}

pub unsafe fn __truncate(__str: *mut basic_string_view<i8, CharTraitsI8>, __precision: i32) -> i32 {
    let result = __estimate_column_width(*__str, __precision as usize, __column_width_rounding_::DOWN);
    *__str = basic_string_view::<i8, CharTraitsI8>::with_begin_str___wrap_iter((*__str).begin(), result.__last);
    result.__width as i32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_pointer {
    pub __parser: __parser,
}

impl __formatter_pointer {
    #[inline]
    pub unsafe fn new() -> Self { Self { __parser: __parser::new() } }

    #[inline]
    pub unsafe fn parse(this: *mut Self, __ctx: *mut basic_format_parse_context) -> __wrap_iter<*const i8> {
        let result = __parser::__parse(&raw mut (*this).__parser, __ctx, FIELDS_POINTER);
        __process_display_type_pointer((*this).__parser.base.__type, c"a pointer".as_ptr());
        result
    }

    #[inline]
    pub unsafe fn format(
        self,
        __ptr: *const rt::c_void,
        __ctx: *mut basic_format_context,
    ) -> back_insert_iterator<__output_buffer> {
        let mut specs = self.__parser.__get_parsed_std_specifications(__ctx);
        specs.__std.set___alternate_form(true);
        specs.__std.__type = if specs.__std.__type == __type_::POINTER_UPPER_CASE {
            __type_::HEXADECIMAL_UPPER_CASE
        } else {
            __type_::HEXADECIMAL_LOWER_CASE
        };
        __format_integer_with_negative_usize(__ptr as usize, __ctx, specs, false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterVoid {
    pub base: __formatter_pointer,
}

impl FormatterVoid {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_pointer::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __formatter_string {
    pub __parser: __parser,
}

impl __formatter_string {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __parser: __parser::from_i8({
                let mut v = rt::room!(__parser_data);
                v.bits_0 = 0;
                v.set___alignment(__alignment_::LEFT);
                v.__type = __type_::DEFAULT;
                v.bits_2 = 0;
                v.bits_3 = 0;
                v.__width = 0;
                v.__precision = -1;
                v.__fill = __code_point { __data: [b' ' as i8, 0, 0, 0] };
                v
            }),
        }
    }

    #[inline]
    pub unsafe fn parse(this: *mut Self, __ctx: *mut basic_format_parse_context) -> __wrap_iter<*const i8> {
        let result = __parser::__parse(&raw mut (*this).__parser, __ctx, FIELDS_STRING);
        __process_display_type_string((*this).__parser.base.__type);
        result
    }

    #[inline]
    pub unsafe fn format(
        self,
        __str: basic_string_view<i8, CharTraitsI8>,
        __ctx: *mut basic_format_context,
    ) -> back_insert_iterator<__output_buffer> {
        __write_string(__str, basic_format_context::out(__ctx), self.__parser.__get_parsed_std_specifications(__ctx))
    }
}

/// Formatter const char*.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterStr {
    pub base: __formatter_string,
}

impl FormatterStr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_string::new() } }

    #[inline]
    pub unsafe fn format(
        self,
        __str: *const i8,
        __ctx: *mut basic_format_context,
    ) -> back_insert_iterator<__output_buffer> {
        // Converting the input to a basic_string_view means the data is looped over twice;
        // - once to determine the length, and
        // - once to process the data.
        //
        // This sounds slower than writing the output directly. However internally
        // the output algorithms have optimizations for "bulk" operations, which
        // makes this faster than a single-pass character-by-character output.
        self.base.format(basic_string_view::<i8, CharTraitsI8>::from_s(__str), __ctx)
    }
}

/// Formatter std::string_view.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterStringView {
    pub base: __formatter_string,
}

impl FormatterStringView {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_string::new() } }

    #[inline]
    pub unsafe fn format(
        self,
        __str: basic_string_view<i8, CharTraitsI8>,
        __ctx: *mut basic_format_context,
    ) -> back_insert_iterator<__output_buffer> {
        // Drop _Traits to have one std::basic_string_view formatter.
        self.base.format(basic_string_view::<i8, CharTraitsI8>::with_s(__str.data(), __str.size()), __ctx)
    }
}

pub type IndicConjunctBreakProperty = u8;
pub mod indic_conjunct_break_property {
    /// Values generated from the data files.
    pub const CONSONANT: u8 = 0;
    pub const EXTEND: u8 = 1;
    pub const LINKER: u8 = 2;
    /// The code unit has none of above properties.
    pub const NONE: u8 = 3;
}

/// The entries of the indic conjunct break property table.
///
/// The data is generated from
/// -  https://www.unicode.org/Public/UCD/latest/ucd/DerivedCoreProperties.txt
///
/// The data has 3 values
/// - bits [0, 1] The property. One of the values generated from the datafiles
///   of \ref __property
/// - bits [2, 10] The size of the range.
/// - bits [11, 31] The lower bound code point of the range. The upper bound of
///   the range is lower bound + size.
///
/// The 9 bits for the size allow a maximum range of 512 elements. Some ranges
/// in the Unicode tables are larger. They are stored in multiple consecutive
/// ranges in the data table. An alternative would be to store the sizes in a
/// separate 16-bit value. The original MSVC STL code had such an approach, but
/// this approach uses less space for the data and is about 4% faster in the
/// following benchmark.
/// libcxx/benchmarks/std_format_spec_string_unicode.bench.cpp
/// clang-format off
pub static ENTRIES_2: rt::Const<[u32; 403]> = rt::Const::new([
    0x001801bd, 0x00241819, 0x002c88b1, 0x002df801, 0x002e0805, 0x002e2005, 0x002e3801, 0x00308029, 0x00325851,
    0x00338001, 0x0036b019, 0x0036f815, 0x00373805, 0x0037500d, 0x00388801, 0x00398069, 0x003d3029, 0x003f5821,
    0x003fe801, 0x0040b00d, 0x0040d821, 0x00412809, 0x00414811, 0x0042c809, 0x0044b821, 0x0046505d, 0x0047187d,
    0x0048a890, 0x0049d001, 0x0049e001, 0x004a081d, 0x004a6802, 0x004a8819, 0x004ac01c, 0x004b1005, 0x004bc01c,
    0x004c0801, 0x004ca84c, 0x004d5018, 0x004d9000, 0x004db00c, 0x004de001, 0x004df001, 0x004e080d, 0x004e6802,
    0x004eb801, 0x004ee004, 0x004ef800, 0x004f1005, 0x004f8004, 0x004ff001, 0x00500805, 0x0051e001, 0x00520805,
    0x00523805, 0x00525809, 0x00528801, 0x00538005, 0x0053a801, 0x00540805, 0x0054a84c, 0x00555018, 0x00559004,
    0x0055a810, 0x0055e001, 0x00560811, 0x00563805, 0x00566802, 0x00571005, 0x0057c800, 0x0057d015, 0x00580801,
    0x0058a84c, 0x00595018, 0x00599004, 0x0059a810, 0x0059e001, 0x0059f005, 0x005a080d, 0x005a6802, 0x005aa809,
    0x005ae004, 0x005af800, 0x005b1005, 0x005b8800, 0x005c1001, 0x005df001, 0x005e0001, 0x005e6801, 0x005eb801,
    0x00600001, 0x00602001, 0x0060a84c, 0x0061503c, 0x0061e001, 0x0061f009, 0x00623009, 0x00625009, 0x00626802,
    0x0062a805, 0x0062c008, 0x00631005, 0x00640801, 0x0065e001, 0x0065f805, 0x00661001, 0x00663009, 0x0066500d,
    0x0066a805, 0x00671005, 0x00680005, 0x0068a894, 0x0069d805, 0x0069f001, 0x006a080d, 0x006a6802, 0x006ab801,
    0x006b1005, 0x006c0801, 0x006e5001, 0x006e7801, 0x006e9009, 0x006eb001, 0x006ef801, 0x00718801, 0x0071a019,
    0x0072381d, 0x00758801, 0x0075a021, 0x00764019, 0x0078c005, 0x0079a801, 0x0079b801, 0x0079c801, 0x007b8835,
    0x007c0011, 0x007c3005, 0x007c6829, 0x007cc88d, 0x007e3001, 0x0081680d, 0x00819015, 0x0081c805, 0x0081e805,
    0x0082c005, 0x0082f009, 0x0083880d, 0x00841001, 0x00842805, 0x00846801, 0x0084e801, 0x009ae809, 0x00b8900d,
    0x00b99009, 0x00ba9005, 0x00bb9005, 0x00bda005, 0x00bdb819, 0x00be3001, 0x00be4829, 0x00bee801, 0x00c05809,
    0x00c07801, 0x00c42805, 0x00c54801, 0x00c90009, 0x00c93805, 0x00c99001, 0x00c9c809, 0x00d0b805, 0x00d0d801,
    0x00d2b001, 0x00d2c019, 0x00d30001, 0x00d31001, 0x00d3281d, 0x00d39825, 0x00d3f801, 0x00d58079, 0x00d8000d,
    0x00d9a025, 0x00da1009, 0x00db5821, 0x00dc0005, 0x00dd100d, 0x00dd4015, 0x00df3001, 0x00df4005, 0x00df6801,
    0x00df7811, 0x00e1601d, 0x00e1b005, 0x00e68009, 0x00e6a031, 0x00e71019, 0x00e76801, 0x00e7a001, 0x00e7c005,
    0x00ee00fd, 0x01006801, 0x01068081, 0x01677809, 0x016bf801, 0x016f007d, 0x01815015, 0x0184c805, 0x0533780d,
    0x0533a025, 0x0534f005, 0x05378005, 0x05401001, 0x05403001, 0x05405801, 0x05412805, 0x05416001, 0x05462005,
    0x05470045, 0x0547f801, 0x0549301d, 0x054a3829, 0x054a9801, 0x054c0009, 0x054d9801, 0x054db00d, 0x054de005,
    0x054e0001, 0x054f2801, 0x05514815, 0x05518805, 0x0551a805, 0x05521801, 0x05526001, 0x0553e001, 0x05558001,
    0x05559009, 0x0555b805, 0x0555f005, 0x05560801, 0x05576005, 0x0557b001, 0x055f2801, 0x055f4001, 0x055f6801,
    0x07d8f001, 0x07f0003d, 0x07f1003d, 0x07fcf005, 0x080fe801, 0x08170001, 0x081bb011, 0x08500809, 0x08502805,
    0x0850600d, 0x0851c009, 0x0851f801, 0x08572805, 0x0869200d, 0x086b4811, 0x08755805, 0x0877e00d, 0x087a3029,
    0x087c100d, 0x08800801, 0x0881c039, 0x08838001, 0x08839805, 0x0883f809, 0x0885980d, 0x0885c805, 0x08861001,
    0x08880009, 0x08893811, 0x0889681d, 0x088b9801, 0x088c0005, 0x088db021, 0x088e0001, 0x088e480d, 0x088e7801,
    0x08917809, 0x0891a00d, 0x0891f001, 0x08920801, 0x0896f801, 0x0897181d, 0x08980005, 0x0899d805, 0x0899f001,
    0x089a0001, 0x089a6801, 0x089ab801, 0x089b3019, 0x089b8011, 0x089dc001, 0x089dd815, 0x089e1001, 0x089e2801,
    0x089e3809, 0x089e7009, 0x089e9001, 0x089f0805, 0x08a1c01d, 0x08a21009, 0x08a23001, 0x08a2f001, 0x08a58001,
    0x08a59815, 0x08a5d001, 0x08a5e801, 0x08a5f805, 0x08a61005, 0x08ad7801, 0x08ad900d, 0x08ade005, 0x08adf805,
    0x08aee005, 0x08b1981d, 0x08b1e801, 0x08b1f805, 0x08b55801, 0x08b56801, 0x08b5801d, 0x08b8e801, 0x08b8f801,
    0x08b9100d, 0x08b93811, 0x08c17821, 0x08c1c805, 0x08c98001, 0x08c9d80d, 0x08ca1801, 0x08cea00d, 0x08ced005,
    0x08cf0001, 0x08d00825, 0x08d19815, 0x08d1d80d, 0x08d23801, 0x08d28815, 0x08d2c809, 0x08d45031, 0x08d4c005,
    0x08e18019, 0x08e1c015, 0x08e1f801, 0x08e49055, 0x08e55019, 0x08e59005, 0x08e5a805, 0x08e98815, 0x08e9d001,
    0x08e9e005, 0x08e9f819, 0x08ea3801, 0x08ec8005, 0x08eca801, 0x08ecb801, 0x08f79805, 0x08f80005, 0x08f9b011,
    0x08fa0009, 0x08fad001, 0x09a20001, 0x09a23839, 0x0b08f02d, 0x0b096809, 0x0b578011, 0x0b598019, 0x0b7a7801,
    0x0b7c780d, 0x0b7f2001, 0x0b7f8005, 0x0de4e805, 0x0e7800b5, 0x0e798059, 0x0e8b2811, 0x0e8b6815, 0x0e8bd81d,
    0x0e8c2819, 0x0e8d500d, 0x0e921009, 0x0ed000d9, 0x0ed1d8c5, 0x0ed3a801, 0x0ed42001, 0x0ed4d811, 0x0ed50839,
    0x0f000019, 0x0f004041, 0x0f00d819, 0x0f011805, 0x0f013011, 0x0f047801, 0x0f098019, 0x0f157001, 0x0f17600d,
    0x0f27600d, 0x0f2f7005, 0x0f468019, 0x0f4a2019, 0x0f9fd811, 0x7001017d, 0x700803bd,
]);

#[inline]
pub unsafe fn __indic_conjunct_break_get_property(__code_point: u32) -> IndicConjunctBreakProperty {
    // The algorithm searches for the upper bound of the range and, when found,
    // steps back one entry. This algorithm is used since the code point can be
    // anywhere in the range. After a lower bound is found the next step is to
    // compare whether the code unit is indeed in the range.
    //
    // Since the entry contains a code unit, size, and property the code point
    // being sought needs to be adjusted. Just shifting the code point to the
    // proper position doesn't work; suppose an entry has property 0, size 1,
    // and lower bound 3. This results in the entry 0x1810.
    // When searching for code point 3 it will search for 0x1800, find 0x1810
    // and moves to the previous entry. Thus the lower bound value will never
    // be found.
    // The simple solution is to set the bits belonging to the property and
    // size. Then the upper bound for code point 3 will return the entry after
    // 0x1810. After moving to the previous entry the algorithm arrives at the
    // correct entry.
    let mut i: isize = rt::ptr_diff(
        algorithm::upper_bound::<*const u32, u32>(
            begin_const::<u32, 403>(ENTRIES_2.p()),
            end_const::<u32, 403>(ENTRIES_2.p()),
            &((__code_point << 11) | 0x7ff),
        ),
        ENTRIES_2.p() as *const u32,
    );
    if i == 0 {
        return indic_conjunct_break_property::NONE;
    }
    i = i.wrapping_sub(1);
    let upper_bound = (*(ENTRIES_2.p() as *const u32).offset(i) >> 11)
        + ((*(ENTRIES_2.p() as *const u32).offset(i) >> 2) & 0b1_1111_1111);
    if __code_point <= upper_bound {
        return (*(ENTRIES_2.p() as *const u32).offset(i) & 3) as IndicConjunctBreakProperty;
    }
    indic_conjunct_break_property::NONE
}

#[inline]
pub unsafe fn __throw_invalid_option_format_error(__id: *const i8, __option: *const i8) -> ! {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_4, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_5, basic_string<i8>);
    add_move_str(
        t_5.p(),
        {
            add_move_str(
                t_2.p(),
                {
                    add_move_str(
                        t_3.p(),
                        {
                            add_move_str(
                                t_4.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"The format specifier for ".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                __id,
                            );
                            t_4.live()
                        },
                        c" does not allow the ".as_ptr(),
                    );
                    t_3.live()
                },
                __option,
            );
            t_2.live()
        },
        c" option".as_ptr(),
    );
    __throw_format_error(<basic_string<i8>>::c_str(t_5.live()))
}

#[inline]
pub unsafe fn __throw_invalid_type_format_error(__id: *const i8) -> ! {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    add_move_str(
        t_3.p(),
        {
            add_move_str(
                t_2.p(),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"The type option contains an invalid value for ".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                __id,
            );
            t_2.live()
        },
        c" formatting argument".as_ptr(),
    );
    __throw_format_error(<basic_string<i8>>::c_str(t_3.live()))
}

#[inline]
pub unsafe fn __format_spec_parse_arg_id(
    __begin: __wrap_iter<*const i8>,
    __end: __wrap_iter<*const i8>,
    __ctx: *mut basic_format_parse_context,
) -> __parse_number_result {
    // This function is a wrapper to call the real parser. But it does the
    // validation for the pre-conditions and post-conditions.
    if eq_wrap_iter_wrap_iter::<i8>(__begin, __end) {
        __throw_format_error(c"End of input while parsing an argument index".as_ptr());
    }
    let mut r = __parse_arg_id(__begin, __end, __ctx);
    if eq_wrap_iter_wrap_iter::<i8>(r.__last, __end) || *r.__last.deref() as u8 != b'}' {
        __throw_format_error(c"The argument index is invalid".as_ptr());
    }
    __wrap_iter::<*const i8>::inc(&raw mut r.__last);
    r
}

#[inline]
pub unsafe fn __substitute_arg_id(__format_arg: basic_format_arg) -> u32 {
    // [format.string.std]/8
    //   If the corresponding formatting argument is not of integral type...
    // This wording allows char and bool too. LWG-3720 changes the wording to
    //    If the corresponding formatting argument is not of standard signed or
    //    unsigned integer type,
    // This means the 128-bit will not be valid anymore.
    // TODO FMT Verify this resolution is accepted and add a test to verify
    //          128-bit integrals fail and switch to visit_format_arg.
    __visit_format_arg_substitute_arg_id_closure(&mut SubstituteArgIdClosure { _empty: 0 }, __format_arg)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubstituteArgIdClosure {
    pub _empty: u8,
}

impl SubstituteArgIdClosure {
    #[inline]
    pub unsafe fn call<__arg_auto: Copy>(this: *const Self, __arg: __arg_auto) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        //
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }

    #[inline]
    pub unsafe fn call_i32(this: *const Self, __arg: i32) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        //
        if __arg < 0 {
            __throw_format_error(c"An argument index may not have a negative value".as_ptr());
        }
        if __arg as u32 > NUMBER_MAX {
            __throw_format_error(c"The value of the argument index exceeds its maximum value".as_ptr());
        }
        __arg as u32
    }

    #[inline]
    pub unsafe fn call_i64(this: *const Self, __arg: i64) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        //
        if __arg < 0 {
            __throw_format_error(c"An argument index may not have a negative value".as_ptr());
        }
        if __arg > NUMBER_MAX as i64 {
            __throw_format_error(c"The value of the argument index exceeds its maximum value".as_ptr());
        }
        __arg as u32
    }

    #[inline]
    pub unsafe fn call_monostate(this: *const Self, __arg: monostate) -> u32 {
        __throw_format_error(c"The argument index value is too large for the number of arguments supplied".as_ptr())
    }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, __arg: u32) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        //
        if __arg > NUMBER_MAX {
            __throw_format_error(c"The value of the argument index exceeds its maximum value".as_ptr());
        }
        __arg
    }

    #[inline]
    pub unsafe fn call_u64(this: *const Self, __arg: u64) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        //
        if __arg > NUMBER_MAX as u64 {
            __throw_format_error(c"The value of the argument index exceeds its maximum value".as_ptr());
        }
        __arg as u32
    }
}

impl<__arg_auto: Copy> container_utils::Call<__arg_auto, u32, __arg_auto, 0, 0, 0> for SubstituteArgIdClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: __arg_auto) -> u32 {
        SubstituteArgIdClosure::call::<__arg_auto>(this, __arg)
    }
}

/// These fields are a filter for which elements to parse.
///
/// They default to false so when a new field is added it needs to be opted in
/// explicitly.
#[repr(C, align(2))]
#[derive(Clone, Copy)]
pub struct __fields {
    pub bits_0: u8,
    pub bits_1: u8,
}

impl __fields {
    #[inline(always)]
    pub unsafe fn __sign(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 0, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___sign(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __alternate_form(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 1, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___alternate_form(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 1, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __zero_padding(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 2, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___zero_padding(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __precision(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 3, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___precision(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 3, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __locale_specific_form(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 4, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___locale_specific_form(&mut self, value: u16) {
        rt::bits_set(&raw mut self.bits_0, 4, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __type(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 5, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___type(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 5, 1, value as u8) }

    /// Determines the valid values for fill.
    ///
    /// Originally the fill could be any character except { and }. Range-based
    /// formatters use the colon to mark the beginning of the
    /// underlying-format-spec. To avoid parsing ambiguities these formatter
    /// specializations prohibit the use of the colon as a fill character.
    #[inline(always)]
    pub unsafe fn __use_range_fill(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 6, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___use_range_fill(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __clear_brackets(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 7, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___clear_brackets(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 7, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __consume_all(&self) -> u16 { rt::bits_get(&raw const self.bits_1, 0, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___consume_all(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_1, 0, 1, value as u8) }
}

/// By not placing this constant in the formatter class it's not duplicated for
/// char and wchar_t.
pub const FIELDS_BOOL: __fields = __fields { bits_0: 48, bits_1: 1 };

pub const FIELDS_INTEGRAL: __fields = __fields { bits_0: 55, bits_1: 1 };

pub const FIELDS_FLOATING_POINT: __fields = __fields { bits_0: 63, bits_1: 1 };

pub const FIELDS_STRING: __fields = __fields { bits_0: 40, bits_1: 1 };

pub const FIELDS_POINTER: __fields = __fields { bits_0: 36, bits_1: 1 };

#[inline]
pub unsafe fn __create_type_mask(__t: __type) -> u32 {
    let shift = __t as u32;
    if shift == 0 {
        return 1;
    }
    if shift > 31 {
        __throw_format_error(c"The type does not fit in the mask".as_ptr());
    }
    (1i32 << shift) as u32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __std {
    pub bits: u8,
    pub __type: __type,
}

impl __std {
    #[inline(always)]
    pub unsafe fn __alignment(&self) -> __alignment { rt::bits_get(&raw const self.bits, 0, 3) as __alignment }

    #[inline(always)]
    pub unsafe fn set___alignment(&mut self, value: __alignment) { rt::bits_set(&raw mut self.bits, 0, 3, value as u8) }

    #[inline(always)]
    pub unsafe fn __sign(&self) -> __sign { rt::bits_get(&raw const self.bits, 3, 2) as __sign }

    #[inline(always)]
    pub unsafe fn set___sign(&mut self, value: __sign) { rt::bits_set(&raw mut self.bits, 3, 2, value as u8) }

    #[inline(always)]
    pub unsafe fn __alternate_form(&self) -> bool { rt::bits_get(&raw const self.bits, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___alternate_form(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __locale_specific_form(&self) -> bool { rt::bits_get(&raw const self.bits, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___locale_specific_form(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 6, 1, value as u8)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __chrono {
    pub bits_0: u8,
    pub bits_1: u8,
}

impl __chrono {
    #[inline(always)]
    pub unsafe fn __alignment(&self) -> __alignment { rt::bits_get(&raw const self.bits_0, 0, 3) as __alignment }

    #[inline(always)]
    pub unsafe fn set___alignment(&mut self, value: __alignment) {
        rt::bits_set(&raw mut self.bits_0, 0, 3, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __locale_specific_form(&self) -> bool { rt::bits_get(&raw const self.bits_0, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___locale_specific_form(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_0, 3, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __hour(&self) -> bool { rt::bits_get(&raw const self.bits_0, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___hour(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 4, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __weekday_name(&self) -> bool { rt::bits_get(&raw const self.bits_0, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___weekday_name(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __weekday(&self) -> bool { rt::bits_get(&raw const self.bits_0, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___weekday(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __day_of_year(&self) -> bool { rt::bits_get(&raw const self.bits_0, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___day_of_year(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 7, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __week_of_year(&self) -> bool { rt::bits_get(&raw const self.bits_1, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___week_of_year(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_1, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __month_name(&self) -> bool { rt::bits_get(&raw const self.bits_1, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___month_name(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_1, 1, 1, value as u8) }
}

/// Contains the parsed formatting specifications.
///
/// This contains information for both the std-format-spec and the
/// chrono-format-spec. This results in some unused members for both
/// specifications. However these unused members don't increase the size
/// of the structure.
///
/// This struct doesn't cross ABI boundaries so its layout doesn't need to be
/// kept stable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __parsed_specifications {
    pub __std: __std,
    /// The requested width.
    ///
    /// When the format-spec used an arg-id for this field it has already been
    /// replaced with the value of that arg-id.
    pub __width: i32,
    /// The requested precision.
    ///
    /// When the format-spec used an arg-id for this field it has already been
    /// replaced with the value of that arg-id.
    pub __precision: i32,
    pub __fill: __code_point,
}

impl __parsed_specifications {
    /// The field __alignment_ is the first element in __std_ and __chrono_.
    /// This allows the code to always inspect this value regards which member
    /// of the union is the active member [class.union.general]/2.
    ///
    /// This is needed since the generic output routines handle the alignment of
    /// the output.
    #[inline(always)]
    pub unsafe fn __alignment(&self) -> __alignment {
        rt::bits_get_wide((&raw const self.__std).cast(), 0, 3) as __alignment
    }

    #[inline(always)]
    pub unsafe fn set___alignment(&mut self, value: __alignment) {
        rt::bits_set_wide((&raw mut self.__std).cast(), 0, 3, value as u64)
    }

    #[inline(always)]
    pub unsafe fn __chrono(&self) -> *mut __chrono { &raw const self.__std as *mut __chrono }
}

impl __parsed_specifications {
    #[inline]
    pub unsafe fn __has_width(self) -> bool { self.__width > 0 }

    #[inline]
    pub unsafe fn __has_precision(self) -> bool { self.__precision >= 0 }
}

/// The parser for the std-format-spec.
///
/// Note this class is a member of std::formatter specializations. It's
/// expected developers will create their own formatter specializations that
/// inherit from the std::formatter specializations. This means this class
/// must be ABI stable. To aid the stability the unused bits in the class are
/// set to zero. That way they can be repurposed if a future revision of the
/// Standards adds new fields to std-format-spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __parser {
    pub base: __parser_data,
}

impl __parser {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __parser_data::new() } }

    #[inline]
    pub unsafe fn from_i8(__data: __parser_data) -> Self { Self { base: __data } }

    /// Parses the format specification.
    ///
    /// Depending on whether the parsing is done compile-time or run-time
    /// the method slightly differs.
    /// - Only parses a field when it is in the __fields. Accepting all
    ///   fields and then validating the valid ones has a performance impact.
    ///   This is faster but gives slighly worse error messages.
    /// - At compile-time when a field is not accepted the parser will still
    ///   parse it and give an error when it's present. This gives a more
    ///   accurate error.
    /// The idea is that most times the format instead of the vformat
    /// functions are used. In that case the error will be detected during
    /// compilation and there is no need to pay for the run-time overhead.
    #[inline]
    pub unsafe fn __parse(
        this: *mut Self,
        __ctx: *mut basic_format_parse_context,
        __fields: __fields,
    ) -> __wrap_iter<*const i8> {
        let mut begin = basic_format_parse_context::begin(__ctx);
        let end = basic_format_parse_context::end(__ctx);
        if eq_wrap_iter_wrap_iter::<i8>(begin, end)
            || *begin.deref() as u8 == b'}'
            || (__fields.__use_range_fill() != 0 && *begin.deref() as u8 == b':')
        {
            return begin;
        }
        if Self::__parse_fill_align(this, &raw mut begin, end) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
            return begin;
        }
        if __fields.__sign() != 0 {
            if Self::__parse_sign(this, &raw mut begin) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                return begin;
            }
        }
        if __fields.__alternate_form() != 0 {
            if Self::__parse_alternate_form(this, &raw mut begin) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                return begin;
            }
        }
        if __fields.__zero_padding() != 0 {
            if Self::__parse_zero_padding(this, &raw mut begin) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                return begin;
            }
        }
        if Self::__parse_width(this, &raw mut begin, end, __ctx) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
            return begin;
        }
        if __fields.__precision() != 0 {
            if Self::__parse_precision(this, &raw mut begin, end, __ctx) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                return begin;
            }
        }
        if __fields.__locale_specific_form() != 0 {
            if Self::__parse_locale_specific_form(this, &raw mut begin) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                return begin;
            }
        }
        if __fields.__clear_brackets() != 0 {
            if Self::__parse_clear_brackets(this, &raw mut begin) && eq_wrap_iter_wrap_iter::<i8>(begin, end) {
                return begin;
            }
        }
        if __fields.__type() != 0 {
            Self::__parse_type(this, &raw mut begin);
        }
        if __fields.__consume_all() == 0 {
            return begin;
        }
        if !eq_wrap_iter_wrap_iter::<i8>(begin, end) && *begin.deref() as u8 != b'}' {
            __throw_format_error(c"The format specifier should consume the input or end with a '}'".as_ptr());
        }
        begin
    }

    /// Validates the selected the parsed data.
    ///
    /// The valid fields in the parser may depend on the display type
    /// selected. But the type is the last optional field, so by the time
    /// it's known an option can't be used, it already has been parsed.
    /// This does the validation again.
    ///
    /// For example an integral may have a sign, zero-padding, or alternate
    /// form when the type option is not 'c'. So the generic approach is:
    ///
    /// typename _ParseContext::iterator __result = __parser_.__parse(__ctx, __format_spec::__fields_integral);
    /// if (__parser.__type_ == __format_spec::__type::__char) {
    ///   __parser.__validate((__format_spec::__fields_bool, "an integer");
    ///   ... // more char adjustments
    /// } else {
    ///   ... // validate an integral type.
    /// }
    ///
    /// For some types all valid options need a second validation run, like
    /// boolean types.
    ///
    /// Depending on whether the validation is done at compile-time or
    /// run-time the error differs
    /// - run-time the exception is thrown and contains the type of field
    ///   being validated.
    /// - at compile-time the line with `std::__throw_format_error` is shown
    ///   in the output. In that case it's important for the error to be on one
    ///   line.
    /// Note future versions of C++ may allow better compile-time error
    /// reporting.
    #[inline]
    pub unsafe fn __validate(self, __fields: __fields, __id: *const i8, __type_mask: u32) {
        if __fields.__sign() == 0 && self.base.__sign() != __sign_::DEFAULT {
            __throw_invalid_option_format_error(__id, c"sign".as_ptr());
        }
        if __fields.__alternate_form() == 0 && self.base.__alternate_form() {
            __throw_invalid_option_format_error(__id, c"alternate form".as_ptr());
        }
        if __fields.__zero_padding() == 0 && self.base.__alignment() == __alignment_::ZERO_PADDING {
            __throw_invalid_option_format_error(__id, c"zero-padding".as_ptr());
        }
        if __fields.__precision() == 0 && self.base.__precision != -1 {
            // Works both when the precision has a value or an arg-id.
            __throw_invalid_option_format_error(__id, c"precision".as_ptr());
        }
        if __fields.__locale_specific_form() == 0 && self.base.__locale_specific_form() {
            __throw_invalid_option_format_error(__id, c"locale-specific form".as_ptr());
        }
        if (__create_type_mask(self.base.__type) & __type_mask) == 0 {
            __throw_invalid_type_format_error(__id);
        }
    }

    /// \returns the `__parsed_specifications` with the resolved dynamic sizes..
    #[inline]
    pub unsafe fn __get_parsed_std_specifications(self, __ctx: *mut basic_format_context) -> __parsed_specifications {
        __parsed_specifications {
            __std: {
                let mut v = rt::room!(__std);
                v.bits = 0;
                v.set___alignment(self.base.__alignment());
                v.set___sign(self.base.__sign());
                v.set___alternate_form(self.base.__alternate_form());
                v.set___locale_specific_form(self.base.__locale_specific_form());
                v.__type = self.base.__type;
                v
            },
            __width: self.__get_width(__ctx),
            __precision: self.__get_precision(__ctx),
            __fill: self.base.__fill,
        }
    }

    #[inline]
    pub unsafe fn __parse_alignment(this: *mut Self, __c: i8) -> bool {
        match __c {
            60 => {
                (*this).base.set___alignment(__alignment_::LEFT);
                return true;
            }
            94 => {
                (*this).base.set___alignment(__alignment_::CENTER);
                return true;
            }
            62 => {
                (*this).base.set___alignment(__alignment_::RIGHT);
                return true;
            }
            _ => {}
        }
        false
    }

    #[inline]
    pub unsafe fn __validate_fill_character(this: *mut Self, __fill: i8) {
        // The forbidden fill characters all code points formed from a single code unit, thus the
        // check can be omitted when more code units are used.
        if __fill as u8 == b'{' {
            __throw_format_error(c"The fill option contains an invalid value".as_ptr());
        }
    }

    /// range-fill and tuple-fill are identical
    #[inline]
    pub unsafe fn __parse_fill_align(
        this: *mut Self,
        __begin: *mut __wrap_iter<*const i8>,
        __end: __wrap_iter<*const i8>,
    ) -> bool {
        rt::check!(!eq_wrap_iter_wrap_iter::<i8>(*__begin, __end), __libcpp_verbose_abort(c"%s".as_ptr(), c"parser_std_format_spec.h:521: libc++ Hardening assertion __begin != __end failed: when called with an empty input the function will cause undefined behavior by evaluating data not in the input\n".as_ptr()));
        let mut view = __code_point_view::new(*__begin, __end);
        let consumed = __code_point_view::__consume(&raw mut view);
        if consumed.__status() != __consume_result::OK {
            __throw_format_error(c"The format specifier contains malformed Unicode characters".as_ptr());
        }
        if lt_strong_ordering_2(cmp::<i8>(view.__position(), __end), CmpUnspecifiedParam { _empty: 0 })
            && Self::__parse_alignment(this, *view.__position().deref())
        {
            let code_units = sub_wrap_iter::<i8>(view.__position(), *__begin);
            if code_units == 1 {
                // The forbidden fill characters all are code points encoded
                // in one code unit, thus the check can be omitted when more
                // code units are used.
                Self::__validate_fill_character(this, *(*__begin).deref());
            }
            crate::test_::shared::copies::lib::algorithm::copy_n_str(
                *__begin,
                code_units,
                &raw mut (*this).base.__fill.__data[0],
            );
            __wrap_iter::<*const i8>::add_assign_2(__begin, code_units.wrapping_add(1));
            return true;
        }
        if !Self::__parse_alignment(this, *(*__begin).deref()) {
            return false;
        }
        __wrap_iter::<*const i8>::inc(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_sign(this: *mut Self, __begin: *mut __wrap_iter<*const i8>) -> bool {
        match *(*__begin).deref() {
            45 => {
                (*this).base.set___sign(__sign_::MINUS);
            }
            43 => {
                (*this).base.set___sign(__sign_::PLUS);
            }
            32 => {
                (*this).base.set___sign(__sign_::SPACE);
            }
            _ => return false,
        }
        __wrap_iter::<*const i8>::inc(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_alternate_form(this: *mut Self, __begin: *mut __wrap_iter<*const i8>) -> bool {
        if *(*__begin).deref() as u8 != b'#' {
            return false;
        }
        (*this).base.set___alternate_form(true);
        __wrap_iter::<*const i8>::inc(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_zero_padding(this: *mut Self, __begin: *mut __wrap_iter<*const i8>) -> bool {
        if *(*__begin).deref() as u8 != b'0' {
            return false;
        }
        if (*this).base.__alignment() == __alignment_::DEFAULT {
            (*this).base.set___alignment(__alignment_::ZERO_PADDING);
        }
        __wrap_iter::<*const i8>::inc(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_width(
        this: *mut Self,
        __begin: *mut __wrap_iter<*const i8>,
        __end: __wrap_iter<*const i8>,
        __ctx: *mut basic_format_parse_context,
    ) -> bool {
        if *(*__begin).deref() as u8 == b'0' {
            __throw_format_error(c"The width option should not have a leading zero".as_ptr());
        }
        if *(*__begin).deref() as u8 == b'{' {
            let r = __format_spec_parse_arg_id(*__wrap_iter::<*const i8>::inc(__begin), __end, __ctx);
            (*this).base.set___width_as_arg(true);
            (*this).base.__width = r.__value as i32;
            *__begin = r.__last;
            return true;
        }
        if *(*__begin).deref() < b'0' as i8 || *(*__begin).deref() > b'9' as i8 {
            return false;
        }
        let r = __parse_number(*__begin, __end);
        (*this).base.__width = r.__value as i32;
        *__begin = r.__last;
        true
    }

    #[inline]
    pub unsafe fn __parse_precision(
        this: *mut Self,
        __begin: *mut __wrap_iter<*const i8>,
        __end: __wrap_iter<*const i8>,
        __ctx: *mut basic_format_parse_context,
    ) -> bool {
        if *(*__begin).deref() as u8 != b'.' {
            return false;
        }
        __wrap_iter::<*const i8>::inc(__begin);
        if eq_wrap_iter_wrap_iter::<i8>(*__begin, __end) {
            __throw_format_error(c"End of input while parsing format specifier precision".as_ptr());
        }
        if *(*__begin).deref() as u8 == b'{' {
            let arg_id = __format_spec_parse_arg_id(*__wrap_iter::<*const i8>::inc(__begin), __end, __ctx);
            (*this).base.set___precision_as_arg(true);
            (*this).base.__precision = arg_id.__value as i32;
            *__begin = arg_id.__last;
            return true;
        }
        if *(*__begin).deref() < b'0' as i8 || *(*__begin).deref() > b'9' as i8 {
            __throw_format_error(c"The precision option does not contain a value or an argument index".as_ptr());
        }
        let r = __parse_number(*__begin, __end);
        (*this).base.__precision = r.__value as i32;
        (*this).base.set___precision_as_arg(false);
        *__begin = r.__last;
        true
    }

    #[inline]
    pub unsafe fn __parse_locale_specific_form(this: *mut Self, __begin: *mut __wrap_iter<*const i8>) -> bool {
        if *(*__begin).deref() as u8 != b'L' {
            return false;
        }
        (*this).base.set___locale_specific_form(true);
        __wrap_iter::<*const i8>::inc(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_clear_brackets(this: *mut Self, __begin: *mut __wrap_iter<*const i8>) -> bool {
        if *(*__begin).deref() as u8 != b'n' {
            return false;
        }
        (*this).base.set___clear_brackets(true);
        __wrap_iter::<*const i8>::inc(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_type(this: *mut Self, __begin: *mut __wrap_iter<*const i8>) {
        // Determines the type. It does not validate whether the selected type is
        // valid. Most formatters have optional fields that are only allowed for
        // certain types. These parsers need to do validation after the type has
        // been parsed. So its easier to implement the validation for all types in
        // the specific parse function.
        match *(*__begin).deref() as u8 {
            b'A' => {
                (*this).base.__type = __type_::HEXFLOAT_UPPER_CASE;
            }
            b'B' => {
                (*this).base.__type = __type_::BINARY_UPPER_CASE;
            }
            b'E' => {
                (*this).base.__type = __type_::SCIENTIFIC_UPPER_CASE;
            }
            b'F' => {
                (*this).base.__type = __type_::FIXED_UPPER_CASE;
            }
            b'G' => {
                (*this).base.__type = __type_::GENERAL_UPPER_CASE;
            }
            b'X' => {
                (*this).base.__type = __type_::HEXADECIMAL_UPPER_CASE;
            }
            b'a' => {
                (*this).base.__type = __type_::HEXFLOAT_LOWER_CASE;
            }
            b'b' => {
                (*this).base.__type = __type_::BINARY_LOWER_CASE;
            }
            b'c' => {
                (*this).base.__type = __type_::CHAR;
            }
            b'd' => {
                (*this).base.__type = __type_::DECIMAL;
            }
            b'e' => {
                (*this).base.__type = __type_::SCIENTIFIC_LOWER_CASE;
            }
            b'f' => {
                (*this).base.__type = __type_::FIXED_LOWER_CASE;
            }
            b'g' => {
                (*this).base.__type = __type_::GENERAL_LOWER_CASE;
            }
            b'o' => {
                (*this).base.__type = __type_::OCTAL;
            }
            b'p' => {
                (*this).base.__type = __type_::POINTER_LOWER_CASE;
            }
            b'P' => {
                (*this).base.__type = __type_::POINTER_UPPER_CASE;
            }
            b's' => {
                (*this).base.__type = __type_::STRING;
            }
            b'x' => {
                (*this).base.__type = __type_::HEXADECIMAL_LOWER_CASE;
            }
            _ => return,
        }
        __wrap_iter::<*const i8>::inc(__begin);
    }

    #[inline]
    pub unsafe fn __get_width(self, __ctx: *mut basic_format_context) -> i32 {
        if !self.base.__width_as_arg() {
            return self.base.__width;
        }
        __substitute_arg_id(basic_format_context::arg(__ctx, self.base.__width as usize)) as i32
    }

    #[inline]
    pub unsafe fn __get_precision(self, __ctx: *mut basic_format_context) -> i32 {
        if !self.base.__precision_as_arg() {
            return self.base.__precision;
        }
        __substitute_arg_id(basic_format_context::arg(__ctx, self.base.__precision as usize)) as i32
    }
}

#[inline]
pub unsafe fn __process_display_type_string(__type: __type) {
    match __type {
        __type_::DEFAULT | __type_::STRING | __type_::DEBUG => {}
        _ => {
            __throw_format_error(
                c"The type option contains an invalid value for a string formatting argument".as_ptr(),
            );
        }
    }
}

#[inline]
pub unsafe fn __process_display_type_bool_string(__parser: *mut __parser, __id: *const i8) {
    (*__parser).__validate(FIELDS_BOOL, __id, u32::MAX);
    if (*__parser).base.__alignment() == __alignment_::DEFAULT {
        (*__parser).base.set___alignment(__alignment_::LEFT);
    }
}

#[inline]
pub unsafe fn __process_display_type_char(__parser: *mut __parser, __id: *const i8) {
    __process_display_type_bool_string(__parser, __id);
}

#[inline]
pub unsafe fn __process_parsed_bool(__parser: *mut __parser, __id: *const i8) {
    match (*__parser).base.__type {
        __type_::DEFAULT | __type_::STRING => {
            __process_display_type_bool_string(__parser, __id);
        }
        __type_::BINARY_LOWER_CASE
        | __type_::BINARY_UPPER_CASE
        | __type_::OCTAL
        | __type_::DECIMAL
        | __type_::HEXADECIMAL_LOWER_CASE
        | __type_::HEXADECIMAL_UPPER_CASE => {}
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[inline]
pub unsafe fn __process_parsed_char(__parser: *mut __parser, __id: *const i8) {
    match (*__parser).base.__type {
        __type_::DEFAULT | __type_::CHAR | __type_::DEBUG => {
            __process_display_type_char(__parser, __id);
        }
        __type_::BINARY_LOWER_CASE
        | __type_::BINARY_UPPER_CASE
        | __type_::OCTAL
        | __type_::DECIMAL
        | __type_::HEXADECIMAL_LOWER_CASE
        | __type_::HEXADECIMAL_UPPER_CASE => {}
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[inline]
pub unsafe fn __process_parsed_integer(__parser: *mut __parser, __id: *const i8) {
    match (*__parser).base.__type {
        __type_::DEFAULT
        | __type_::BINARY_LOWER_CASE
        | __type_::BINARY_UPPER_CASE
        | __type_::OCTAL
        | __type_::DECIMAL
        | __type_::HEXADECIMAL_LOWER_CASE
        | __type_::HEXADECIMAL_UPPER_CASE => {}
        __type_::CHAR => {
            __process_display_type_char(__parser, __id);
        }
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[inline]
pub unsafe fn __process_parsed_floating_point(__parser: *mut __parser, __id: *const i8) {
    match (*__parser).base.__type {
        __type_::DEFAULT | __type_::HEXFLOAT_LOWER_CASE | __type_::HEXFLOAT_UPPER_CASE => {
            // Precision specific behavior will be handled later.
        }
        __type_::SCIENTIFIC_LOWER_CASE
        | __type_::SCIENTIFIC_UPPER_CASE
        | __type_::FIXED_LOWER_CASE
        | __type_::FIXED_UPPER_CASE
        | __type_::GENERAL_LOWER_CASE
        | __type_::GENERAL_UPPER_CASE => {
            if !(*__parser).base.__precision_as_arg() && (*__parser).base.__precision == -1 {
                // Set the default precision for the call to to_chars.
                (*__parser).base.__precision = 6;
            }
        }
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[inline]
pub unsafe fn __process_display_type_pointer(__type: __type, __id: *const i8) {
    match __type {
        __type_::DEFAULT | __type_::POINTER_LOWER_CASE | __type_::POINTER_UPPER_CASE => {}
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __column_width_result {
    /// The number of output columns.
    pub __width: usize,
    /// One beyond the last code unit used in the estimation.
    ///
    /// This limits the original output to fit in the wanted number of columns.
    pub __last: __wrap_iter<*const i8>,
}

/// Since a column width can be two it's possible that the requested column
/// width can't be achieved. Depending on the intended usage the policy can be
/// selected.
/// - When used as precision the maximum width may not be exceeded and the
///   result should be "rounded down" to the previous boundary.
/// - When used as a width we're done once the minimum is reached, but
///   exceeding is not an issue. Rounding down is an issue since that will
///   result in writing fill characters. Therefore the result needs to be
///   "rounded up".
pub type __column_width_rounding = i32;
pub mod __column_width_rounding_ {
    pub const DOWN: i32 = 0;
    pub const UP: i32 = 1;
}

#[inline]
pub unsafe fn __estimate_column_width_grapheme_clustering(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __maximum: usize,
    __rounding: __column_width_rounding,
) -> __column_width_result {
    rt::local!(view = __extended_grapheme_cluster_view::construct(__first, __last));
    let mut result = __column_width_result { __width: 0, __last: __first };
    while !eq_wrap_iter_wrap_iter::<i8>(result.__last, __last) && result.__width <= __maximum {
        let cluster = __extended_grapheme_cluster_view::__consume(view);
        let width = __estimated_width(cluster.__code_point);
        // When the next entry would exceed the maximum width the previous width
        // might be returned. For example when a width of 100 is requested the
        // returned width might be 99, since the next code point has an estimated
        // column width of 2. This depends on the rounding flag.
        // When the maximum is exceeded the loop will abort the next iteration.
        if __rounding == __column_width_rounding_::DOWN && result.__width.wrapping_add(width as usize) > __maximum {
            return result;
        }
        result.__width = result.__width.wrapping_add(width as usize);
        result.__last = cluster.__last;
    }
    result
}

// Unicode can be stored in several formats: UTF-8, UTF-16, and UTF-32.
// Depending on format the relation between the number of code units stored and
// the number of output columns differs. The first relation is the number of
// code units forming a code point. (The text assumes the code units are
// unsigned.)
// - UTF-8 The number of code units is between one and four. The first 127
//   Unicode code points match the ASCII character set. When the highest bit is
//   set it means the code point has more than one code unit.
// - UTF-16: The number of code units is between 1 and 2. When the first
//   code unit is in the range [0xd800,0xdfff) it means the code point uses two
//   code units.
// - UTF-32: The number of code units is always one.
//
// The code point to the number of columns is specified in
// [format.string.std]/11. This list might change in the future.
//
// Another thing to be taken into account is Grapheme clustering. This means
// that in some cases multiple code points are combined one element in the
// output. For example:
// - an ASCII character with a combined diacritical mark
// - an emoji with a skin tone modifier
// - a group of combined people emoji to create a family
// - a combination of flag emoji
//
// See also:
// - [format.string.general]/11
// - https://en.wikipedia.org/wiki/UTF-8#Encoding
// - https://en.wikipedia.org/wiki/UTF-16#U+D800_to_U+DFFF

#[inline]
pub unsafe fn __is_ascii(__c: u32) -> bool { __c < 0x80 }

/// Determines the number of output columns needed to render the input.
///
/// \note When the scanner encounters malformed Unicode it acts as-if every
/// code unit is a one column code point. Typically a terminal uses the same
/// strategy and replaces every malformed code unit with a one column
/// replacement character.
///
/// \param __first    Points to the first element of the input range.
/// \param __last     Points beyond the last element of the input range.
/// \param __maximum  The maximum number of output columns. The returned number
///                   of estimated output columns will not exceed this value.
/// \param __rounding Selects the rounding method.
///                   \c __down result.__width_ <= __maximum
///                   \c __up result.__width_ <= __maximum + 1
#[inline]
pub unsafe fn __estimate_column_width(
    __str: basic_string_view<i8, CharTraitsI8>,
    mut __maximum: usize,
    __rounding: __column_width_rounding,
) -> __column_width_result {
    // The width estimation is done in two steps:
    // - Quickly process for the ASCII part. ASCII has the following properties
    //   - One code unit is one code point
    //   - Every code point has an estimated width of one
    // - When needed it will a Unicode Grapheme clustering algorithm to find
    //   the proper place for truncation.

    if __str.empty() || __maximum == 0 {
        return __column_width_result { __width: 0, __last: __str.begin() };
    }
    // ASCII has one caveat; when an ASCII character is followed by a non-ASCII
    // character they might be part of an extended grapheme cluster. For example:
    //   an ASCII letter and a COMBINING ACUTE ACCENT
    // The truncate should happen after the COMBINING ACUTE ACCENT. Therefore we
    // need to scan one code unit beyond the requested precision. When this code
    // unit is non-ASCII we omit the current code unit and let the Grapheme
    // clustering algorithm do its work.
    let mut it = __str.begin();
    if __is_ascii(*it.deref() as u32) {
        loop {
            __maximum = __maximum.wrapping_sub(1);
            __wrap_iter::<*const i8>::inc(&raw mut it);
            if eq_wrap_iter_wrap_iter::<i8>(it, __str.end()) {
                return __column_width_result { __width: __str.size(), __last: __str.end() };
            }
            if __maximum == 0 {
                if __is_ascii(*it.deref() as u32) {
                    return __column_width_result {
                        __width: sub_wrap_iter::<i8>(it, __str.begin()) as usize,
                        __last: it,
                    };
                }
                break;
            }
            if !__is_ascii(*it.deref() as u32) {
                break;
            }
        }
        __wrap_iter::<*const i8>::dec_2(&raw mut it);
        __maximum = __maximum.wrapping_add(1);
    }
    let ascii_size = sub_wrap_iter::<i8>(it, __str.begin());
    let mut result = __estimate_column_width_grapheme_clustering(it, __str.end(), __maximum, __rounding);
    result.__width = result.__width.wrapping_add(ascii_size as usize);
    result
}

pub type __alignment = u8;
pub mod __alignment_ {
    /// No alignment is set in the format string.
    pub const DEFAULT: u8 = 0;
    pub const LEFT: u8 = 1;
    pub const CENTER: u8 = 2;
    pub const RIGHT: u8 = 3;
    pub const ZERO_PADDING: u8 = 4;
}

pub type __sign = u8;
pub mod __sign_ {
    /// No sign is set in the format string.
    ///
    /// The sign isn't allowed for certain format-types. By using this value
    /// it's possible to detect whether or not the user explicitly set the sign
    /// flag. For formatting purposes it behaves the same as \ref __minus.
    pub const DEFAULT: u8 = 0;
    pub const MINUS: u8 = 1;
    pub const PLUS: u8 = 2;
    pub const SPACE: u8 = 3;
}

pub type __type = u8;
pub mod __type_ {
    pub const DEFAULT: u8 = 0;
    pub const STRING: u8 = 1;
    pub const BINARY_LOWER_CASE: u8 = 2;
    pub const BINARY_UPPER_CASE: u8 = 3;
    pub const OCTAL: u8 = 4;
    pub const DECIMAL: u8 = 5;
    pub const HEXADECIMAL_LOWER_CASE: u8 = 6;
    pub const HEXADECIMAL_UPPER_CASE: u8 = 7;
    pub const POINTER_LOWER_CASE: u8 = 8;
    pub const POINTER_UPPER_CASE: u8 = 9;
    pub const CHAR: u8 = 10;
    pub const HEXFLOAT_LOWER_CASE: u8 = 11;
    pub const HEXFLOAT_UPPER_CASE: u8 = 12;
    pub const SCIENTIFIC_LOWER_CASE: u8 = 13;
    pub const SCIENTIFIC_UPPER_CASE: u8 = 14;
    pub const FIXED_LOWER_CASE: u8 = 15;
    pub const FIXED_UPPER_CASE: u8 = 16;
    pub const GENERAL_LOWER_CASE: u8 = 17;
    pub const GENERAL_UPPER_CASE: u8 = 18;
    pub const DEBUG: u8 = 19;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __code_point {
    pub __data: [i8; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __parser_data {
    pub bits_0: u8,
    pub __type: __type,
    pub bits_2: u8,
    pub bits_3: u8,
    /// The requested width, either the value or the arg-id.
    pub __width: i32,
    /// The requested precision, either the value or the arg-id.
    pub __precision: i32,
    pub __fill: __code_point,
}

impl __parser_data {
    #[inline(always)]
    pub unsafe fn __alignment(&self) -> __alignment { rt::bits_get(&raw const self.bits_0, 0, 3) as __alignment }

    #[inline(always)]
    pub unsafe fn set___alignment(&mut self, value: __alignment) {
        rt::bits_set(&raw mut self.bits_0, 0, 3, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __sign(&self) -> __sign { rt::bits_get(&raw const self.bits_0, 3, 2) as __sign }

    #[inline(always)]
    pub unsafe fn set___sign(&mut self, value: __sign) { rt::bits_set(&raw mut self.bits_0, 3, 2, value as u8) }

    #[inline(always)]
    pub unsafe fn __alternate_form(&self) -> bool { rt::bits_get(&raw const self.bits_0, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___alternate_form(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __locale_specific_form(&self) -> bool { rt::bits_get(&raw const self.bits_0, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___locale_specific_form(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_0, 6, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __clear_brackets(&self) -> bool { rt::bits_get(&raw const self.bits_0, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___clear_brackets(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 7, 1, value as u8) }

    /// These flags are only used for formatting chrono. Since the struct has
    /// padding space left it's added to this structure.
    #[inline(always)]
    pub unsafe fn __hour(&self) -> bool { rt::bits_get(&raw const self.bits_2, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___hour(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __weekday_name(&self) -> bool { rt::bits_get(&raw const self.bits_2, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___weekday_name(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 1, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __weekday(&self) -> bool { rt::bits_get(&raw const self.bits_2, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___weekday(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __day_of_year(&self) -> bool { rt::bits_get(&raw const self.bits_2, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___day_of_year(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 3, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __week_of_year(&self) -> bool { rt::bits_get(&raw const self.bits_2, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___week_of_year(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 4, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __month_name(&self) -> bool { rt::bits_get(&raw const self.bits_2, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___month_name(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __reserved_0(&self) -> u8 { rt::bits_get(&raw const self.bits_2, 6, 2) as u8 }

    #[inline(always)]
    pub unsafe fn set___reserved_0(&mut self, value: u8) { rt::bits_set(&raw mut self.bits_2, 6, 2, value as u8) }

    #[inline(always)]
    pub unsafe fn __reserved_1(&self) -> u8 { rt::bits_get(&raw const self.bits_3, 0, 6) as u8 }

    #[inline(always)]
    pub unsafe fn set___reserved_1(&mut self, value: u8) { rt::bits_set(&raw mut self.bits_3, 0, 6, value as u8) }

    /// These two flags are only used internally and not part of the
    /// __parsed_specifications. Therefore put them at the end.
    #[inline(always)]
    pub unsafe fn __width_as_arg(&self) -> bool { rt::bits_get(&raw const self.bits_3, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___width_as_arg(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_3, 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __precision_as_arg(&self) -> bool { rt::bits_get(&raw const self.bits_3, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___precision_as_arg(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_3, 7, 1, value as u8)
    }
}

impl __parser_data {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bits_0: 0,
            __type: __type_::DEFAULT,
            bits_2: 0,
            bits_3: 0,
            __width: 0,
            __precision: -1,
            __fill: __code_point { __data: [b' ' as i8, 0, 0, 0] },
        }
    }
}

/// Helper struct for the result of a consume operation.
///
/// The status value for a correct code point is 0. This allows a valid value to
/// be used without masking.
/// When the decoding fails it know the number of code units affected. For the
/// current use-cases that value is not needed, therefore it is not stored.
/// The escape routine needs the number of code units for both a valid and
/// invalid character and keeps track of it itself. Doing it in this result
/// unconditionally would give some overhead when the value is unneeded.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __consume_result {
    pub bits: u32,
}

impl __consume_result {
    /// When __status == __ok it contains the decoded code point.
    /// Else it contains the replacement character U+FFFD
    #[inline(always)]
    pub unsafe fn __code_point(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 31) as u32 }

    #[inline(always)]
    pub unsafe fn set___code_point(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 0, 31, value as u32) }

    #[inline(always)]
    pub unsafe fn __status(&self) -> ConsumeResultEnum {
        rt::bits_get(&raw const self.bits, 31, 1) as ConsumeResultEnum
    }

    #[inline(always)]
    pub unsafe fn set___status(&mut self, value: ConsumeResultEnum) {
        rt::bits_set(&raw mut self.bits, 31, 1, value as u32)
    }
}

pub type ConsumeResultEnum = u32;
impl __consume_result {
    /// Consumed a well-formed code point.
    pub const OK: ConsumeResultEnum = 0;
    /// Encountered invalid UTF-8
    pub const ERROR: ConsumeResultEnum = 1;
}

/// The error of a consume operation.
///
/// This sets the code point to the replacement character. This code point does
/// not participate in the grapheme clustering, so grapheme clustering code can
/// ignore the error status and always use the code point.
pub const CONSUME_RESULT_ERROR: __consume_result = __consume_result { bits: 2147549181 };

#[inline]
pub unsafe fn __is_surrogate(__value: u32) -> bool { __value >= 0xd800 && __value <= 0xdfff }

#[inline]
pub unsafe fn __is_code_point(__value: u32) -> bool { __value <= 0x10ffff }

#[inline]
pub unsafe fn __is_continuation(mut __char: __wrap_iter<*const i8>, mut __count: i32) -> bool {
    loop {
        if (*__char.deref() as i32 & 0b1100_0000) != 0b1000_0000 {
            return false;
        }
        __count = __count.wrapping_sub(1);
        __wrap_iter::<*const i8>::inc(&raw mut __char);
        if __count == 0 {
            break;
        }
    }
    true
}

/// UTF-8 specialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __code_point_view {
    pub __first: __wrap_iter<*const i8>,
    pub __last: __wrap_iter<*const i8>,
}

impl __code_point_view {
    #[inline]
    pub unsafe fn new(__first: __wrap_iter<*const i8>, __last: __wrap_iter<*const i8>) -> Self {
        Self { __first, __last }
    }

    #[inline]
    pub unsafe fn __at_end(this: *const Self) -> bool { eq_wrap_iter_wrap_iter::<i8>((*this).__first, (*this).__last) }

    #[inline]
    pub unsafe fn __position(self) -> __wrap_iter<*const i8> { self.__first }

    /// https://www.unicode.org/versions/latest/ch03.pdf#G7404
    /// Based on Table 3-7, Well-Formed UTF-8 Byte Sequences
    ///
    /// Code Points        First Byte Second Byte Third Byte Fourth Byte  Remarks
    /// U+0000..U+007F     00..7F                                         U+0000..U+007F 1 code unit range
    ///                    C0..C1     80..BF                              invalid overlong encoding
    /// U+0080..U+07FF     C2..DF     80..BF                              U+0080..U+07FF 2 code unit range
    ///                    E0         80..9F      80..BF                  invalid overlong encoding
    /// U+0800..U+0FFF     E0         A0..BF      80..BF                  U+0800..U+FFFF 3 code unit range
    /// U+1000..U+CFFF     E1..EC     80..BF      80..BF
    /// U+D000..U+D7FF     ED         80..9F      80..BF
    /// U+D800..U+DFFF     ED         A0..BF      80..BF                  invalid encoding of surrogate code point
    /// U+E000..U+FFFF     EE..EF     80..BF      80..BF
    ///                    F0         80..8F      80..BF     80..BF       invalid overlong encoding
    /// U+10000..U+3FFFF   F0         90..BF      80..BF     80..BF       U+10000..U+10FFFF 4 code unit range
    /// U+40000..U+FFFFF   F1..F3     80..BF      80..BF     80..BF
    /// U+100000..U+10FFFF F4         80..8F      80..BF     80..BF
    ///                    F4         90..BF      80..BF     80..BF       U+110000.. invalid code point range
    ///
    /// Unlike other parsers, these invalid entries are tested after decoding.
    /// - The parser always needs to consume these code units
    /// - The code is optimized for well-formed UTF-8
    #[inline]
    pub unsafe fn __consume(this: *mut Self) -> __consume_result {
        // Based on the number of leading 1 bits the number of code units in the
        // code point can be determined. See
        // https://en.wikipedia.org/wiki/UTF-8#Encoding
        match countl_one(*(*this).__first.deref() as u8) {
            0 => {
                return {
                    let mut v = rt::room!(__consume_result);
                    v.bits = 0;
                    v.set___code_point(
                        *__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 as u32
                    );
                    v.set___status(__consume_result::OK);
                    v
                };
            }
            2 => 'switch: {
                if sub_wrap_iter::<i8>((*this).__last, (*this).__first) < 2
                    || !__is_continuation((*this).__first.add(1), 1)
                {
                    break 'switch;
                }
                let mut value =
                    (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x1f) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x3f) as u32;
                // These values should be encoded in 1 UTF-8 code unit.
                if value < 0x0080 {
                    return CONSUME_RESULT_ERROR;
                }
                return {
                    let mut v = rt::room!(__consume_result);
                    v.bits = 0;
                    v.set___code_point(value);
                    v
                };
            }
            3 => 'switch: {
                if sub_wrap_iter::<i8>((*this).__last, (*this).__first) < 3
                    || !__is_continuation((*this).__first.add(1), 2)
                {
                    break 'switch;
                }
                let mut value =
                    (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x0f) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x3f) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x3f) as u32;
                // These values should be encoded in 1 or 2 UTF-8 code units.
                if value < 0x0800 {
                    return CONSUME_RESULT_ERROR;
                }
                // A surrogate value is always encoded in 3 UTF-8 code units.
                if __is_surrogate(value) {
                    return CONSUME_RESULT_ERROR;
                }
                return {
                    let mut v = rt::room!(__consume_result);
                    v.bits = 0;
                    v.set___code_point(value);
                    v
                };
            }
            4 => 'switch: {
                if sub_wrap_iter::<i8>((*this).__last, (*this).__first) < 4
                    || !__is_continuation((*this).__first.add(1), 3)
                {
                    break 'switch;
                }
                let mut value =
                    (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 7) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x3f) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x3f) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x3f) as u32;
                // These values should be encoded in 1, 2, or 3 UTF-8 code units.
                if value < 0x10000 {
                    return CONSUME_RESULT_ERROR;
                }
                // A value too large is always encoded in 4 UTF-8 code units.
                if !__is_code_point(value) {
                    return CONSUME_RESULT_ERROR;
                }
                return {
                    let mut v = rt::room!(__consume_result);
                    v.bits = 0;
                    v.set___code_point(value);
                    v
                };
            }
            _ => {}
        }
        // An invalid number of leading ones can be garbage or a code unit in the
        // middle of a code point. By consuming one code unit the parser may get
        // "in sync" after a few code units.
        __wrap_iter::<*const i8>::inc(&raw mut (*this).__first);
        CONSUME_RESULT_ERROR
    }
}

/// State machine to implement the Extended Grapheme Cluster Boundary
///
/// The exact rules may change between Unicode versions.
/// This implements the extended rules see
/// https://www.unicode.org/reports/tr29/#Grapheme_Cluster_Boundaries
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __extended_grapheme_cluster_break {
    pub __prev_code_point: u32,
    pub __prev_property: __property,
    pub __active_rule: __extended_grapheme_cluster_break_rule,
    pub __gb11_emoji_state: GB11EmojiState,
    pub __gb9c_indic_conjunct_break_state: GB9cIndicConjunctBreakState,
}

pub type __extended_grapheme_cluster_break_rule = i32;
pub mod __extended_grapheme_cluster_break_rule_ {
    pub const NONE: i32 = 0;
    pub const GB9C_INDIC_CONJUNCT_BREAK: i32 = 1;
    pub const GB11_EMOJI: i32 = 2;
    pub const GB12_GB13_REGIONAL_INDICATOR: i32 = 3;
}

pub type GB11EmojiState = i32;
pub mod gb11_emoji_state {
    pub const EXTENDED_PICTOGRAPHIC: i32 = 0;
    pub const EXTEND: i32 = 1;
    pub const __ZWJ: i32 = 2;
}

pub type GB9cIndicConjunctBreakState = i32;
pub mod gb9c_indic_conjunct_break_state {
    pub const CONSONANT: i32 = 0;
    pub const LINKER: i32 = 1;
}

impl __extended_grapheme_cluster_break {
    #[inline]
    pub unsafe fn new(__first_code_point: u32) -> Self {
        let mut this = Self {
            __prev_code_point: __first_code_point,
            __prev_property: __get_property(__first_code_point),
            __active_rule: __extended_grapheme_cluster_break_rule_::NONE,
            __gb11_emoji_state: gb11_emoji_state::EXTENDED_PICTOGRAPHIC,
            __gb9c_indic_conjunct_break_state: gb9c_indic_conjunct_break_state::CONSONANT,
        };
        // Initializes the active rule.
        if this.__prev_property == __property_::EXTENDED_PICTOGRAPHIC {
            this.__active_rule = __extended_grapheme_cluster_break_rule_::GB11_EMOJI;
        } else if this.__prev_property == __property_::REGIONAL_INDICATOR {
            this.__active_rule = __extended_grapheme_cluster_break_rule_::GB12_GB13_REGIONAL_INDICATOR;
        } else if __indic_conjunct_break_get_property(__first_code_point) == indic_conjunct_break_property::CONSONANT {
            this.__active_rule = __extended_grapheme_cluster_break_rule_::GB9C_INDIC_CONJUNCT_BREAK;
        }
        this
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, __next_code_point: u32) -> bool {
        let next_property = __get_property(__next_code_point);
        let result = Self::__evaluate(this, __next_code_point, next_property);
        (*this).__prev_code_point = __next_code_point;
        (*this).__prev_property = next_property;
        result
    }

    /// The code point whose break propery are considered during the next
    /// evaluation cyle.
    #[inline]
    pub unsafe fn __current_code_point(this: *const Self) -> u32 { (*this).__prev_code_point }

    // The naming of the identifiers matches the Unicode standard.
    // NOLINTBEGIN(readability-identifier-naming)

    #[inline]
    pub unsafe fn __evaluate(this: *mut Self, __next_code_point: u32, __next_property: __property) -> bool {
        match (*this).__active_rule {
            __extended_grapheme_cluster_break_rule_::NONE => {
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            __extended_grapheme_cluster_break_rule_::GB9C_INDIC_CONJUNCT_BREAK => {
                return Self::__evaluate_gb9c_indic_conjunct_break(this, __next_code_point, __next_property);
            }
            __extended_grapheme_cluster_break_rule_::GB11_EMOJI => {
                return Self::__evaluate_gb11_emoji(this, __next_code_point, __next_property);
            }
            __extended_grapheme_cluster_break_rule_::GB12_GB13_REGIONAL_INDICATOR => {
                return Self::__evaluate_gb12_gb13_regional_indicator(this, __next_code_point, __next_property);
            }
            _ => {}
        }
        __libcpp_unreachable()
    }

    #[inline]
    pub unsafe fn __evaluate_none(this: *mut Self, __next_code_point: u32, __next_property: __property) -> bool {
        // *** Break at the start and end of text, unless the text is empty. ***

        // *** Do not break between a CR and LF. Otherwise, break before and after controls. ***
        // GB3
        if (*this).__prev_property == __property_::__CR && __next_property == __property_::__LF {
            return false;
        }
        // GB4
        if (*this).__prev_property == __property_::CONTROL
            || (*this).__prev_property == __property_::__CR
            || (*this).__prev_property == __property_::__LF
        {
            return true;
        }
        // GB5
        if __next_property == __property_::CONTROL
            || __next_property == __property_::__CR
            || __next_property == __property_::__LF
        {
            return true;
        }
        // *** Do not break Hangul syllable sequences. ***
        // GB6
        if (*this).__prev_property == __property_::__L
            && (__next_property == __property_::__L
                || __next_property == __property_::__V
                || __next_property == __property_::__LV
                || __next_property == __property_::__LVT)
        {
            return false;
        }
        // GB7
        if ((*this).__prev_property == __property_::__LV || (*this).__prev_property == __property_::__V)
            && (__next_property == __property_::__V || __next_property == __property_::__T)
        {
            return false;
        }
        // GB8
        if ((*this).__prev_property == __property_::__LVT || (*this).__prev_property == __property_::__T)
            && __next_property == __property_::__T
        {
            return false;
        }
        // *** Do not break before extending characters or ZWJ. ***
        if __next_property == __property_::EXTEND || __next_property == __property_::__ZWJ {
            // GB9
            return false;
        }
        // *** Do not break before SpacingMarks, or after Prepend characters. ***
        // GB9a
        if __next_property == __property_::SPACING_MARK {
            return false;
        }
        // GB9b
        if (*this).__prev_property == __property_::PREPEND {
            return false;
        }
        // *** Do not break within certain combinations with Indic_Conjunct_Break (InCB)=Linker. ***
        if __indic_conjunct_break_get_property(__next_code_point) == indic_conjunct_break_property::CONSONANT {
            (*this).__active_rule = __extended_grapheme_cluster_break_rule_::GB9C_INDIC_CONJUNCT_BREAK;
            (*this).__gb9c_indic_conjunct_break_state = gb9c_indic_conjunct_break_state::CONSONANT;
            return true;
        }
        // *** Do not break within emoji modifier sequences or emoji zwj sequences. ***
        if __next_property == __property_::EXTENDED_PICTOGRAPHIC {
            (*this).__active_rule = __extended_grapheme_cluster_break_rule_::GB11_EMOJI;
            (*this).__gb11_emoji_state = gb11_emoji_state::EXTENDED_PICTOGRAPHIC;
            return true;
        }
        // *** Do not break within emoji flag sequences ***

        // That is, do not break between regional indicator (RI) symbols if there
        // is an odd number of RI characters before the break point.
        if __next_property == __property_::REGIONAL_INDICATOR {
            // GB12 + GB13
            (*this).__active_rule = __extended_grapheme_cluster_break_rule_::GB12_GB13_REGIONAL_INDICATOR;
            return true;
        }
        // *** Otherwise, break everywhere. ***
        // GB999
        true
    }

    #[inline]
    pub unsafe fn __evaluate_gb9c_indic_conjunct_break(
        this: *mut Self,
        __next_code_point: u32,
        __next_property: __property,
    ) -> bool {
        let break_ = __indic_conjunct_break_get_property(__next_code_point);
        if break_ == indic_conjunct_break_property::NONE {
            (*this).__active_rule = __extended_grapheme_cluster_break_rule_::NONE;
            return Self::__evaluate_none(this, __next_code_point, __next_property);
        }
        match (*this).__gb9c_indic_conjunct_break_state {
            gb9c_indic_conjunct_break_state::CONSONANT => {
                if break_ == indic_conjunct_break_property::EXTEND {
                    return false;
                }
                if break_ == indic_conjunct_break_property::LINKER {
                    (*this).__gb9c_indic_conjunct_break_state = gb9c_indic_conjunct_break_state::LINKER;
                    return false;
                }
                (*this).__active_rule = __extended_grapheme_cluster_break_rule_::NONE;
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            gb9c_indic_conjunct_break_state::LINKER => {
                if break_ == indic_conjunct_break_property::EXTEND {
                    return false;
                }
                if break_ == indic_conjunct_break_property::LINKER {
                    return false;
                }
                if break_ == indic_conjunct_break_property::CONSONANT {
                    (*this).__gb9c_indic_conjunct_break_state = gb9c_indic_conjunct_break_state::CONSONANT;
                    return false;
                }
                (*this).__active_rule = __extended_grapheme_cluster_break_rule_::NONE;
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            _ => {}
        }
        __libcpp_unreachable()
    }

    #[inline]
    pub unsafe fn __evaluate_gb11_emoji(this: *mut Self, __next_code_point: u32, __next_property: __property) -> bool {
        let on = (*this).__gb11_emoji_state;
        match on {
            gb11_emoji_state::EXTENDED_PICTOGRAPHIC | gb11_emoji_state::EXTEND => {
                if on == gb11_emoji_state::EXTENDED_PICTOGRAPHIC {
                    if __next_property == __property_::EXTEND {
                        (*this).__gb11_emoji_state = gb11_emoji_state::EXTEND;
                        return false;
                    }
                }
                if __next_property == __property_::__ZWJ {
                    (*this).__gb11_emoji_state = gb11_emoji_state::__ZWJ;
                    return false;
                }
                if __next_property == __property_::EXTEND {
                    return false;
                }
                (*this).__active_rule = __extended_grapheme_cluster_break_rule_::NONE;
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            gb11_emoji_state::__ZWJ => {
                if __next_property == __property_::EXTENDED_PICTOGRAPHIC {
                    (*this).__gb11_emoji_state = gb11_emoji_state::EXTENDED_PICTOGRAPHIC;
                    return false;
                }
                (*this).__active_rule = __extended_grapheme_cluster_break_rule_::NONE;
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            _ => {}
        }
        __libcpp_unreachable()
    }

    #[inline]
    pub unsafe fn __evaluate_gb12_gb13_regional_indicator(
        this: *mut Self,
        __next_code_point: u32,
        __next_property: __property,
    ) -> bool {
        (*this).__active_rule = __extended_grapheme_cluster_break_rule_::NONE;
        if __next_property == __property_::REGIONAL_INDICATOR {
            return false;
        }
        Self::__evaluate_none(this, __next_code_point, __next_property)
    }
}

/// Helper class to extract an extended grapheme cluster from a Unicode character range.
///
/// This function is used to determine the column width of an extended grapheme
/// cluster. In order to do that only the first code point is evaluated.
/// Therefore only this code point is extracted.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __extended_grapheme_cluster_view {
    pub __code_point_view: __code_point_view,
    pub __at_break: __extended_grapheme_cluster_break,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __extended_grapheme_cluster_view_cluster {
    /// The first code point of the extended grapheme cluster.
    ///
    /// The first code point is used to estimate the width of the extended
    /// grapheme cluster.
    pub __code_point: u32,
    /// Points one beyond the last code unit in the extended grapheme cluster.
    ///
    /// It's expected the caller has the start position and thus can determine
    /// the code unit range of the extended grapheme cluster.
    pub __last: __wrap_iter<*const i8>,
}

impl __extended_grapheme_cluster_view {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __first: __wrap_iter<*const i8>, __last: __wrap_iter<*const i8>) {
        (*this).__code_point_view = __code_point_view::new(__first, __last);
        let t = __code_point_view::__consume(&raw mut (*this).__code_point_view);
        (*this).__at_break = __extended_grapheme_cluster_break::new(t.__code_point());
    }

    #[inline]
    pub unsafe fn __consume(this: *mut Self) -> __extended_grapheme_cluster_view_cluster {
        let code_point = __extended_grapheme_cluster_break::__current_code_point(&raw const (*this).__at_break);
        let mut position = (*this).__code_point_view.__position();
        while !__code_point_view::__at_end(&raw const (*this).__code_point_view) {
            let t = __code_point_view::__consume(&raw mut (*this).__code_point_view);
            if __extended_grapheme_cluster_break::call(&raw mut (*this).__at_break, t.__code_point()) {
                break;
            }
            position = (*this).__code_point_view.__position();
        }
        __extended_grapheme_cluster_view_cluster { __code_point: code_point, __last: position }
    }
}

/// The entries of the characters with an estimated width of 2.
///
/// Contains the entries for [format.string.std]/12
///  -  Any code point with the East_Asian_Width="W" or East_Asian_Width="F"
///     Derived Extracted Property as described by UAX #44
/// - U+4DC0 - U+4DFF (Yijing Hexagram Symbols)
/// - U+1F300 - U+1F5FF (Miscellaneous Symbols and Pictographs)
/// - U+1F900 - U+1F9FF (Supplemental Symbols and Pictographs)
///
/// The data is generated from
/// - https://www.unicode.org/Public/UCD/latest/ucd/EastAsianWidth.txt
/// - The "overrides" in [format.string.std]/12
///
/// The format of EastAsianWidth.txt is two fields separated by a semicolon.
/// Field 0: Unicode code point value or range of code point values
/// Field 1: East_Asian_Width property, consisting of one of the following values:
///         "A", "F", "H", "N", "Na", "W"
///  - All code points, assigned or unassigned, that are not listed
///      explicitly are given the value "N".
///  - The unassigned code points in the following blocks default to "W":
///         CJK Unified Ideographs Extension A: U+3400..U+4DBF
///         CJK Unified Ideographs:             U+4E00..U+9FFF
///         CJK Compatibility Ideographs:       U+F900..U+FAFF
///  - All undesignated code points in Planes 2 and 3, whether inside or
///      outside of allocated blocks, default to "W":
///         Plane 2:                            U+20000..U+2FFFD
///         Plane 3:                            U+30000..U+3FFFD
///
/// The table is similar to the table
///  __extended_grapheme_custer_property_boundary::__entries
/// which explains the details of these classes. The only difference is this
/// table lacks a property, thus having more bits available for the size.
///
/// The maximum code point that has an estimated width of 2 is U+3FFFD. This
/// value can be encoded in 18 bits. Thus the upper 3 bits of the code point
/// are always 0. These 3 bits are used to enlarge the offset range. This
/// optimization reduces the table in Unicode 15 from 184 to 104 entries,
/// saving 320 bytes.
///
/// The data has 2 values:
/// - bits [0, 13] The size of the range, allowing 16384 elements.
/// - bits [14, 31] The lower bound code point of the range. The upper bound of
///   the range is lower bound + size.
pub static ENTRIES_3: rt::Const<[u32; 110]> = rt::Const::new([
    0x0440005f, 0x08c68001, 0x08ca4001, 0x08fa4003, 0x08fc0000, 0x08fcc000, 0x097f4001, 0x09850001, 0x098c0007,
    0x0992000b, 0x099fc000, 0x09a28005, 0x09a4c000, 0x09a84000, 0x09aa8001, 0x09af4001, 0x09b10001, 0x09b38000,
    0x09b50000, 0x09ba8000, 0x09bc8001, 0x09bd4000, 0x09be8000, 0x09bf4000, 0x09c14000, 0x09c28001, 0x09ca0000,
    0x09d30000, 0x09d38000, 0x09d4c002, 0x09d5c000, 0x09e54002, 0x09ec0000, 0x09efc000, 0x0ac6c001, 0x0ad40000,
    0x0ad54000, 0x0ba00019, 0x0ba6c058, 0x0bc000d5, 0x0bfc004e, 0x0c104055, 0x0c264066, 0x0c41402a, 0x0c4c405d,
    0x0c640055, 0x0c7bc02f, 0x0c880027, 0x0c943fff, 0x1c94323c, 0x29240036, 0x2a58001c, 0x2b002ba3, 0x3e4001ff,
    0x3f840009, 0x3f8c0022, 0x3f950012, 0x3f9a0003, 0x3fc0405f, 0x3ff80006, 0x5bf80004, 0x5bfc0001, 0x5c0017f7,
    0x620004d5, 0x633fc009, 0x6bfc0003, 0x6bfd4006, 0x6bff4001, 0x6c000122, 0x6c4c8000, 0x6c540002, 0x6c554000,
    0x6c590003, 0x6c5c018b, 0x74c00056, 0x74d80016, 0x7c010000, 0x7c33c000, 0x7c638000, 0x7c644009, 0x7c800002,
    0x7c84002b, 0x7c900008, 0x7c940001, 0x7c980005, 0x7cc0034f, 0x7da00045, 0x7db30000, 0x7db40002, 0x7db54002,
    0x7db70003, 0x7dbac001, 0x7dbd0008, 0x7df8000b, 0x7dfc0000, 0x7e4000ff, 0x7e9c000c, 0x7ea00009, 0x7ea3c037,
    0x7eb3800e, 0x7eb7c00a, 0x7ebc0008, 0x80003fff, 0x90003fff, 0xa0003fff, 0xb0003ffd, 0xc0003fff, 0xd0003fff,
    0xe0003fff, 0xf0003ffd,
]);

/// The upper bound entry of EastAsianWidth.txt.
///
/// Values greater than this value may have more than 18 significant bits.
/// They always have a width of 1. This property makes it possible to store
/// the table in its compact form.
pub const TABLE_UPPER_BOUND: u32 = 0x0003fffd;

#[inline]
pub unsafe fn __estimated_width(__code_point: u32) -> i32 {
    // Since __table_upper_bound contains the unshifted range do the
    // comparison without shifting.
    if __code_point > TABLE_UPPER_BOUND {
        return 1;
    }
    // When the code-point is less than the first element in the table
    // the lookup is quite expensive. Since quite some scripts are in
    // that range, it makes sense to validate that first.
    // The std_format_spec_string_unicode benchmark gives a measurable
    // improvement.
    if __code_point < (*ENTRIES_3.p())[0] >> 14 {
        return 1;
    }
    let mut i: isize = rt::ptr_diff(
        algorithm::upper_bound::<*const u32, u32>(
            begin_const::<u32, 110>(ENTRIES_3.p()),
            end_const::<u32, 110>(ENTRIES_3.p()),
            &((__code_point << 14) | 0x3fff),
        ),
        ENTRIES_3.p() as *const u32,
    );
    if i == 0 {
        return 1;
    }
    i = i.wrapping_sub(1);
    let upper_bound =
        (*(ENTRIES_3.p() as *const u32).offset(i) >> 14) + (*(ENTRIES_3.p() as *const u32).offset(i) & 0x3fff);
    1 + (__code_point <= upper_bound) as i32
}

/// Writes a string using format's width estimation algorithm.
///
/// \note When \c _LIBCPP_HAS_UNICODE is false the function assumes the input is ASCII.
pub unsafe fn __write_string(
    mut __str: basic_string_view<i8, CharTraitsI8>,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    if !__specs.__has_precision() {
        return __write_string_no_precision(__str, __out_it, __specs);
    }
    let size = __truncate(&raw mut __str, __specs.__precision);
    __write_first_with_size::<*const i8>(__str.begin(), __str.end(), __out_it, __specs, size as isize)
}
