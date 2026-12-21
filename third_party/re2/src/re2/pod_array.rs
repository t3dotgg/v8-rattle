// Copyright 2018 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/pod_array.h

use std::marker::PhantomData;
use crate::lib::memory::{New_2, UniquePtrArrayArray, allocator};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray<T> {
    pub ptr: UniquePtrArrayArray<PODArrayDeleter<T>, T>,
}

impl<T: Copy> PODArray<T> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.ptr.assign_move(other.ptr.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.ptr.destroy_2(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: UniquePtrArrayArray::new() } }

    #[inline]
    pub unsafe fn with_len(len: i32) -> Self {
        Self {
            ptr: UniquePtrArrayArray::with_ptr(
                Ptr::to(&mut rt::zeroed::<allocator<T>>()).allocate(len as usize),
                PODArrayDeleter::<T>::with_len(len),
            ),
        }
    }

    #[inline]
    pub unsafe fn data(self) -> Ptr<T> { self.ptr.get() }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.ptr.get_deleter().len }

    #[inline]
    pub unsafe fn index(self, pos: i32) -> Ptr<T> { self.ptr.index_2(pos as usize) }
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
    pub unsafe fn call(self, ptr: Ptr<T>) {
        Ptr::to(&mut rt::zeroed::<allocator<T>>()).deallocate(ptr, self.len as usize);
    }
}

impl<T: Copy> rt::Destroy for PODArray<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PODArray<T>) { PODArray::<T>::destroy(&*this) }
}

impl<T: Copy> New_2 for PODArrayDeleter<T> {
    #[inline(always)]
    unsafe fn new() -> Self { PODArrayDeleter::<T>::new() }
}
