// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/sparse_array.h

use crate::lib::__algorithm::copy_n::copy_n;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::pod_array::PODArray;

// DESCRIPTION
//
// SparseArray<T>(m) is a map from integers in [0, m) to T values.
// It requires (sizeof(T)+sizeof(int))*m memory, but it provides
// fast iteration through the elements in the array and fast clearing
// of the array.  The array has a concept of certain elements being
// uninitialized (having no value).
//
// Insertion and deletion are constant time operations.
//
// Allocating the array is a constant time operation
// when memory allocation is a constant time operation.
//
// Clearing the array is a constant time operation (unusual!).
//
// Iterating through the array is an O(n) operation, where n
// is the number of items in the array (not O(m)).
//
// The array iterator visits entries in the order they were first
// inserted into the array.  It is safe to add items to the array while
// using an iterator: the iterator will visit indices added to the array
// during the iteration, but will not re-visit indices whose values
// change after visiting.  Thus SparseArray can be a convenient
// implementation of a work queue.
//
// The SparseArray implementation is NOT thread-safe.  It is up to the
// caller to make sure only one thread is accessing the array.  (Typically
// these arrays are temporary values and used in situations where speed is
// important.)
//
// The SparseArray interface does not present all the usual STL bells and
// whistles.
//
// Implemented with reference to Briggs & Torczon, An Efficient
// Representation for Sparse Sets, ACM Letters on Programming Languages
// and Systems, Volume 2, Issue 1-4 (March-Dec.  1993), pp.  59-69.
//
// Briggs & Torczon popularized this technique, but it had been known
// long before their paper.  They point out that Aho, Hopcroft, and
// Ullman's 1974 Design and Analysis of Computer Algorithms and Bentley's
// 1986 Programming Pearls both hint at the technique in exercises to the
// reader (in Aho & Hopcroft, exercise 2.12; in Bentley, column 1
// exercise 8).
//
// Briggs & Torczon describe a sparse set implementation.  I have
// trivially generalized it to create a sparse array (actually the original
// target of the AHU and Bentley exercises).

// IMPLEMENTATION
//
// SparseArray is an array dense_ and an array sparse_ of identical size.
// At any point, the number of elements in the sparse array is size_.
//
// The array dense_ contains the size_ elements in the sparse array (with
// their indices),
// in the order that the elements were first inserted.  This array is dense:
// the size_ pairs are dense_[0] through dense_[size_-1].
//
// The array sparse_ maps from indices in [0,m) to indices in [0,size_).
// For indices present in the array, dense_[sparse_[i]].index_ == i.
// For indices not present in the array, sparse_ can contain any value at all,
// perhaps outside the range [0, size_) but perhaps not.
//
// The lax requirement on sparse_ values makes clearing the array very easy:
// set size_ to 0.  Lookups are slightly more complicated.
// An index i has a value in the array if and only if:
//   sparse_[i] is in [0, size_) AND
//   dense_[sparse_[i]].index_ == i.
// If both these properties hold, only then it is safe to refer to
//   dense_[sparse_[i]].value_
// as the value associated with index i.
//
// To insert a new entry, set sparse_[i] to size_,
// initialize dense_[size_], and then increment size_.
//
// To make the sparse array as efficient as possible for non-primitive types,
// elements may or may not be destroyed when they are deleted from the sparse
// array through a call to resize(). They immediately become inaccessible, but
// they are only guaranteed to be destroyed when the SparseArray destructor is
// called.
//
// A moved-from SparseArray will be empty.

// Doing this simplifies the logic below.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseArray<Value> {
    pub size_: i32,
    pub sparse_: PODArray<i32>,
    pub dense_: PODArray<SparseArray_IndexValue<Value>>,
}

impl rt::Destroy for SparseArray<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SparseArray<i32>) { SparseArray::<i32>::dtor(this) }
}

impl SparseArray<*mut NFA_Thread> {
    pub unsafe fn new() -> Self {
        Self {
            size_: 0,
            sparse_: PODArray::<i32>::new(),
            dense_: PODArray::<SparseArray_IndexValue<*mut NFA_Thread>>::new(),
        }
    }

    /// Change the maximum size of the array.
    /// Invalidates all iterators.
    pub unsafe fn resize(this: *mut Self, new_max_size: i32) {
        if new_max_size > Self::max_size(this) {
            let old_max_size = Self::max_size(this);
            // Construct these first for exception safety.
            let mut a = PODArray::<i32>::re2_new_i32_9ff9b(new_max_size);
            let _a = rt::guard(&raw mut a);
            let mut b = PODArray::<SparseArray_IndexValue<*mut NFA_Thread>>::re2_new_i32_9ff9b(new_max_size);
            let _b = rt::guard(&raw mut b);
            copy_n::<i32>((*this).sparse_.data(), old_max_size, a.data());
            copy_n::<SparseArray_IndexValue<*mut NFA_Thread>>((*this).dense_.data(), old_max_size, b.data());
            PODArray::<i32>::op_assign(&raw mut (*this).sparse_, &raw mut a);
            PODArray::<SparseArray_IndexValue<*mut NFA_Thread>>::op_assign(&raw mut (*this).dense_, &raw mut b);
        }
        if (*this).size_ > new_max_size {
            (*this).size_ = new_max_size;
        }
    }
}

impl<Value: Copy> SparseArray<Value> {
    /// Return the number of entries in the array.
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).size_ }

    /// Iterate over the array.
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut SparseArray_IndexValue<Value> { (*this).dense_.data() }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut SparseArray_IndexValue<Value> {
        (*this).dense_.data().offset((*this).size_ as isize)
    }

    /// Return the maximum size of the array.
    /// Indices can be in the range [0, max_size).
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> i32 {
        if !(*this).dense_.data().is_null() {
            PODArray::<SparseArray_IndexValue<Value>>::size(&raw const (*this).dense_)
        } else {
            0
        }
    }

    /// Clear the array.
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).size_ = 0; }

    /// Set the value at new index i to v.
    /// Fast but unsafe: only use if has_index(i) is false.
    #[inline]
    pub unsafe fn set_new(this: *mut Self, i: i32, v: *const Value) -> *mut SparseArray_IndexValue<Value> {
        Self::SetInternal(this, false, i, v)
    }

    /// Get the value at index i.
    /// Fast but unsafe: only use if has_index(i) is true.
    #[inline]
    pub unsafe fn get_existing(this: *mut Self, i: i32) -> *mut Value {
        &raw mut (*(*this).dense_.op_index(*(*this).sparse_.op_index(i))).value_
    }

    #[inline]
    pub unsafe fn SetInternal(
        this: *mut Self,
        allow_existing: bool,
        i: i32,
        v: *const Value,
    ) -> *mut SparseArray_IndexValue<Value> {
        if i as u32 >= Self::max_size(this) as u32 {
            // Semantically, end() would be better here, but we already know
            // the user did something stupid, so begin() insulates them from
            // dereferencing an invalid pointer.
            return Self::begin(this);
        }
        if !allow_existing {
            Self::create_index(this, i);
        } else if !Self::has_index(this, i) {
            Self::create_index(this, i);
        }
        Self::SetExistingInternal(this, i, *v)
    }

    #[inline]
    pub unsafe fn SetExistingInternal(this: *mut Self, i: i32, v: Value) -> *mut SparseArray_IndexValue<Value> {
        (*(*this).dense_.op_index(*(*this).sparse_.op_index(i))).value_ = v;
        (*this).dense_.data().offset(*(*this).sparse_.op_index(i) as isize)
    }

    /// Check whether index i is in the array.
    pub unsafe fn has_index(this: *const Self, i: i32) -> bool {
        if i as u32 >= Self::max_size(this) as u32 {
            return false;
        }
        // Unsigned comparison avoids checking sparse_[i] < 0.
        (*(*this).sparse_.op_index(i) as u32) < (*this).size_ as u32
            && (*(*this).dense_.op_index(*(*this).sparse_.op_index(i))).index_ == i
    }

    /// Add the index i to the array.
    /// Only use if has_index(i) is known to be false.
    /// Since it doesn't set the value associated with i,
    /// this function is private, only intended as a helper
    /// for other methods.
    pub unsafe fn create_index(this: *mut Self, i: i32) {
        *(*this).sparse_.op_index(i) = (*this).size_;
        (*(*this).dense_.op_index((*this).size_)).index_ = i;
        (*this).size_ = (*this).size_.wrapping_add(1);
    }

    pub unsafe fn dtor(this: *mut Self) {
        PODArray::<SparseArray_IndexValue<Value>>::dtor(&raw mut (*this).dense_);
        PODArray::<i32>::dtor(&raw mut (*this).sparse_);
    }
}

impl SparseArray<i32> {
    /// Set the value at index i to v.
    #[inline]
    pub unsafe fn set(this: *mut Self, i: i32, v: *const i32) -> *mut SparseArray_IndexValue<i32> {
        Self::SetInternal(this, true, i, v)
    }

    /// Set the value at index i to v.
    /// Fast but unsafe: only use if has_index(i) is true.
    #[inline]
    pub unsafe fn set_existing(this: *mut Self, i: i32, v: i32) -> *mut SparseArray_IndexValue<i32> {
        Self::SetExistingInternal(this, i, v)
    }

    pub unsafe fn new_SparseArray_i32_ref(src: *const Self) -> Self {
        let this = Self {
            size_: (*src).size_,
            sparse_: PODArray::<i32>::re2_new_i32_9ff9b(Self::max_size(src)),
            dense_: PODArray::<SparseArray_IndexValue<i32>>::re2_new_i32_9ff9b(Self::max_size(src)),
        };
        copy_n::<i32>((*src).sparse_.data(), Self::max_size(src), this.sparse_.data());
        copy_n::<SparseArray_IndexValue<i32>>((*src).dense_.data(), Self::max_size(src), this.dense_.data());
        this
    }

    pub unsafe fn new_i32(max_size: i32) -> Self {
        Self {
            size_: 0,
            sparse_: PODArray::<i32>::re2_new_i32_9ff9b(max_size),
            dense_: PODArray::<SparseArray_IndexValue<i32>>::re2_new_i32_9ff9b(max_size),
        }
    }

    /// Comparison function for sorting.
    /// Can sort the sparse array so that future iterations
    /// will visit indices in increasing order using
    /// std::sort(arr.begin(), arr.end(), arr.less);
    pub unsafe fn less(a: SparseArray_IndexValue<i32>, b: SparseArray_IndexValue<i32>) -> bool { a.index_ < b.index_ }

    pub unsafe fn less_plain(p0: *const SparseArray_IndexValue<i32>, p1: *const SparseArray_IndexValue<i32>) -> bool {
        Self::less(*p0, *p1)
    }
}

/// IndexValue pairs: exposed in SparseArray::iterator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseArray_IndexValue<Value> {
    pub index_: i32,
    pub value_: Value,
}

impl<Value: Copy> SparseArray_IndexValue<Value> {
    #[inline]
    pub unsafe fn index(self) -> i32 { self.index_ }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut Value { &raw mut (*this).value_ }
}

impl SparseArray_IndexValue<i32> {
    #[inline]
    pub unsafe fn value_const(this: *const Self) -> *const i32 { &raw const (*this).value_ }
}
