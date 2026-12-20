// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/detachable-vector.cc, src/utils/detachable-vector.h

use crate::src::copies::lib::__algorithm::copy::{copy_1b9c, copy_8342, copy_usize_ptr_ptr_usize_ptr_ptr};
use crate::src::objects::tagged::{Tagged_Context, Tagged_NativeContext};
use std::mem::offset_of;

pub static DetachableVectorBase_kMinimumCapacity: rt::Const<usize> = rt::Const::new(8);

pub static DetachableVectorBase_kDataOffset: rt::Const<usize> = rt::Const::new(offset_of!(DetachableVectorBase, data_));

pub static DetachableVectorBase_kCapacityOffset: rt::Const<usize> =
    rt::Const::new(offset_of!(DetachableVectorBase, capacity_));

pub static DetachableVectorBase_kSizeOffset: rt::Const<usize> = rt::Const::new(offset_of!(DetachableVectorBase, size_));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorBase {
    pub data_: *mut rt::c_void,
    pub capacity_: usize,
    pub size_: usize,
}

impl DetachableVectorBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: std::ptr::null_mut::<rt::c_void>(), capacity_: 0, size_: 0 } }

    // Clear our reference to the backing store. Does not delete it!
    #[inline]
    pub unsafe fn detach(this: *mut Self) {
        (*this).data_ = std::ptr::null_mut::<rt::c_void>();
        (*this).capacity_ = 0;
        (*this).size_ = 0;
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) { (*this).size_ = (*this).size_.wrapping_sub(1); }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).capacity_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size_ == 0 }
}

// This class wraps an array and provides a few of the common member
// functions for accessing the data. Two extra methods are also provided: free()
// and detach(), which allow for manual control of the backing store. This is
// currently required for use in the HandleScopeImplementer. Any other class
// should just use a std::vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_usize_ptr {
    pub base: DetachableVectorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_Tagged_Context {
    pub base: DetachableVectorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector_Tagged_NativeContext {
    pub base: DetachableVectorBase,
}

impl DetachableVector_usize_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: DetachableVectorBase::new() } }
}

impl DetachableVector_Tagged_Context {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: DetachableVectorBase::new() } }
}

impl DetachableVector_Tagged_NativeContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: DetachableVectorBase::new() } }
}

impl DetachableVector_usize_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = Self::data(this);
        if !p_1.is_null() {
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }
}

impl DetachableVector_Tagged_Context {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = Self::data(this);
        if !p_1.is_null() {
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }
}

impl DetachableVector_Tagged_NativeContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = Self::data(this);
        if !p_1.is_null() {
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }
}

impl DetachableVector_usize_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *const *mut usize) {
        if (*this).base.size_ == (*this).base.capacity_ {
            let new_capacity: usize =
                (*DetachableVectorBase_kMinimumCapacity.p()).max(2usize.wrapping_mul((*this).base.capacity_));
            Self::Resize(this, new_capacity);
        }
        *Self::data(this).add((*this).base.size_) = *value;
        (*this).base.size_ = (*this).base.size_.wrapping_add(1);
    }
}

impl DetachableVector_Tagged_Context {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *const Tagged_Context) {
        if (*this).base.size_ == (*this).base.capacity_ {
            let new_capacity: usize =
                (*DetachableVectorBase_kMinimumCapacity.p()).max(2usize.wrapping_mul((*this).base.capacity_));
            Self::Resize(this, new_capacity);
        }
        *Self::data(this).add((*this).base.size_) = *value;
        (*this).base.size_ = (*this).base.size_.wrapping_add(1);
    }
}

impl DetachableVector_Tagged_NativeContext {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *const Tagged_NativeContext) {
        if (*this).base.size_ == (*this).base.capacity_ {
            let new_capacity: usize =
                (*DetachableVectorBase_kMinimumCapacity.p()).max(2usize.wrapping_mul((*this).base.capacity_));
            Self::Resize(this, new_capacity);
        }
        *Self::data(this).add((*this).base.size_) = *value;
        (*this).base.size_ = (*this).base.size_.wrapping_add(1);
    }
}

impl DetachableVector_usize_ptr {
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
}

impl DetachableVector_Tagged_Context {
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
}

impl DetachableVector_Tagged_NativeContext {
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
}

impl DetachableVector_usize_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, i: usize) -> *mut *mut usize { Self::data(this).add(i) }
}

impl DetachableVector_Tagged_Context {
    #[inline]
    pub unsafe fn at(this: *const Self, i: usize) -> *mut Tagged_Context { Self::data(this).add(i) }
}

impl DetachableVector_Tagged_NativeContext {
    #[inline]
    pub unsafe fn at(this: *const Self, i: usize) -> *mut Tagged_NativeContext { Self::data(this).add(i) }
}

impl DetachableVector_usize_ptr {
    #[inline]
    pub unsafe fn back(this: *const Self) -> *mut *mut usize { Self::at(this, (*this).base.size_.wrapping_sub(1)) }
}

impl DetachableVector_Tagged_Context {
    #[inline]
    pub unsafe fn back(this: *const Self) -> *mut Tagged_Context { Self::at(this, (*this).base.size_.wrapping_sub(1)) }
}

impl DetachableVector_Tagged_NativeContext {
    #[inline]
    pub unsafe fn back(this: *const Self) -> *mut Tagged_NativeContext {
        Self::at(this, (*this).base.size_.wrapping_sub(1))
    }
}

impl DetachableVector_Tagged_Context {
    #[inline]
    pub unsafe fn front(this: *const Self) -> *mut Tagged_Context { Self::at(this, 0) }
}

impl DetachableVector_Tagged_NativeContext {
    #[inline]
    pub unsafe fn front(this: *const Self) -> *mut Tagged_NativeContext { Self::at(this, 0) }
}

impl DetachableVector_Tagged_Context {
    #[inline]
    pub unsafe fn shrink_to_fit(this: *mut Self) {
        let new_capacity: usize = (*this).base.size_.max(*DetachableVectorBase_kMinimumCapacity.p());
        if new_capacity < (*this).base.capacity_ / 2 {
            Self::Resize(this, new_capacity);
        }
    }
}

impl DetachableVector_Tagged_NativeContext {
    #[inline]
    pub unsafe fn shrink_to_fit(this: *mut Self) {
        let new_capacity: usize = (*this).base.size_.max(*DetachableVectorBase_kMinimumCapacity.p());
        if new_capacity < (*this).base.capacity_ / 2 {
            Self::Resize(this, new_capacity);
        }
    }
}

impl DetachableVector_usize_ptr {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut *mut usize { (*this).base.data_ as *mut *mut usize }
}

impl DetachableVector_Tagged_Context {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut Tagged_Context { (*this).base.data_ as *mut Tagged_Context }
}

impl DetachableVector_Tagged_NativeContext {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut Tagged_NativeContext {
        (*this).base.data_ as *mut Tagged_NativeContext
    }
}

impl DetachableVector_usize_ptr {
    #[inline]
    pub unsafe fn Resize(this: *mut Self, new_capacity: usize) {
        let new_data_ = rt::operator_new(rt::array_size::<*mut usize>(new_capacity, 0)) as *mut *mut usize;
        copy_usize_ptr_ptr_usize_ptr_ptr(Self::data(this), Self::data(this).add((*this).base.size_), new_data_);
        let p_2 = Self::data(this);
        if !p_2.is_null() {
            rt::operator_delete(p_2 as *mut rt::c_void);
        }
        (*this).base.data_ = new_data_ as *mut rt::c_void;
        (*this).base.capacity_ = new_capacity;
    }
}

impl DetachableVector_Tagged_Context {
    #[inline]
    pub unsafe fn Resize(this: *mut Self, new_capacity: usize) {
        let new_data_: *mut Tagged_Context =
            rt::operator_new(rt::array_size::<Tagged_Context>(new_capacity, 0)) as *mut Tagged_Context;
        rt::construct_array(new_data_, new_capacity, |e_2| *e_2 = Tagged_Context::new());
        copy_8342(Self::data(this), Self::data(this).add((*this).base.size_), new_data_);
        let p_3 = Self::data(this);
        if !p_3.is_null() {
            rt::operator_delete(p_3 as *mut rt::c_void);
        }
        (*this).base.data_ = new_data_ as *mut rt::c_void;
        (*this).base.capacity_ = new_capacity;
    }
}

impl DetachableVector_Tagged_NativeContext {
    #[inline]
    pub unsafe fn Resize(this: *mut Self, new_capacity: usize) {
        let new_data_: *mut Tagged_NativeContext =
            rt::operator_new(rt::array_size::<Tagged_NativeContext>(new_capacity, 0)) as *mut Tagged_NativeContext;
        rt::construct_array(new_data_, new_capacity, |e_2| *e_2 = Tagged_NativeContext::new());
        copy_1b9c(Self::data(this), Self::data(this).add((*this).base.size_), new_data_);
        let p_3 = Self::data(this);
        if !p_3.is_null() {
            rt::operator_delete(p_3 as *mut rt::c_void);
        }
        (*this).base.data_ = new_data_ as *mut rt::c_void;
        (*this).base.capacity_ = new_capacity;
    }
}
