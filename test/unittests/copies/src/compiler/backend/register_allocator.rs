// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocator.h

use crate::src::compiler::backend::register_allocator::kFront;
use crate::src::copies::lib::__algorithm::copy::copy_i32_ptr_i32_ptr;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::__algorithm::copy_backward::copy_backward_i32_ptr_i32_ptr;
use crate::test_::unittests::copies::lib::__iterator::prev::prev_i32_ptr_0;

// A data structure that:
// - Allocates its elements in the Zone.
// - Has O(1) random access.
// - Inserts at the front are O(1) (asymptotically).
// - Can be split efficiently into two halves, and merged again efficiently
//   if those were not modified in the meantime.
// - Has empty storage at the front and back, such that split halves both
//   can perform inserts without reallocating.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVector_i32 {
    pub storage_begin_: *mut i32,
    pub data_begin_: *mut i32,
    pub data_end_: *mut i32,
    pub storage_end_: *mut i32,
}

impl DoubleEndedSplitVector_i32 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            storage_begin_: std::ptr::null_mut::<i32>(),
            data_begin_: std::ptr::null_mut::<i32>(),
            data_end_: std::ptr::null_mut::<i32>(),
            storage_end_: std::ptr::null_mut::<i32>(),
        }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).data_end_, (*this).data_begin_) as usize }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).storage_end_, (*this).storage_begin_) as usize
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, position: usize) -> *mut i32 { (*this).data_begin_.add(position) }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut i32 { (*this).data_begin_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut i32 { (*this).data_end_ }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut i32 { Self::begin(this) }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut i32 { prev_i32_ptr_0(Self::end(this)) }

    #[inline]
    pub unsafe fn push_front(this: *mut Self, zone: *mut Zone, value: *const i32) {
        if Self::space_at_front(this) == 0 {
            Self::GrowAndPushFront(this, zone, value);
            return;
        }
        Self::push_front_unchecked(this, value);
    }

    #[inline]
    pub unsafe fn pop_front(this: *mut Self) { (*this).data_begin_ = (*this).data_begin_.add(1); }

    // This can be configured to arrange the data in the middle of the backing
    // store (`kFrontOrBack`, default), or at the end of the backing store, if
    // subsequent inserts are mostly at the front (`kFront`).
    #[inline]
    pub unsafe fn insert_0(this: *mut Self, zone: *mut Zone, position: *const i32, value: *const i32) -> *mut i32 {
        let old_size = Self::size(this);
        let insert_index = rt::ptr_diff(position, (*this).data_begin_) as usize;
        Self::EnsureOneMoreCapacityAt_0(this, zone);
        // Make space for the insertion.
        // Copy towards the end with more remaining space, such that over time
        // the data is roughly centered, which is beneficial in case of splitting.
        if 0 == kFront as i32 || Self::space_at_front(this) >= Self::space_at_back(this) {
            let copy_src_begin = (*this).data_begin_;
            let copy_src_end: *mut i32 = (*this).data_begin_.add(insert_index);
            (*this).data_begin_ = (*this).data_begin_.sub(1);
            copy_i32_ptr_i32_ptr(copy_src_begin, copy_src_end, (*this).data_begin_);
        } else {
            let copy_src_begin: *mut i32 = (*this).data_begin_.add(insert_index);
            let copy_src_end = (*this).data_end_;
            (*this).data_end_ = (*this).data_end_.add(1);
            copy_backward_i32_ptr_i32_ptr(copy_src_begin, copy_src_end, (*this).data_end_);
        }
        let insert_position: *mut i32 = (*this).data_begin_.add(insert_index);
        *insert_position = *value;
        insert_position
    }

    #[inline]
    pub unsafe fn insert_1(this: *mut Self, zone: *mut Zone, position: *const i32, value: *const i32) -> *mut i32 {
        let old_size = Self::size(this);
        let insert_index = rt::ptr_diff(position, (*this).data_begin_) as usize;
        Self::EnsureOneMoreCapacityAt_1(this, zone);
        // Make space for the insertion.
        // Copy towards the end with more remaining space, such that over time
        // the data is roughly centered, which is beneficial in case of splitting.
        if 1 == kFront as i32 || Self::space_at_front(this) >= Self::space_at_back(this) {
            let copy_src_begin = (*this).data_begin_;
            let copy_src_end: *mut i32 = (*this).data_begin_.add(insert_index);
            (*this).data_begin_ = (*this).data_begin_.sub(1);
            copy_i32_ptr_i32_ptr(copy_src_begin, copy_src_end, (*this).data_begin_);
        } else {
            let copy_src_begin: *mut i32 = (*this).data_begin_.add(insert_index);
            let copy_src_end = (*this).data_end_;
            (*this).data_end_ = (*this).data_end_.add(1);
            copy_backward_i32_ptr_i32_ptr(copy_src_begin, copy_src_end, (*this).data_end_);
        }
        let insert_position: *mut i32 = (*this).data_begin_.add(insert_index);
        *insert_position = *value;
        insert_position
    }

    // Returns a split-off vector from `split_begin` to `end()`.
    // Afterwards, `this` ends just before `split_begin`.
    // This does not allocate; it instead splits the backing store in two halves.
    #[inline]
    pub unsafe fn SplitAt(this: *mut Self, split_begin_const: *const i32) -> Self {
        let split_begin = split_begin_const as *mut i32;
        let old_size = Self::size(this);
        // NOTE: The splitted allocation might no longer fulfill alignment
        // requirements by the Zone allocator, so do not delete it!
        let mut split_off = Self::new();
        split_off.storage_begin_ = split_begin;
        split_off.data_begin_ = split_begin;
        split_off.data_end_ = (*this).data_end_;
        split_off.storage_end_ = (*this).storage_end_;
        (*this).data_end_ = split_begin;
        (*this).storage_end_ = split_begin;
        split_off
    }

    // Appends the elements from `other` after the end of `this`.
    // In particular if `other` is directly adjacent to `this`, it does not
    // allocate or copy.
    #[inline]
    pub unsafe fn Append(this: *mut Self, zone: *mut Zone, mut other: Self) {
        if (*this).data_end_ == other.data_begin_ {
            (*this).data_end_ = other.data_end_;
            (*this).storage_end_ = other.storage_end_;
            return;
        }
        // General case: Copy into newly allocated vector.
        // TODO(dlehmann): One could check if `this` or `other` has enough capacity
        // such that one can avoid the allocation, but currently we never reach
        // this path anyway.
        let mut result = Self::new();
        let merged_size: usize = Self::size(this).wrapping_add(Self::size(&raw const other));
        Self::GrowAt_0(&raw mut result, zone, merged_size);
        result.data_begin_ = result.data_begin_.offset((merged_size as isize).wrapping_neg());
        copy_i32_ptr_i32_ptr(Self::begin(this), Self::end(this), result.data_begin_);
        copy_i32_ptr_i32_ptr(
            Self::begin(&raw mut other),
            Self::end(&raw mut other),
            result.data_begin_.add(Self::size(this)),
        );
        *this = result;
    }

    pub const kMinCapacity: usize = 2;

    #[inline]
    pub unsafe fn space_at_front(this: *const Self) -> usize {
        rt::ptr_diff((*this).data_begin_, (*this).storage_begin_) as usize
    }

    #[inline]
    pub unsafe fn space_at_back(this: *const Self) -> usize {
        rt::ptr_diff((*this).storage_end_, (*this).data_end_) as usize
    }

    #[inline(always)]
    pub unsafe fn push_front_unchecked(this: *mut Self, value: *const i32) {
        (*this).data_begin_ = (*this).data_begin_.sub(1);
        *(*this).data_begin_ = *value;
    }

    #[inline(never)]
    pub unsafe fn GrowAndPushFront(this: *mut Self, zone: *mut Zone, value: *const i32) {
        Self::GrowAt_0(this, zone, Self::capacity(this).wrapping_mul(2));
        Self::push_front_unchecked(this, value);
    }

    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacityAt_0(this: *mut Self, zone: *mut Zone) {
        if Self::space_at_front(this) > 0 {
            return;
        }
        Self::GrowAt_0(this, zone, Self::capacity(this).wrapping_mul(2));
    }

    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacityAt_1(this: *mut Self, zone: *mut Zone) {
        if Self::space_at_front(this) > 0 || Self::space_at_back(this) > 0 {
            return;
        }
        Self::GrowAt_1(this, zone, Self::capacity(this).wrapping_mul(2));
    }

    #[inline(never)]
    pub unsafe fn GrowAt_0(this: *mut Self, zone: *mut Zone, new_minimum_capacity: usize) {
        let mut old = *this;
        let new_capacity: usize = Self::kMinCapacity.max(new_minimum_capacity);
        (*this).storage_begin_ = Zone::AllocateArray_i32_i32_array(zone, new_capacity);
        (*this).storage_end_ = (*this).storage_begin_.add(new_capacity);
        let remaining_capacity: usize = new_capacity.wrapping_sub(Self::size(&raw const old));
        let remaining_capacity_front: usize =
            if 0 == kFront as i32 { remaining_capacity } else { remaining_capacity / 2 };
        (*this).data_begin_ = (*this).storage_begin_.add(remaining_capacity_front);
        (*this).data_end_ = (*this).data_begin_.add(Self::size(&raw const old));
        copy_i32_ptr_i32_ptr(Self::begin(&raw mut old), Self::end(&raw mut old), (*this).data_begin_);
    }

    #[inline(never)]
    pub unsafe fn GrowAt_1(this: *mut Self, zone: *mut Zone, new_minimum_capacity: usize) {
        let mut old = *this;
        let new_capacity: usize = Self::kMinCapacity.max(new_minimum_capacity);
        (*this).storage_begin_ = Zone::AllocateArray_i32_i32_array(zone, new_capacity);
        (*this).storage_end_ = (*this).storage_begin_.add(new_capacity);
        let remaining_capacity: usize = new_capacity.wrapping_sub(Self::size(&raw const old));
        let remaining_capacity_front: usize =
            if 1 == kFront as i32 { remaining_capacity } else { remaining_capacity / 2 };
        (*this).data_begin_ = (*this).storage_begin_.add(remaining_capacity_front);
        (*this).data_end_ = (*this).data_begin_.add(Self::size(&raw const old));
        copy_i32_ptr_i32_ptr(Self::begin(&raw mut old), Self::end(&raw mut old), (*this).data_begin_);
    }
}
