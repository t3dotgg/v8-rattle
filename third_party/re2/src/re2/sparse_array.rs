// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/sparse_array.h

use crate::test_::unittests::copies::lib::__algorithm::copy_n::{
    copy_n_IndexValue_ptr_1033, copy_n_IndexValue_ptr_27a8, copy_n_i32_ptr_i32_i32_ptr_0,
};
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::pod_array::{
    PODArray_i32, re2_PODArray_IndexValue_60bcf, re2_PODArray_IndexValue_e1ce3,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseArray_i32 {
    pub size_: i32,
    pub sparse_: PODArray_i32,
    pub dense_: re2_PODArray_IndexValue_e1ce3,
}

impl rt::Destroy for SparseArray_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SparseArray_i32) { SparseArray_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseArray_Thread_ptr {
    pub size_: i32,
    pub sparse_: PODArray_i32,
    pub dense_: re2_PODArray_IndexValue_60bcf,
}

impl SparseArray_Thread_ptr {
    pub unsafe fn new() -> Self {
        Self { size_: 0, sparse_: PODArray_i32::new(), dense_: re2_PODArray_IndexValue_60bcf::new() }
    }
}

impl SparseArray_i32 {
    // Return the number of entries in the array.
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).size_ }
}

impl SparseArray_Thread_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).size_ }
}

impl SparseArray_i32 {
    // Iterate over the array.
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut SparseArray_i32_IndexValue { (*this).dense_.data() }
}

impl SparseArray_Thread_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut SparseArray_Thread_ptr_IndexValue { (*this).dense_.data() }
}

impl SparseArray_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut SparseArray_i32_IndexValue {
        (*this).dense_.data().offset((*this).size_ as isize)
    }
}

impl SparseArray_Thread_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut SparseArray_Thread_ptr_IndexValue {
        (*this).dense_.data().offset((*this).size_ as isize)
    }
}

impl SparseArray_i32 {
    // Return the maximum size of the array.
    // Indices can be in the range [0, max_size).
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> i32 {
        if !(*this).dense_.data().is_null() {
            re2_PODArray_IndexValue_e1ce3::size(&raw const (*this).dense_)
        } else {
            0
        }
    }
}

impl SparseArray_Thread_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> i32 {
        if !(*this).dense_.data().is_null() {
            re2_PODArray_IndexValue_60bcf::size(&raw const (*this).dense_)
        } else {
            0
        }
    }
}

impl SparseArray_i32 {
    // Clear the array.
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).size_ = 0; }
}

impl SparseArray_Thread_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).size_ = 0; }
}

impl SparseArray_i32 {
    // Set the value at index i to v.
    #[inline]
    pub unsafe fn set(this: *mut Self, i: i32, v: *const i32) -> *mut SparseArray_i32_IndexValue {
        Self::SetInternal(this, true, i, v)
    }

    // Set the value at new index i to v.
    // Fast but unsafe: only use if has_index(i) is false.
    #[inline]
    pub unsafe fn set_new(this: *mut Self, i: i32, v: *const i32) -> *mut SparseArray_i32_IndexValue {
        Self::SetInternal(this, false, i, v)
    }
}

impl SparseArray_Thread_ptr {
    #[inline]
    pub unsafe fn set_new(
        this: *mut Self,
        i: i32,
        v: *const *mut NFA_Thread,
    ) -> *mut SparseArray_Thread_ptr_IndexValue {
        Self::SetInternal(this, false, i, v)
    }
}

impl SparseArray_i32 {
    // Set the value at index i to v.
    // Fast but unsafe: only use if has_index(i) is true.
    #[inline]
    pub unsafe fn set_existing(this: *mut Self, i: i32, v: i32) -> *mut SparseArray_i32_IndexValue {
        Self::SetExistingInternal(this, i, v)
    }

    // Get the value at index i.
    // Fast but unsafe: only use if has_index(i) is true.
    #[inline]
    pub unsafe fn get_existing(this: *mut Self, i: i32) -> *mut i32 {
        &raw mut (*(*this).dense_.op_index(*(*this).sparse_.op_index(i))).value_
    }
}

impl SparseArray_Thread_ptr {
    #[inline]
    pub unsafe fn get_existing(this: *mut Self, i: i32) -> *mut *mut NFA_Thread {
        &raw mut (*(*this).dense_.op_index(*(*this).sparse_.op_index(i))).value_
    }
}

impl SparseArray_i32 {
    #[inline]
    pub unsafe fn SetInternal(
        this: *mut Self,
        allow_existing: bool,
        i: i32,
        v: *const i32,
    ) -> *mut SparseArray_i32_IndexValue {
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
}

impl SparseArray_Thread_ptr {
    #[inline]
    pub unsafe fn SetInternal(
        this: *mut Self,
        allow_existing: bool,
        i: i32,
        v: *const *mut NFA_Thread,
    ) -> *mut SparseArray_Thread_ptr_IndexValue {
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
}

impl SparseArray_i32 {
    #[inline]
    pub unsafe fn SetExistingInternal(this: *mut Self, i: i32, v: i32) -> *mut SparseArray_i32_IndexValue {
        (*(*this).dense_.op_index(*(*this).sparse_.op_index(i))).value_ = v;
        (*this).dense_.data().offset(*(*this).sparse_.op_index(i) as isize)
    }
}

impl SparseArray_Thread_ptr {
    #[inline]
    pub unsafe fn SetExistingInternal(
        this: *mut Self,
        i: i32,
        v: *mut NFA_Thread,
    ) -> *mut SparseArray_Thread_ptr_IndexValue {
        (*(*this).dense_.op_index(*(*this).sparse_.op_index(i))).value_ = v;
        (*this).dense_.data().offset(*(*this).sparse_.op_index(i) as isize)
    }
}

impl SparseArray_i32 {
    pub unsafe fn new_SparseArray_i32_ref(src: *const Self) -> Self {
        let this = Self {
            size_: (*src).size_,
            sparse_: PODArray_i32::new_i32(Self::max_size(src)),
            dense_: re2_PODArray_IndexValue_e1ce3::new(Self::max_size(src)),
        };
        copy_n_i32_ptr_i32_i32_ptr_0((*src).sparse_.data(), Self::max_size(src), this.sparse_.data());
        copy_n_IndexValue_ptr_1033((*src).dense_.data(), Self::max_size(src), this.dense_.data());
        this
    }
}

// IndexValue pairs: exposed in SparseArray::iterator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseArray_i32_IndexValue {
    pub index_: i32,
    pub value_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseArray_Thread_ptr_IndexValue {
    pub index_: i32,
    pub value_: *mut NFA_Thread,
}

impl SparseArray_i32_IndexValue {
    #[inline]
    pub unsafe fn index(self) -> i32 { self.index_ }
}

impl SparseArray_Thread_ptr_IndexValue {
    #[inline]
    pub unsafe fn index(self) -> i32 { self.index_ }
}

impl SparseArray_i32_IndexValue {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut i32 { &raw mut (*this).value_ }
}

impl SparseArray_Thread_ptr_IndexValue {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut *mut NFA_Thread { &raw mut (*this).value_ }
}

impl SparseArray_i32_IndexValue {
    #[inline]
    pub unsafe fn value_const(this: *const Self) -> *const i32 { &raw const (*this).value_ }
}

impl SparseArray_Thread_ptr {
    // Change the maximum size of the array.
    // Invalidates all iterators.
    pub unsafe fn resize(this: *mut Self, new_max_size: i32) {
        if new_max_size > Self::max_size(this) {
            let old_max_size = Self::max_size(this);
            // Construct these first for exception safety.
            let mut a = PODArray_i32::new_i32(new_max_size);
            let _a = rt::guard(&raw mut a);
            let mut b = re2_PODArray_IndexValue_60bcf::new_i32(new_max_size);
            let _b = rt::guard(&raw mut b);
            copy_n_i32_ptr_i32_i32_ptr_0((*this).sparse_.data(), old_max_size, a.data());
            copy_n_IndexValue_ptr_27a8((*this).dense_.data(), old_max_size, b.data());
            PODArray_i32::op_assign(&raw mut (*this).sparse_, &raw mut a);
            re2_PODArray_IndexValue_60bcf::op_assign(&raw mut (*this).dense_, &raw mut b);
        }
        if (*this).size_ > new_max_size {
            (*this).size_ = new_max_size;
        }
    }
}

impl SparseArray_i32 {
    // Check whether index i is in the array.
    pub unsafe fn has_index(this: *const Self, i: i32) -> bool {
        if i as u32 >= Self::max_size(this) as u32 {
            return false;
        }
        // Unsigned comparison avoids checking sparse_[i] < 0.
        (*(*this).sparse_.op_index(i) as u32) < (*this).size_ as u32
            && (*(*this).dense_.op_index(*(*this).sparse_.op_index(i))).index_ == i
    }
}

impl SparseArray_Thread_ptr {
    pub unsafe fn has_index(this: *const Self, i: i32) -> bool {
        if i as u32 >= Self::max_size(this) as u32 {
            return false;
        }
        // Unsigned comparison avoids checking sparse_[i] < 0.
        (*(*this).sparse_.op_index(i) as u32) < (*this).size_ as u32
            && (*(*this).dense_.op_index(*(*this).sparse_.op_index(i))).index_ == i
    }
}

impl SparseArray_i32 {
    pub unsafe fn create_index(this: *mut Self, i: i32) {
        *(*this).sparse_.op_index(i) = (*this).size_;
        (*(*this).dense_.op_index((*this).size_)).index_ = i;
        (*this).size_ = (*this).size_.wrapping_add(1);
    }
}

impl SparseArray_Thread_ptr {
    pub unsafe fn create_index(this: *mut Self, i: i32) {
        *(*this).sparse_.op_index(i) = (*this).size_;
        (*(*this).dense_.op_index((*this).size_)).index_ = i;
        (*this).size_ = (*this).size_.wrapping_add(1);
    }
}

impl SparseArray_i32 {
    pub unsafe fn new(max_size: i32) -> Self {
        Self {
            size_: 0,
            sparse_: PODArray_i32::new_i32(max_size),
            dense_: re2_PODArray_IndexValue_e1ce3::new(max_size),
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        re2_PODArray_IndexValue_e1ce3::dtor(&raw mut (*this).dense_);
        PODArray_i32::dtor(&raw mut (*this).sparse_);
    }
}

impl SparseArray_Thread_ptr {
    pub unsafe fn dtor(this: *mut Self) {
        re2_PODArray_IndexValue_60bcf::dtor(&raw mut (*this).dense_);
        PODArray_i32::dtor(&raw mut (*this).sparse_);
    }
}

impl SparseArray_i32 {
    // Comparison function for sorting.
    pub unsafe fn less(a: SparseArray_i32_IndexValue, b: SparseArray_i32_IndexValue) -> bool { a.index_ < b.index_ }

    pub unsafe fn less_plain(p0: *const SparseArray_i32_IndexValue, p1: *const SparseArray_i32_IndexValue) -> bool {
        Self::less(*p0, *p1)
    }
}
