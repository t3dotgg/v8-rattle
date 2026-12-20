// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/detachable-vector.cc, src/utils/detachable-vector.h

use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_8e2cf;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use rt::offset_of;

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

    /// Clear our reference to the backing store. Does not delete it!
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

impl<T: Copy> rt::Destroy for DetachableVector<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DetachableVector<T>) { DetachableVector::<T>::dtor(this) }
}

pub type DetachableVector_Tagged_Context = DetachableVector<internal_Tagged_c3d49<Context, Tagged_HeapObject>>;

pub type DetachableVector_Tagged_NativeContext =
    DetachableVector<internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>>;

impl<T: Copy> DetachableVector<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: DetachableVectorBase::new(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = Self::data(this);
        if !p_1.is_null() {
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn internal_push_back_T_90881(this: *mut Self, value: *const T) {
        if (*this).base.size_ == (*this).base.capacity_ {
            let new_capacity =
                (*DetachableVectorBase_kMinimumCapacity.p()).max(2usize.wrapping_mul((*this).base.capacity_));
            Self::internal_Resize_usize_1e881(this, new_capacity);
        }
        *Self::data(this).add((*this).base.size_) = *value;
        (*this).base.size_ = (*this).base.size_.wrapping_add(1);
    }

    /// Free the backing store and clear our reference to it.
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
    pub unsafe fn at(this: *const Self, i: usize) -> *mut T { Self::data(this).add(i) }

    #[inline]
    pub unsafe fn back(this: *const Self) -> *mut T { Self::at(this, (*this).base.size_.wrapping_sub(1)) }

    #[inline]
    pub unsafe fn front(this: *const Self) -> *mut T { Self::at(this, 0) }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut T { (*this).base.data_ as *mut T }

    #[inline]
    pub unsafe fn internal_Resize_usize_1e881(this: *mut Self, new_capacity: usize) {
        let new_data_ = rt::operator_new(rt::array_size::<T>(new_capacity, 0)) as *mut T;
        __Cr_copy_T_T_T_128_8e2cf::<T>(Self::data(this), Self::data(this).add((*this).base.size_), new_data_);
        let p_2 = Self::data(this);
        if !p_2.is_null() {
            rt::operator_delete(p_2 as *mut rt::c_void);
        }
        (*this).base.data_ = new_data_ as *mut rt::c_void;
        (*this).base.capacity_ = new_capacity;
    }
}

impl<T: Copy> DetachableVector<internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    #[inline]
    pub unsafe fn internal_push_back_T_a034f(
        this: *mut Self,
        value: *const internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) {
        if (*this).base.size_ == (*this).base.capacity_ {
            let new_capacity =
                (*DetachableVectorBase_kMinimumCapacity.p()).max(2usize.wrapping_mul((*this).base.capacity_));
            Self::internal_Resize_usize_b4435(this, new_capacity);
        }
        *Self::data(this).add((*this).base.size_) = *value;
        (*this).base.size_ = (*this).base.size_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn internal_shrink_to_fit_d46e5(this: *mut Self) {
        let new_capacity = (*this).base.size_.max(*DetachableVectorBase_kMinimumCapacity.p());
        if new_capacity < (*this).base.capacity_ / 2 {
            Self::internal_Resize_usize_b4435(this, new_capacity);
        }
    }

    #[inline]
    pub unsafe fn internal_Resize_usize_b4435(this: *mut Self, new_capacity: usize) {
        let new_data_ = rt::operator_new(rt::array_size::<internal_Tagged_c3d49<T, Tagged_HeapObject>>(new_capacity, 0))
            as *mut internal_Tagged_c3d49<T, Tagged_HeapObject>;
        rt::construct_array(new_data_, new_capacity, |e_2| *e_2 = internal_Tagged_c3d49::<T, Tagged_HeapObject>::new());
        __Cr_copy_T_T_T_128_8e2cf::<internal_Tagged_c3d49<T, Tagged_HeapObject>>(
            Self::data(this),
            Self::data(this).add((*this).base.size_),
            new_data_,
        );
        let p_3 = Self::data(this);
        if !p_3.is_null() {
            rt::operator_delete(p_3 as *mut rt::c_void);
        }
        (*this).base.data_ = new_data_ as *mut rt::c_void;
        (*this).base.capacity_ = new_capacity;
    }
}
