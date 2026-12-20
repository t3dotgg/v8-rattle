// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/detachable-vector.cc, src/utils/detachable-vector.h

use crate::lib::algorithm::copy;
use crate::src::objects::tagged::Tagged;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorBase {
    pub data: *mut rt::c_void,
    pub capacity: usize,
    pub size: usize,
}

impl DetachableVectorBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { data: std::ptr::null_mut::<rt::c_void>(), capacity: 0, size: 0 } }

    /// Clear our reference to the backing store. Does not delete it!
    #[inline]
    pub unsafe fn detach(this: *mut Self) {
        (*this).data = std::ptr::null_mut::<rt::c_void>();
        (*this).capacity = 0;
        (*this).size = 0;
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) { (*this).size = (*this).size.wrapping_sub(1); }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).capacity }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size == 0 }
}

/// This class wraps an array and provides a few of the common member
/// functions for accessing the data. Two extra methods are also provided: free()
/// and detach(), which allow for manual control of the backing store. This is
/// currently required for use in the HandleScopeImplementer. Any other class
/// should just use a std::vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVector<T> {
    pub base: DetachableVectorBase,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> DetachableVector<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: DetachableVectorBase::new(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let p = Self::data(this);
        if !p.is_null() {
            rt::operator_delete(p as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *const T)
    where
        Self: Resize,
    {
        if (*this).base.size == (*this).base.capacity {
            let new_capacity = (*MINIMUM_CAPACITY.p()).max(2usize.wrapping_mul((*this).base.capacity));
            <Self as Resize>::resize(this, new_capacity);
        }
        *Self::data(this).add((*this).base.size) = *value;
        (*this).base.size = (*this).base.size.wrapping_add(1);
    }

    /// Free the backing store and clear our reference to it.
    #[inline]
    pub unsafe fn free(this: *mut Self) {
        let p = Self::data(this);
        if !p.is_null() {
            rt::operator_delete(p as *mut rt::c_void);
        }
        (*this).base.data = std::ptr::null_mut::<rt::c_void>();
        (*this).base.capacity = 0;
        (*this).base.size = 0;
    }

    #[inline]
    pub unsafe fn at(this: *const Self, i: usize) -> *mut T { Self::data(this).add(i) }

    #[inline]
    pub unsafe fn back(this: *const Self) -> *mut T { Self::at(this, (*this).base.size.wrapping_sub(1)) }

    #[inline]
    pub unsafe fn front(this: *const Self) -> *mut T { Self::at(this, 0) }

    #[inline]
    pub unsafe fn shrink_to_fit(this: *mut Self)
    where
        Self: Resize,
    {
        let new_capacity = (*this).base.size.max(*MINIMUM_CAPACITY.p());
        if new_capacity < (*this).base.capacity / 2 {
            <Self as Resize>::resize(this, new_capacity);
        }
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut T { (*this).base.data as *mut T }

    #[inline]
    pub unsafe fn resize(this: *mut Self, new_capacity: usize) {
        let new_data_ = rt::operator_new(rt::array_size::<T>(new_capacity, 0)) as *mut T;
        copy::<*mut T, *mut T, *mut T>(Self::data(this), Self::data(this).add((*this).base.size), new_data_);
        let p = Self::data(this);
        if !p.is_null() {
            rt::operator_delete(p as *mut rt::c_void);
        }
        (*this).base.data = new_data_ as *mut rt::c_void;
        (*this).base.capacity = new_capacity;
    }
}

impl<T: Copy> DetachableVector<Tagged<T>> {
    #[inline]
    pub unsafe fn resize_2(this: *mut Self, new_capacity: usize) {
        let new_data_ = rt::operator_new(rt::array_size::<Tagged<T>>(new_capacity, 0)) as *mut Tagged<T>;
        rt::construct_array(new_data_, new_capacity, |e_2| *e_2 = <Tagged<T>>::new());
        copy::<*mut Tagged<T>, *mut Tagged<T>, *mut Tagged<T>>(
            Self::data(this),
            Self::data(this).add((*this).base.size),
            new_data_,
        );
        let p = Self::data(this);
        if !p.is_null() {
            rt::operator_delete(p as *mut rt::c_void);
        }
        (*this).base.data = new_data_ as *mut rt::c_void;
        (*this).base.capacity = new_capacity;
    }
}

impl<T: Copy> rt::Destroy for DetachableVector<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DetachableVector<T>) { DetachableVector::<T>::destroy(this) }
}

pub trait Resize: Sized {
    unsafe fn resize(this: *mut Self, new_capacity: usize);
}

impl Resize for DetachableVector<i32> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_capacity: usize) { DetachableVector::<i32>::resize(this, new_capacity) }
}

impl Resize for DetachableVector<*mut usize> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_capacity: usize) {
        DetachableVector::<*mut usize>::resize(this, new_capacity)
    }
}

impl Resize for DetachableVector<usize> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_capacity: usize) { DetachableVector::<usize>::resize(this, new_capacity) }
}

impl<T: Copy> Resize for DetachableVector<Tagged<T>> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_capacity: usize) {
        DetachableVector::<Tagged<T>>::resize_2(this, new_capacity)
    }
}

pub static MINIMUM_CAPACITY: rt::Const<usize> = rt::Const::new(8);

pub static DATA_OFFSET: rt::Const<usize> = rt::Const::new(offset_of!(DetachableVectorBase, data));

pub static CAPACITY_OFFSET: rt::Const<usize> = rt::Const::new(offset_of!(DetachableVectorBase, capacity));

pub static SIZE_OFFSET: rt::Const<usize> = rt::Const::new(offset_of!(DetachableVectorBase, size));
