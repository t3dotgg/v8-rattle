// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/ostreams.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::string::string;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_const_string_ptr_ref;
use crate::test_::cctest::copies::lib::__iterator::access::{begin_initializer_list_string, end_initializer_list_string};
use crate::test_::shared::copies::lib::__iterator::access::{begin_vector_string, end_vector_string};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintIteratorRange_const_string_ptr {
    pub start: *const string,
    pub end: *const string,
    pub separator: *const i8,
    pub startBracket: *const i8,
    pub endBracket: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintIteratorRange___wrap_iter_const_string_ptr {
    pub start: __wrap_iter_const_string_ptr,
    pub end: __wrap_iter_const_string_ptr,
    pub separator: *const i8,
    pub startBracket: *const i8,
    pub endBracket: *const i8,
}

impl PrintIteratorRange_const_string_ptr {
    #[inline]
    pub unsafe fn new(start: *const string, end: *const string) -> Self {
        Self { start, end, separator: c", ".as_ptr(), startBracket: c"[".as_ptr(), endBracket: c"]".as_ptr() }
    }
}

impl PrintIteratorRange___wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn new(start: __wrap_iter_const_string_ptr, end: __wrap_iter_const_string_ptr) -> Self {
        Self { start, end, separator: c", ".as_ptr(), startBracket: c"[".as_ptr(), endBracket: c"]".as_ptr() }
    }
}

// Print any collection which can be iterated via std::begin and std::end.
// {Iterator} is the common type of {std::begin} and {std::end} called on a
// {const T&}. This function is only instantiable if that type exists.
pub unsafe fn PrintCollection_initializer_list_string(
    collection: initializer_list_string,
) -> PrintIteratorRange_const_string_ptr {
    PrintIteratorRange_const_string_ptr::new(
        begin_initializer_list_string(collection),
        end_initializer_list_string(collection),
    )
}

pub unsafe fn PrintCollection_vector_string(
    collection: *const vector_string,
) -> PrintIteratorRange___wrap_iter_const_string_ptr {
    PrintIteratorRange___wrap_iter_const_string_ptr::new(begin_vector_string(collection), end_vector_string(collection))
}

pub unsafe fn op_shl_const_string_ptr(
    os: *mut ostream,
    range: *const PrintIteratorRange_const_string_ptr,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while it != (*range).end {
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, separator), it);
        it = it.add(1);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}

pub unsafe fn op_shl___wrap_iter_const_string_ptr(
    os: *mut ostream,
    range: *const PrintIteratorRange___wrap_iter_const_string_ptr,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while !op_eq___wrap_iter_const_string_ptr_ref(it, (*range).end) {
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(os, separator),
            it.__Cr_op_deref_const_9c544(),
        );
        __wrap_iter_const_string_ptr::op_inc(&raw mut it);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}
