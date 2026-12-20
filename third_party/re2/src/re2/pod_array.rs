// Copyright 2018 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/pod_array.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_5c72d, unique_ptr_u8_array_Deleter};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray<T> {
    pub ptr_: __Cr_unique_ptr_5c72d<PODArray_Deleter<T>, T>,
}

impl<T: Copy> rt::Destroy for PODArray<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PODArray<T>) { PODArray::<T>::dtor(this) }
}

impl<T: Copy> PODArray<T> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr_unique_ptr_5c72d::<PODArray_Deleter<T>, T>::op_assign(&raw mut (*this).ptr_, &raw mut (*p1).ptr_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_5c72d::<PODArray_Deleter<T>, T>::__Cr_dtor_46ae5(&raw mut (*this).ptr_);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { ptr_: __Cr_unique_ptr_5c72d::<PODArray_Deleter<T>, T>::__Cr_new_435_15299() } }

    #[inline]
    pub unsafe fn re2_new_i32_9ff9b(len: i32) -> Self {
        Self {
            ptr_: __Cr_unique_ptr_5c72d::<PODArray_Deleter<T>, T>::new_Deleter_ref(
                allocator::<T>::__Cr_allocate_usize_4c8a3(&mut rt::zeroed::<allocator<T>>(), len as usize),
                PODArray_Deleter::<T>::new_i32(len),
            ),
        }
    }

    #[inline]
    pub unsafe fn data(self) -> *mut T { self.ptr_.__Cr_get_const_d80cf() }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        (*__Cr_unique_ptr_5c72d::<PODArray_Deleter<T>, T>::get_deleter_const(&raw const (*this).ptr_)).len_
    }

    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> *mut T { self.ptr_.__Cr_op_index_usize_const_5084d(pos as usize) }
}

impl PODArray<u8> {
    #[inline]
    pub unsafe fn re2_new_i32_0cfef(len: i32) -> Self {
        Self {
            ptr_: unique_ptr_u8_array_Deleter::new_Deleter_ref(
                allocator::<u8>::__Cr_allocate_usize_7a77b(&mut rt::zeroed!(allocator<u8>), len as usize),
                PODArray_Deleter::<u8>::new_i32(len),
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_Deleter<T> {
    pub len_: i32,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> PODArray_Deleter<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { len_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self { Self { len_: len, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn call(self, ptr: *mut T) {
        allocator::<T>::__Cr_deallocate_T_usize_9d1a1(&mut rt::zeroed::<allocator<T>>(), ptr, self.len_ as usize);
    }
}
