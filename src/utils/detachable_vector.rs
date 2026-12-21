// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/detachable-vector.cc, src/utils/detachable-vector.h

use std::marker::PhantomData;
use crate::lib::algorithm::copy;
use crate::src::objects::tagged::Tagged;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DetachableVectorBase {
    pub data: Ptr<rt::c_void>,
    pub capacity: usize,
    pub size: usize,
}

impl DetachableVectorBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { data: Ptr::null(), capacity: 0, size: 0 } }

    /// Clear our reference to the backing store. Does not delete it!
    #[inline]
    pub unsafe fn detach(&self) {
        self.m().data = Ptr::null();
        self.m().capacity = 0;
        self.m().size = 0;
    }

    #[inline]
    pub unsafe fn pop_back(&self) { self.m().size = self.size.wrapping_sub(1); }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { self.capacity }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size == 0 }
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
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] DetachableVector<T>, base: DetachableVectorBase);

impl<T: Copy> DetachableVector<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: DetachableVectorBase::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn destroy(&self) {
        let p = self.data();
        if !p.is_null() {
            rt::operator_delete_array(p.cast::<rt::c_void>());
        }
    }

    #[inline]
    pub unsafe fn push_back(&self, value: Ptr<T>)
    where
        Self: Resize,
    {
        if self.size == self.capacity {
            let new_capacity = (*MINIMUM_CAPACITY.p()).max(2usize.wrapping_mul(self.capacity));
            <Self as Resize>::resize(self, new_capacity);
        }
        *self.data().add(self.size).m() = *value;
        self.m().size = self.size.wrapping_add(1);
    }

    /// Free the backing store and clear our reference to it.
    #[inline]
    pub unsafe fn free(&self) {
        let p = self.data();
        if !p.is_null() {
            rt::operator_delete_array(p.cast::<rt::c_void>());
        }
        self.m().data = Ptr::null();
        self.m().capacity = 0;
        self.m().size = 0;
    }

    #[inline]
    // DCHECK_LT(i, size);
    pub unsafe fn at(&self, i: usize) -> Ptr<T> { self.data().add(i) }

    #[inline]
    pub unsafe fn back(&self) -> Ptr<T> { self.at(self.size.wrapping_sub(1)) }

    #[inline]
    pub unsafe fn front(&self) -> Ptr<T> { self.at(0) }

    #[inline]
    pub unsafe fn shrink_to_fit(&self)
    where
        Self: Resize,
    {
        let new_capacity = self.size.max(*MINIMUM_CAPACITY.p());
        if new_capacity < self.capacity / 2 {
            <Self as Resize>::resize(self, new_capacity);
        }
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<T> { self.data.cast() }

    #[inline]
    pub unsafe fn resize(&self, new_capacity: usize) {
        // DCHECK_LE(size, new_capacity);
        let new_data_ = rt::operator_new_array(rt::array_size::<T>(new_capacity, 0)).cast::<T>();
        copy::<_, _, T>(self.data(), self.data().add(self.size), new_data_);
        let p = self.data();
        if !p.is_null() {
            rt::operator_delete_array(p.cast::<rt::c_void>());
        }
        self.m().data = new_data_.cast();
        self.m().capacity = new_capacity;
    }
}

impl<T: Copy> DetachableVector<Tagged<T>> {
    #[inline]
    pub unsafe fn resize_2(&self, new_capacity: usize) {
        // DCHECK_LE(size, new_capacity);
        let new_data_ = rt::operator_new_array(rt::array_size::<Tagged<T>>(new_capacity, 0)).cast::<Tagged<T>>();
        rt::construct_array(new_data_, new_capacity, |e_2| *e_2.m() = <Tagged<T>>::new());
        copy::<_, _, Tagged<T>>(self.data(), self.data().add(self.size), new_data_);
        let p = self.data();
        if !p.is_null() {
            rt::operator_delete_array(p.cast::<rt::c_void>());
        }
        self.m().data = new_data_.cast();
        self.m().capacity = new_capacity;
    }
}

impl<T: Copy> rt::Destroy for DetachableVector<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DetachableVector<T>) { DetachableVector::<T>::destroy(&*this) }
}

pub trait Resize: Sized {
    unsafe fn resize(&self, new_capacity: usize);
}

rt::forward!(DetachableVector<i32> as Resize: resize(&self, new_capacity: usize) = Self::resize);
rt::forward!(DetachableVector<Ptr<usize>> as Resize: resize(&self, new_capacity: usize) = Self::resize);
rt::forward!(DetachableVector<usize> as Resize: resize(&self, new_capacity: usize) = Self::resize);

impl<T: Copy> Resize for DetachableVector<Tagged<T>> {
    #[inline(always)]
    unsafe fn resize(&self, new_capacity: usize) { DetachableVector::<Tagged<T>>::resize_2(self, new_capacity) }
}

pub static MINIMUM_CAPACITY: rt::Const<usize> = rt::Const::new(8);

pub static DATA_OFFSET: rt::Const<usize> = rt::Const::new(offset_of!(DetachableVectorBase, data));

pub static CAPACITY_OFFSET: rt::Const<usize> = rt::Const::new(offset_of!(DetachableVectorBase, capacity));

pub static SIZE_OFFSET: rt::Const<usize> = rt::Const::new(offset_of!(DetachableVectorBase, size));
