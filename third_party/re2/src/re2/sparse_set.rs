// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/sparse_set.h

use crate::third_party::re2::src::re2::pod_array::PODArray;
use rt::{Place as _, Ptr, Text as _};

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
pub struct SparseSet {
    pub size: i32,
    pub sparse: PODArray<i32>,
    pub dense: PODArray<i32>,
}

impl SparseSet {
    /// Indicate whether the set is empty.
    #[inline]
    pub unsafe fn empty(&self) -> i32 { (self.size == 0) as i32 }

    /// Iterate over the set.
    #[inline]
    pub unsafe fn begin(&self) -> Ptr<i32> { self.dense.data() }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<i32> { self.dense.data().offset(self.size as isize) }

    /// Return the maximum size of the set.
    /// Indices can be in the range [0, max_size).
    #[inline]
    pub unsafe fn max_size(&self) -> i32 { if !self.dense.data().is_null() { self.dense.size() } else { 0 } }

    /// Clear the set.
    #[inline]
    pub unsafe fn clear(&self) { self.m().size = 0; }

    /// Insert index i into the set.
    #[inline]
    pub unsafe fn insert(&self, i: i32) -> Ptr<i32> { self.insert_internal(true, i) }

    /// Insert index i into the set.
    /// Fast but unsafe: only use if contains(i) is false.
    #[inline]
    pub unsafe fn insert_new(&self, i: i32) -> Ptr<i32> { self.insert_internal(false, i) }

    #[inline]
    pub unsafe fn insert_internal(&self, allow_existing: bool, i: i32) -> Ptr<i32> {
        if i as u32 >= self.max_size() as u32 {
            // Semantically, end() would be better here, but we already know
            // the user did something stupid, so begin() insulates them from
            // dereferencing an invalid pointer.
            return self.begin();
        }
        if !allow_existing {
            self.create_index(i);
        } else if !self.contains(i) {
            self.create_index(i);
        }
        self.dense.data().offset(*self.sparse.index(i) as isize)
    }

    /// Check whether index i is in the set.
    pub unsafe fn contains(&self, i: i32) -> bool {
        if i as u32 >= self.max_size() as u32 {
            return false;
        }
        // Unsigned comparison avoids checking sparse[i] < 0.
        (*self.sparse.index(i) as u32) < self.size as u32 && *self.dense.index(*self.sparse.index(i)) == i
    }

    /// Add the index i to the set.
    /// Only use if contains(i) is known to be false.
    /// This function is private, only intended as a helper
    /// for other methods.
    pub unsafe fn create_index(&self, i: i32) {
        *self.sparse.index(i).m() = self.size;
        *self.dense.index(self.size).m() = i;
        self.m().size = self.size.wrapping_add(1);
    }

    pub unsafe fn new(max_size: i32) -> Self {
        Self { size: 0, sparse: PODArray::with_len(max_size), dense: PODArray::with_len(max_size) }
    }

    pub unsafe fn destroy(&self) {
        self.dense.destroy();
        self.sparse.destroy();
    }
}

impl rt::Destroy for SparseSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut SparseSet) { SparseSet::destroy(&*this) }
}
