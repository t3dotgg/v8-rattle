// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::src::base::logging::{FatalOOM, oom_type};
use crate::test_::common::copies::lib::__memory::allocator::allocator_TaskRunner_ptr;
use crate::test_::common::copies::lib::__memory::uninitialized_algorithms::{
    uninitialized_move_2eb3, uninitialized_move_fea3,
};
use crate::test_::common::copies::lib::initializer_list::initializer_list_TaskRunner_ptr;
use crate::test_::inspector::task_runner::TaskRunner;

// Minimal SmallVector implementation. Uses inline storage first, switches to
// dynamic storage when it overflows.
// The alignment is necessary for 32-bit MSVC: When passing SmallVector by
// value, it ends up being 4-byte aligned only (and so does `inline_storage`),
// unless we specify alignment here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_TaskRunner_ptr_2 {
    pub begin_: *mut *mut TaskRunner,
    pub end_: *mut *mut TaskRunner,
    pub end_of_storage_: *mut *mut TaskRunner,
    pub inline_storage_: [i8; 16],
}

impl rt::Destroy for SmallVector_TaskRunner_ptr_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_TaskRunner_ptr_2) { SmallVector_TaskRunner_ptr_2::dtor(this) }
}

impl SmallVector_TaskRunner_ptr_2 {
    pub const kInlineSize: usize = 2;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }

    #[inline(always)]
    pub unsafe fn ctor_initializer_list_TaskRunner_ptr(
        this: *mut Self,
        init: initializer_list_TaskRunner_ptr,
        allocator: allocator_TaskRunner_ptr,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow(this, init.size());
        }
        uninitialized_move_2eb3(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 16]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut TaskRunner { (*this).begin_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut TaskRunner { (*this).end_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }

    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_fea3((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }

    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut *mut TaskRunner {
        allocator_TaskRunner_ptr::allocate(this as *mut allocator_TaskRunner_ptr, number_of_elements)
    }

    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }

    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_TaskRunner_ptr::deallocate(
                this as *mut allocator_TaskRunner_ptr,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }

    // Clear and go back to inline storage. Dynamic storage is *not* freed. For
    // internal use only.
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }

    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut TaskRunner != Self::inline_storage_begin_const(this)
    }

    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut TaskRunner {
        &raw mut (*this).inline_storage_ as *mut *mut TaskRunner
    }

    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut TaskRunner {
        &raw const (*this).inline_storage_ as *const *mut TaskRunner
    }
}
