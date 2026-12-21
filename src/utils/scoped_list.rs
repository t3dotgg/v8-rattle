// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/scoped-list.h

use std::marker::PhantomData;
use crate::lib::memory::{ConstructAt, allocator};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::ast::ast::{Expression, VariableProxy};
use crate::src::base::vector::Vector;
use rt::{Place as _, Ptr, Text as _};

/// ScopedList is a scope-lifetime list with a std::vector backing that can be
/// reused between ScopedLists. Note that a ScopedList in an outer scope cannot
/// add any entries if there is a ScopedList with the same backing in an inner
/// scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedList<T, TBacking = Ptr<rt::c_void>> {
    pub buffer: Ptr<vector<TBacking, allocator<TBacking>>>,
    pub start: usize,
    pub end: usize,
    pub _of: PhantomData<T>,
}

pub type ScopedListVariableProxy = ScopedList<pair<Ptr<VariableProxy>, i32>, pair<Ptr<VariableProxy>, i32>>;

impl<T: Copy, TBacking: Copy> ScopedList<T, TBacking> {
    #[inline]
    pub unsafe fn new(buffer: Ptr<vector<TBacking, allocator<TBacking>>>) -> Self {
        Self { buffer, start: buffer.size(), end: buffer.size(), _of: PhantomData }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        VectorConstructTransaction<TBacking, allocator<TBacking>, vector<TBacking, allocator<TBacking>>>: rt::Destroy,
        SplitBufferConstructTransaction<TBacking, allocator<TBacking>, __split_buffer<TBacking>>: rt::Destroy,
        __split_buffer<TBacking>: rt::Destroy,
        Ptr<TBacking>: ConstructAt,
    {
        self.rewind(0);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn rewind(&self, length: i32)
    where
        VectorConstructTransaction<TBacking, allocator<TBacking>, vector<TBacking, allocator<TBacking>>>: rt::Destroy,
        SplitBufferConstructTransaction<TBacking, allocator<TBacking>, __split_buffer<TBacking>>: rt::Destroy,
        __split_buffer<TBacking>: rt::Destroy,
        Ptr<TBacking>: ConstructAt,
    {
        // DCHECK_EQ(buffer.size(), end);
        // DCHECK_LE(0, length);
        // DCHECK_LE(start + length, end);
        self.m().end = self.start.wrapping_add(length as usize);
        self.buffer.resize(self.end);
    }

    #[inline]
    pub unsafe fn merge_into(&self, parent: Ptr<Self>) {
        // DCHECK_EQ(parent->end, start);
        parent.m().end = self.end;
        self.m().start = self.end;
        // DCHECK_EQ(0, length());
    }

    #[inline]
    pub unsafe fn length(&self) -> i32 { self.end.wrapping_sub(self.start) as i32 }
}

impl ScopedList<Ptr<Expression>> {
    #[inline]
    pub unsafe fn at(&self, i: i32) -> Ptr<Ptr<Expression>> {
        let index = self.start.wrapping_add(i as usize);
        // DCHECK_LE(start, index);
        // DCHECK_LT(index, buffer.size());
        self.buffer.index_mut(index).cast()
    }

    #[inline]
    pub unsafe fn add_all(&self, list: Vector<Ptr<Expression>>) {
        // DCHECK_EQ(buffer.size(), end);
        self.buffer.reserve(self.buffer.size().wrapping_add(list.length() as usize));
        let mut i: i32 = 0;
        while i < list.length() {
            self.buffer.push_back_move((*list.at(i as usize)).cast());
            i += 1;
        }
        self.m().end = self.end.wrapping_add(list.length() as usize);
    }
}

impl ScopedListVariableProxy {
    #[inline]
    pub unsafe fn at_mut(&self, i: i32) -> Ptr<pair<Ptr<VariableProxy>, i32>> {
        let index = self.start.wrapping_add(i as usize);
        // DCHECK_LE(start, index);
        // DCHECK_LT(index, buffer.size());
        self.buffer.index_mut(index)
    }

    #[inline]
    pub unsafe fn add(&self, value: pair<Ptr<VariableProxy>, i32>) {
        // DCHECK_EQ(buffer.size(), end);
        self.buffer.push_back_copy(value);
        self.m().end = self.end.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn drop_last(&self) {
        // DCHECK_EQ(buffer.size(), end);
        // DCHECK_GT(end, start);
        self.buffer.pop_back();
        self.m().end = self.end.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<pair<Ptr<VariableProxy>, i32>> { self.buffer.data_mut().add(self.start) }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<pair<Ptr<VariableProxy>, i32>> { self.buffer.data_mut().add(self.end) }
}

impl<T: Copy> ScopedList<Ptr<T>> {
    #[inline]
    pub unsafe fn at_mut(&self, i: i32) -> Ptr<Ptr<T>> {
        let index = self.start.wrapping_add(i as usize);
        // DCHECK_LE(start, index);
        // DCHECK_LT(index, buffer.size());
        self.buffer.index_mut(index).cast()
    }

    #[inline]
    pub unsafe fn to_const_vector(&self) -> Vector<Ptr<T>> {
        let data = self.buffer.data_mut().add(self.start).cast::<Ptr<T>>();
        Vector::with_data(data, self.length() as usize)
    }

    #[inline]
    pub unsafe fn add(&self, value: Ptr<T>) {
        // DCHECK_EQ(buffer.size(), end);
        self.buffer.push_back_move(value.cast());
        self.m().end = self.end.wrapping_add(1);
    }
}

impl<T: Copy> rt::Destroy for ScopedList<Ptr<T>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedList<Ptr<T>>) { <ScopedList<Ptr<T>>>::destroy(&*this) }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/utils/scoped_list.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
