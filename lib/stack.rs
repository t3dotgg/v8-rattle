// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/stack

use std::marker::PhantomData;
use crate::include::v8_maybe::Dtor;
use crate::lib::deque::deque;
use crate::lib::iterator::PushBack;
use crate::lib::memory::{__allocator_destructor, allocator, unique_ptr_2};
use crate::lib::split_buffer::{SplitBufferAllocator, SplitBufferConstructTransaction};
use crate::lib::utility::pair;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::PrefilterInfo;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::lib::deque::DequeRecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::lib::split_buffer::SplitBufferRecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::objects::module::{InState2, ModuleStatus};
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::Tagged;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{ZoneDeque, ZoneDequeSourceTextModule};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack<_Tp, _Container> {
    pub c: _Container,
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy, _Container: Copy> stack<_Tp, _Container> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self)
    where
        _Container: Dtor<(), (), (), N, M, 0>,
    {
        <_Container as Dtor<(), (), (), N, M, 0>>::dtor(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn with_move(__c: *mut _Container) -> Self
    where
        _Container: NewMove,
    {
        Self { c: <_Container as NewMove>::new_move(__c), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn top_mut<const N: usize>(this: *mut Self) -> *mut _Tp
    where
        _Container: Back<_Tp, N>,
    {
        <_Container as Back<_Tp, N>>::back(&raw mut (*this).c)
    }

    #[inline]
    pub unsafe fn push_move<T: Copy, const N: usize>(this: *mut Self, __v: T)
    where
        _Container: PushBack<T, N>,
    {
        <_Container as PushBack<T, N>>::push_back(&raw mut (*this).c, __v);
    }
}

#[cfg(feature = "unittests")]
pub type StackBool = stack<WalkState<bool>, deque<WalkState<bool>>>;

#[cfg(feature = "unittests")]
pub type StackI32 = stack<WalkState<i32>, deque<WalkState<i32>>>;

#[cfg(feature = "unittests")]
pub type StackFrag = stack<WalkState<Frag>, deque<WalkState<Frag>>>;

#[cfg(feature = "unittests")]
pub type StackPrefilterInfo = stack<WalkState<*mut PrefilterInfo>, deque<WalkState<*mut PrefilterInfo>>>;

#[cfg(feature = "unittests")]
pub type StackRegexp = stack<WalkState<*mut Regexp>, deque<WalkState<*mut Regexp>>>;

#[cfg(feature = "v8")]
pub type StackString = stack<pair<Tagged<String>, i32>, deque<pair<Tagged<String>, i32>>>;

#[cfg(feature = "v8")]
pub type StackSourceTextModule = stack<
    Handle<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
    ZoneDequeSourceTextModule,
>;

impl<_Tp: Copy> stack<_Tp, deque<_Tp>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque::empty(&raw const (*this).c) }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_copy<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        deque::push_back_copy::<N>(&raw mut (*this).c, __v);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        deque::push_back_move::<N>(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn pop<const N: usize>(this: *mut Self) { deque::pop_back::<N>(&raw mut (*this).c); }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> stack<_Tp, ZoneDeque<_Tp>> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        DequeRecyclingZoneAllocator::empty(&raw const (*this).c as *const DequeRecyclingZoneAllocator<_Tp>)
    }

    #[inline]
    pub unsafe fn size_2(this: *const Self) -> usize {
        DequeRecyclingZoneAllocator::size(&raw const (*this).c as *const DequeRecyclingZoneAllocator<_Tp>)
    }

    #[inline]
    pub unsafe fn top_mut_2<const N: usize>(this: *mut Self) -> *mut _Tp {
        DequeRecyclingZoneAllocator::back::<N>(&raw mut (*this).c as *mut DequeRecyclingZoneAllocator<_Tp>)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn push_copy<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        DequeRecyclingZoneAllocator::push_back_copy::<N>(
            &raw mut (*this).c as *mut DequeRecyclingZoneAllocator<_Tp>,
            __v,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn push<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        DequeRecyclingZoneAllocator::push_back::<N>(&raw mut (*this).c as *mut DequeRecyclingZoneAllocator<_Tp>, __v);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn push_move_2<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        DequeRecyclingZoneAllocator::push_back_2::<N>(&raw mut (*this).c as *mut DequeRecyclingZoneAllocator<_Tp>, __v);
    }

    #[inline]
    pub unsafe fn pop<const N: usize>(this: *mut Self) {
        DequeRecyclingZoneAllocator::pop_back::<N>(&raw mut (*this).c as *mut DequeRecyclingZoneAllocator<_Tp>);
    }
}

impl<_Container: Copy> stack<i32, _Container> {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize
    where
        _Container: Size,
    {
        <_Container as Size>::size(&raw const (*this).c)
    }
}

pub trait NewMove: Sized {
    unsafe fn new_move(other: *mut Self) -> Self;
}

pub trait Back<T, const N: usize>: Sized {
    unsafe fn back(this: *mut Self) -> *mut T;
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/stack.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
