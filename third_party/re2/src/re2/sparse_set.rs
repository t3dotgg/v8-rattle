// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/sparse_set.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::third_party::re2::src::re2::pod_array::PODArray;

// DESCRIPTION
//
// SparseSet(m) is a set of integers in [0, m).
// It requires sizeof(int)*m memory, but it provides
// fast iteration through the elements in the set and fast clearing
// of the set.
//
// Insertion and deletion are constant time operations.
//
// Allocating the set is a constant time operation
// when memory allocation is a constant time operation.
//
// Clearing the set is a constant time operation (unusual!).
//
// Iterating through the set is an O(n) operation, where n
// is the number of items in the set (not O(m)).
//
// The set iterator visits entries in the order they were first
// inserted into the set.  It is safe to add items to the set while
// using an iterator: the iterator will visit indices added to the set
// during the iteration, but will not re-visit indices whose values
// change after visiting.  Thus SparseSet can be a convenient
// implementation of a work queue.
//
// The SparseSet implementation is NOT thread-safe.  It is up to the
// caller to make sure only one thread is accessing the set.  (Typically
// these sets are temporary values and used in situations where speed is
// important.)
//
// The SparseSet interface does not present all the usual STL bells and
// whistles.
//
// Implemented with reference to Briggs & Torczon, An Efficient
// Representation for Sparse Sets, ACM Letters on Programming Languages
// and Systems, Volume 2, Issue 1-4 (March-Dec.  1993), pp.  59-69.
//
// This is a specialization of sparse array; see sparse_array.h.

// IMPLEMENTATION
//
// See sparse_array.h for implementation details.

// Doing this simplifies the logic below.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseSetT {
    pub size: i32,
    pub sparse: PODArray<i32>,
    pub dense: PODArray<i32>,
}

impl SparseSetT {
    /// Indicate whether the set is empty.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> i32 { ((*this).size == 0) as i32 }

    /// Iterate over the set.
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut i32 { (*this).dense.data() }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut i32 { (*this).dense.data().offset((*this).size as isize) }

    /// Return the maximum size of the set.
    /// Indices can be in the range [0, max_size).
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> i32 {
        if !(*this).dense.data().is_null() { PODArray::<i32>::size(&raw const (*this).dense) } else { 0 }
    }

    /// Clear the set.
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).size = 0; }

    /// Insert index i into the set.
    #[inline]
    pub unsafe fn insert(this: *mut Self, i: i32) -> *mut i32 { Self::insert_internal(this, true, i) }

    /// Insert index i into the set.
    /// Fast but unsafe: only use if contains(i) is false.
    #[inline]
    pub unsafe fn insert_new(this: *mut Self, i: i32) -> *mut i32 { Self::insert_internal(this, false, i) }

    #[inline]
    pub unsafe fn insert_internal(this: *mut Self, allow_existing: bool, i: i32) -> *mut i32 {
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
        (*this).dense.data().offset(*(*this).sparse.index(i) as isize)
    }

    /// Check whether index i is in the set.
    pub unsafe fn contains(this: *const Self, i: i32) -> bool {
        if i as u32 >= Self::max_size(this) as u32 {
            return false;
        }
        // Unsigned comparison avoids checking sparse[i] < 0.
        (*(*this).sparse.index(i) as u32) < (*this).size as u32 && *(*this).dense.index(*(*this).sparse.index(i)) == i
    }

    /// Add the index i to the set.
    /// Only use if contains(i) is known to be false.
    /// This function is private, only intended as a helper
    /// for other methods.
    pub unsafe fn create_index(this: *mut Self, i: i32) {
        *(*this).sparse.index(i) = (*this).size;
        *(*this).dense.index((*this).size) = i;
        (*this).size = (*this).size.wrapping_add(1);
    }

    pub unsafe fn new(max_size: i32) -> Self {
        Self { size: 0, sparse: PODArray::<i32>::with_len(max_size), dense: PODArray::<i32>::with_len(max_size) }
    }

    pub unsafe fn destroy(this: *mut Self) {
        PODArray::<i32>::destroy(&raw mut (*this).dense);
        PODArray::<i32>::destroy(&raw mut (*this).sparse);
    }
}

impl rt::Destroy for SparseSetT {
    #[inline(always)]
    unsafe fn destroy(this: *mut SparseSetT) { SparseSetT::destroy(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for SparseSetT {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SparseSetT::destroy(this) }
}
