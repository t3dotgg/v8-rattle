// Copyright 2018 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/pod_array.h

use std::marker::PhantomData;
use crate::lib::memory::{CallWithPtrStr, New_2, UniquePtrArray, allocator};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray<T> {
    pub ptr: UniquePtrArray<PODArrayDeleter<T>, T>,
}

impl<T: Copy> PODArray<T> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        UniquePtrArray::assign_move(&raw mut (*this).ptr, &raw mut (*other).ptr);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrArray::destroy_3(&raw mut (*this).ptr); }

    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: UniquePtrArray::new() } }

    #[inline]
    pub unsafe fn with_len(len: i32) -> Self {
        Self {
            ptr: UniquePtrArray::with_ptr(
                allocator::<T>::allocate(&mut rt::zeroed::<allocator<T>>(), len as usize),
                PODArrayDeleter::<T>::with_len(len),
            ),
        }
    }

    #[inline]
    pub unsafe fn data(self) -> *mut T { self.ptr.get() }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*UniquePtrArray::get_deleter(&raw const (*this).ptr)).len }

    #[inline]
    pub unsafe fn index(self, pos: i32) -> *mut T { self.ptr.index_2(pos as usize) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArrayDeleter<T> {
    pub len: i32,
    pub _of: PhantomData<T>,
}

impl<T: Copy> PODArrayDeleter<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { len: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn with_len(len: i32) -> Self { Self { len, _of: PhantomData } }

    #[inline]
    pub unsafe fn call(self, ptr: *mut T) {
        allocator::deallocate(&mut rt::zeroed::<allocator<T>>(), ptr, self.len as usize);
    }
}

impl<T: Copy> rt::Destroy for PODArray<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PODArray<T>) { PODArray::destroy(this) }
}

impl<T: Copy> New_2 for PODArrayDeleter<T> {
    #[inline(always)]
    unsafe fn new() -> Self { PODArrayDeleter::<T>::new() }
}

impl<T: Copy> CallWithPtrStr<T> for PODArrayDeleter<T> {
    #[inline(always)]
    unsafe fn call(this: Self, ptr: *mut T) { PODArrayDeleter::<T>::call(this, ptr) }
}
