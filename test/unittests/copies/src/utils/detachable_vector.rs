// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/detachable-vector.h

use crate::src::copies::lib::__algorithm::copy::{copy_i32_ptr_i32_ptr, copy_usize_ptr_usize_ptr};
use crate::src::utils::detachable_vector::{DetachableVectorBase, DetachableVectorBase_kMinimumCapacity};

// This class wraps an array and provides a few of the common member
// functions for accessing the data. Two extra methods are also provided: free()
// and detach(), which allow for manual control of the backing store. This is
// currently required for use in the HandleScopeImplementer. Any other class
// should just use a std::vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_i32 {
    pub base: DetachableVectorBase,
}

impl rt::Destroy for DetachableVector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut DetachableVector_i32) { DetachableVector_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_usize {
    pub base: DetachableVectorBase,
}

impl rt::Destroy for DetachableVector_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut DetachableVector_usize) { DetachableVector_usize::dtor(this) }
}

impl DetachableVector_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: DetachableVectorBase::new() } }
}

impl DetachableVector_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: DetachableVectorBase::new() } }
}

impl DetachableVector_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = Self::data(this);
        if !p_1.is_null() {
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }
}

impl DetachableVector_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = Self::data(this);
        if !p_1.is_null() {
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }
}

impl DetachableVector_i32 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *const i32) {
        if (*this).base.size_ == (*this).base.capacity_ {
            let new_capacity: usize =
                (*DetachableVectorBase_kMinimumCapacity.p()).max(2usize.wrapping_mul((*this).base.capacity_));
            Self::Resize(this, new_capacity);
        }
        *Self::data(this).add((*this).base.size_) = *value;
        (*this).base.size_ = (*this).base.size_.wrapping_add(1);
    }
}

impl DetachableVector_usize {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *const usize) {
        if (*this).base.size_ == (*this).base.capacity_ {
            let new_capacity: usize =
                (*DetachableVectorBase_kMinimumCapacity.p()).max(2usize.wrapping_mul((*this).base.capacity_));
            Self::Resize(this, new_capacity);
        }
        *Self::data(this).add((*this).base.size_) = *value;
        (*this).base.size_ = (*this).base.size_.wrapping_add(1);
    }
}

impl DetachableVector_i32 {
    // Free the backing store and clear our reference to it.
    #[inline]
    pub unsafe fn free(this: *mut Self) {
        let p_1 = Self::data(this);
        if !p_1.is_null() {
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
        (*this).base.data_ = std::ptr::null_mut::<rt::c_void>();
        (*this).base.capacity_ = 0;
        (*this).base.size_ = 0;
    }

    #[inline]
    pub unsafe fn at(this: *const Self, i: usize) -> *mut i32 { Self::data(this).add(i) }
}

impl DetachableVector_usize {
    #[inline]
    pub unsafe fn at(this: *const Self, i: usize) -> *mut usize { Self::data(this).add(i) }
}

impl DetachableVector_i32 {
    #[inline]
    pub unsafe fn back(this: *const Self) -> *mut i32 { Self::at(this, (*this).base.size_.wrapping_sub(1)) }
}

impl DetachableVector_usize {
    #[inline]
    pub unsafe fn back(this: *const Self) -> *mut usize { Self::at(this, (*this).base.size_.wrapping_sub(1)) }
}

impl DetachableVector_i32 {
    #[inline]
    pub unsafe fn front(this: *const Self) -> *mut i32 { Self::at(this, 0) }
}

impl DetachableVector_usize {
    #[inline]
    pub unsafe fn shrink_to_fit(this: *mut Self) {
        let new_capacity: usize = (*this).base.size_.max(*DetachableVectorBase_kMinimumCapacity.p());
        if new_capacity < (*this).base.capacity_ / 2 {
            Self::Resize(this, new_capacity);
        }
    }
}

impl DetachableVector_i32 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut i32 { (*this).base.data_ as *mut i32 }
}

impl DetachableVector_usize {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut usize { (*this).base.data_ as *mut usize }
}

impl DetachableVector_i32 {
    #[inline]
    pub unsafe fn Resize(this: *mut Self, new_capacity: usize) {
        let new_data_ = rt::operator_new(rt::array_size::<i32>(new_capacity, 0)) as *mut i32;
        copy_i32_ptr_i32_ptr(Self::data(this), Self::data(this).add((*this).base.size_), new_data_);
        let p_2 = Self::data(this);
        if !p_2.is_null() {
            rt::operator_delete(p_2 as *mut rt::c_void);
        }
        (*this).base.data_ = new_data_ as *mut rt::c_void;
        (*this).base.capacity_ = new_capacity;
    }
}

impl DetachableVector_usize {
    #[inline]
    pub unsafe fn Resize(this: *mut Self, new_capacity: usize) {
        let new_data_ = rt::operator_new(rt::array_size::<usize>(new_capacity, 0)) as *mut usize;
        copy_usize_ptr_usize_ptr(Self::data(this), Self::data(this).add((*this).base.size_), new_data_);
        let p_2 = Self::data(this);
        if !p_2.is_null() {
            rt::operator_delete(p_2 as *mut rt::c_void);
        }
        (*this).base.data_ = new_data_ as *mut rt::c_void;
        (*this).base.capacity_ = new_capacity;
    }
}
