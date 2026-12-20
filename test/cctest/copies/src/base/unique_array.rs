// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::include::v8_profiler::CpuProfileNode_LineTick;
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{
    make_unique_for_overwrite_LineTick_array_0, unique_ptr_LineTick_array,
};

// A dynamically allocated `unique_ptr<T[]>` keeping track of the size. This is
// analogous to std::dynarray or base::HeapArray in Chromium.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_LineTick {
    pub data_: unique_ptr_LineTick_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_LineTick {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_LineTick) { UniqueArray_LineTick::dtor(this) }
}

impl UniqueArray_LineTick {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_LineTick_array::dtor(&raw mut (*this).data_); }

    // Allocates a new array of the specified size via the default allocator.
    // Elements in the new array are default-initialized.
    #[inline]
    pub unsafe fn NewForOverwrite(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_LineTick_array(make_unique_for_overwrite_LineTick_array_0(size), size);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: unique_ptr_LineTick_array::new_default_delete_LineTick_array_0(), length_: 0 }
    }

    // Returns the length of the array as a size_t.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }

    // Access individual array elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *mut CpuProfileNode_LineTick {
        (*this).data_.op_index(index)
    }

    #[inline]
    pub unsafe fn new_unique_ptr_LineTick_array(mut data: unique_ptr_LineTick_array, length: usize) -> Self {
        let _data = rt::guard(&raw mut data);
        Self { data_: unique_ptr_LineTick_array::new(&raw mut data), length_: length }
    }
}
