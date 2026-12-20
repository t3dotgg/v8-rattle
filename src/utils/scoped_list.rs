// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/scoped-list.h

use std::marker::PhantomData;
use crate::lib::absl::memory::memory::Construct;
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorConstructTransaction, VectorVariableProxy, vector};
use crate::src::ast::ast::{Expression, VariableProxy};
use crate::src::base::vector::ConstVector;

/// ScopedList is a scope-lifetime list with a std::vector backing that can be
/// reused between ScopedLists. Note that a ScopedList in an outer scope cannot
/// add any entries if there is a ScopedList with the same backing in an inner
/// scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedList<T, TBacking = *mut rt::c_void> {
    pub buffer: *mut vector<TBacking, allocator<TBacking>>,
    pub start: usize,
    pub end: usize,
    pub _of: PhantomData<T>,
}

pub type ScopedListVariableProxy = ScopedList<pair<*mut VariableProxy, i32>, pair<*mut VariableProxy, i32>>;

impl<T: Copy, TBacking: Copy> ScopedList<T, TBacking> {
    #[inline]
    pub unsafe fn new(buffer: *mut vector<TBacking, allocator<TBacking>>) -> Self {
        Self { buffer, start: vector::size(buffer), end: vector::size(buffer), _of: PhantomData }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        VectorConstructTransaction<TBacking, allocator<TBacking>, vector<TBacking, allocator<TBacking>>>: rt::Destroy,
        SplitBufferConstructTransaction<TBacking, allocator<TBacking>, __split_buffer<TBacking>>: rt::Destroy,
        __split_buffer<TBacking>: rt::Destroy,
        allocator_traits<allocator<TBacking>>: Construct<allocator<TBacking>, TBacking>,
    {
        Self::rewind(this, 0);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn rewind(this: *mut Self, length: i32)
    where
        VectorConstructTransaction<TBacking, allocator<TBacking>, vector<TBacking, allocator<TBacking>>>: rt::Destroy,
        SplitBufferConstructTransaction<TBacking, allocator<TBacking>, __split_buffer<TBacking>>: rt::Destroy,
        __split_buffer<TBacking>: rt::Destroy,
        allocator_traits<allocator<TBacking>>: Construct<allocator<TBacking>, TBacking>,
    {
        // DCHECK_EQ(buffer.size(), end);
        // DCHECK_LE(0, length);
        // DCHECK_LE(start + length, end);
        (*this).end = (*this).start.wrapping_add(length as usize);
        vector::<TBacking, allocator<TBacking>>::resize((*this).buffer, (*this).end);
    }

    #[inline]
    pub unsafe fn merge_into(this: *mut Self, parent: *mut Self) {
        // DCHECK_EQ(parent->end, start);
        (*parent).end = (*this).end;
        (*this).start = (*this).end;
        // DCHECK_EQ(0, length());
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).end.wrapping_sub((*this).start) as i32 }
}

impl ScopedList<*mut Expression> {
    #[inline]
    pub unsafe fn at(this: *const Self, i: i32) -> *const *mut Expression {
        let index = (*this).start.wrapping_add(i as usize);
        // DCHECK_LE(start, index);
        // DCHECK_LT(index, buffer.size());
        vector::index_mut((*this).buffer, index) as *const *mut Expression
    }

    #[inline]
    pub unsafe fn add_all(this: *mut Self, list: ConstVector<*mut Expression>) {
        // DCHECK_EQ(buffer.size(), end);
        vector::reserve((*this).buffer, vector::size((*this).buffer).wrapping_add(list.length() as usize));
        let mut i: i32 = 0;
        while i < list.length() {
            vector::push_back((*this).buffer, *list.at(i as usize) as *mut rt::c_void);
            i += 1;
        }
        (*this).end = (*this).end.wrapping_add(list.length() as usize);
    }
}

impl ScopedListVariableProxy {
    #[inline]
    pub unsafe fn at_mut(this: *mut Self, i: i32) -> *mut pair<*mut VariableProxy, i32> {
        let index = (*this).start.wrapping_add(i as usize);
        // DCHECK_LE(start, index);
        // DCHECK_LT(index, buffer.size());
        VectorVariableProxy::index_mut((*this).buffer, index)
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, value: pair<*mut VariableProxy, i32>) {
        // DCHECK_EQ(buffer.size(), end);
        VectorVariableProxy::push_back_copy((*this).buffer, value);
        (*this).end = (*this).end.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn drop_last(this: *mut Self) {
        // DCHECK_EQ(buffer.size(), end);
        // DCHECK_GT(end, start);
        VectorVariableProxy::pop_back((*this).buffer);
        (*this).end = (*this).end.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair<*mut VariableProxy, i32> {
        VectorVariableProxy::data_mut((*this).buffer).add((*this).start)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair<*mut VariableProxy, i32> {
        VectorVariableProxy::data_mut((*this).buffer).add((*this).end)
    }
}

impl<T: Copy> ScopedList<*mut T> {
    #[inline]
    pub unsafe fn at_mut(this: *mut Self, i: i32) -> *mut *mut T {
        let index = (*this).start.wrapping_add(i as usize);
        // DCHECK_LE(start, index);
        // DCHECK_LT(index, buffer.size());
        vector::index_mut((*this).buffer, index) as *mut *mut T
    }

    #[inline]
    pub unsafe fn to_const_vector(this: *const Self) -> ConstVector<*mut T> {
        let data = vector::data_mut((*this).buffer).add((*this).start) as *mut *mut T;
        ConstVector::with_data(data, Self::length(this) as usize)
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, value: *mut T) {
        // DCHECK_EQ(buffer.size(), end);
        vector::push_back((*this).buffer, value as *mut rt::c_void);
        (*this).end = (*this).end.wrapping_add(1);
    }
}

impl<T: Copy> rt::Destroy for ScopedList<*mut T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedList<*mut T>) { ScopedList::destroy(this) }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/utils/scoped_list.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
