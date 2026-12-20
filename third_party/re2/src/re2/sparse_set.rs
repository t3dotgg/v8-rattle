// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/sparse_set.h

use crate::third_party::re2::src::re2::pod_array::PODArray;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseSet {
    pub size_: i32,
    pub sparse_: PODArray<i32>,
    pub dense_: PODArray<i32>,
}

impl rt::Destroy for SparseSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut SparseSet) { SparseSet::dtor(this) }
}

impl SparseSet {
    // Indicate whether the set is empty.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> i32 { ((*this).size_ == 0) as i32 }

    // Iterate over the set.
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut i32 { (*this).dense_.data() }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut i32 { (*this).dense_.data().offset((*this).size_ as isize) }

    // Return the maximum size of the set.
    // Indices can be in the range [0, max_size).
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> i32 {
        if !(*this).dense_.data().is_null() { PODArray::<i32>::size(&raw const (*this).dense_) } else { 0 }
    }

    // Clear the set.
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).size_ = 0; }

    // Insert index i into the set.
    #[inline]
    pub unsafe fn insert(this: *mut Self, i: i32) -> *mut i32 { Self::InsertInternal(this, true, i) }

    // Insert index i into the set.
    // Fast but unsafe: only use if contains(i) is false.
    #[inline]
    pub unsafe fn insert_new(this: *mut Self, i: i32) -> *mut i32 { Self::InsertInternal(this, false, i) }

    #[inline]
    pub unsafe fn InsertInternal(this: *mut Self, allow_existing: bool, i: i32) -> *mut i32 {
        if i as u32 >= Self::max_size(this) as u32 {
            // Semantically, end() would be better here, but we already know
            // the user did something stupid, so begin() insulates them from
            // dereferencing an invalid pointer.
            return Self::begin(this);
        }
        if !allow_existing {
            Self::create_index(this, i);
        } else if !Self::contains(this, i) {
            Self::create_index(this, i);
        }
        (*this).dense_.data().offset(*(*this).sparse_.op_index(i) as isize)
    }

    // Check whether index i is in the set.
    pub unsafe fn contains(this: *const Self, i: i32) -> bool {
        if i as u32 >= Self::max_size(this) as u32 {
            return false;
        }
        // Unsigned comparison avoids checking sparse_[i] < 0.
        (*(*this).sparse_.op_index(i) as u32) < (*this).size_ as u32
            && *(*this).dense_.op_index(*(*this).sparse_.op_index(i)) == i
    }

    pub unsafe fn create_index(this: *mut Self, i: i32) {
        *(*this).sparse_.op_index(i) = (*this).size_;
        *(*this).dense_.op_index((*this).size_) = i;
        (*this).size_ = (*this).size_.wrapping_add(1);
    }

    pub unsafe fn new(max_size: i32) -> Self {
        Self { size_: 0, sparse_: PODArray::<i32>::new_i32(max_size), dense_: PODArray::<i32>::new_i32(max_size) }
    }

    pub unsafe fn dtor(this: *mut Self) {
        PODArray::<i32>::dtor(&raw mut (*this).dense_);
        PODArray::<i32>::dtor(&raw mut (*this).sparse_);
    }
}
