// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/sparse_array.h

use crate::lib::__algorithm::copy_n::__Cr_copy_n_T_i32_T_85_c6649;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::pod_array::PODArray;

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

    // Change the maximum size of the array.
    // Invalidates all iterators.
    pub unsafe fn resize(this: *mut Self, new_max_size: i32) {
        if new_max_size > Self::max_size(this) {
            let old_max_size = Self::max_size(this);
            // Construct these first for exception safety.
            let mut a = PODArray::<i32>::new_i32(new_max_size);
            let _a = rt::guard(&raw mut a);
            let mut b = PODArray::<SparseArray_IndexValue<*mut NFA_Thread>>::new_i32(new_max_size);
            let _b = rt::guard(&raw mut b);
            __Cr_copy_n_T_i32_T_85_c6649::<i32>((*this).sparse_.data(), old_max_size, a.data());
            __Cr_copy_n_T_i32_T_85_c6649::<SparseArray_IndexValue<*mut NFA_Thread>>(
                (*this).dense_.data(),
                old_max_size,
                b.data(),
            );
            PODArray::<i32>::op_assign(&raw mut (*this).sparse_, &raw mut a);
            PODArray::<SparseArray_IndexValue<*mut NFA_Thread>>::op_assign(&raw mut (*this).dense_, &raw mut b);
        }
        if (*this).size_ > new_max_size {
            (*this).size_ = new_max_size;
        }
    }
}

impl<Value: Copy> SparseArray<Value> {
    // Return the number of entries in the array.
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).size_ }

    // Iterate over the array.
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut SparseArray_IndexValue<Value> { (*this).dense_.data() }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut SparseArray_IndexValue<Value> {
        (*this).dense_.data().offset((*this).size_ as isize)
    }

    // Return the maximum size of the array.
    // Indices can be in the range [0, max_size).
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> i32 {
        if !(*this).dense_.data().is_null() {
            PODArray::<SparseArray_IndexValue<Value>>::size(&raw const (*this).dense_)
        } else {
            0
        }
    }

    // Clear the array.
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).size_ = 0; }

    // Set the value at new index i to v.
    // Fast but unsafe: only use if has_index(i) is false.
    #[inline]
    pub unsafe fn set_new(this: *mut Self, i: i32, v: *const Value) -> *mut SparseArray_IndexValue<Value> {
        Self::SetInternal(this, false, i, v)
    }

    // Get the value at index i.
    // Fast but unsafe: only use if has_index(i) is true.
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

    // Check whether index i is in the array.
    pub unsafe fn has_index(this: *const Self, i: i32) -> bool {
        if i as u32 >= Self::max_size(this) as u32 {
            return false;
        }
        // Unsigned comparison avoids checking sparse_[i] < 0.
        (*(*this).sparse_.op_index(i) as u32) < (*this).size_ as u32
            && (*(*this).dense_.op_index(*(*this).sparse_.op_index(i))).index_ == i
    }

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
    // Set the value at index i to v.
    #[inline]
    pub unsafe fn set(this: *mut Self, i: i32, v: *const i32) -> *mut SparseArray_IndexValue<i32> {
        Self::SetInternal(this, true, i, v)
    }

    // Set the value at index i to v.
    // Fast but unsafe: only use if has_index(i) is true.
    #[inline]
    pub unsafe fn set_existing(this: *mut Self, i: i32, v: i32) -> *mut SparseArray_IndexValue<i32> {
        Self::SetExistingInternal(this, i, v)
    }

    pub unsafe fn new_SparseArray_i32_ref(src: *const Self) -> Self {
        let this = Self {
            size_: (*src).size_,
            sparse_: PODArray::<i32>::new_i32(Self::max_size(src)),
            dense_: PODArray::<SparseArray_IndexValue<i32>>::new_i32(Self::max_size(src)),
        };
        __Cr_copy_n_T_i32_T_85_c6649::<i32>((*src).sparse_.data(), Self::max_size(src), this.sparse_.data());
        __Cr_copy_n_T_i32_T_85_c6649::<SparseArray_IndexValue<i32>>(
            (*src).dense_.data(),
            Self::max_size(src),
            this.dense_.data(),
        );
        this
    }

    pub unsafe fn new_i32(max_size: i32) -> Self {
        Self {
            size_: 0,
            sparse_: PODArray::<i32>::new_i32(max_size),
            dense_: PODArray::<SparseArray_IndexValue<i32>>::new_i32(max_size),
        }
    }

    // Comparison function for sorting.
    pub unsafe fn less(a: SparseArray_IndexValue<i32>, b: SparseArray_IndexValue<i32>) -> bool { a.index_ < b.index_ }

    pub unsafe fn less_plain(p0: *const SparseArray_IndexValue<i32>, p1: *const SparseArray_IndexValue<i32>) -> bool {
        Self::less(*p0, *p1)
    }
}

// IndexValue pairs: exposed in SparseArray::iterator.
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
