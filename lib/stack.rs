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
use crate::lib::deque::deque;
use crate::lib::memory::{ConstructAtChunkSourceChunk, __allocator_destructor, allocator, unique_ptr_2};
use crate::lib::split_buffer::{SplitBufferAllocator, SplitBufferConstructTransaction};
use crate::lib::utility::pair;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::PrefilterInfo;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::lib::split_buffer::SplitBufferRecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle_2;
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack<_Tp, _Container> {
    pub c: _Container,
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy> stack<_Tp, deque<_Tp>> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(&self) { self.c.destroy::<N, M>(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.c.empty() }

    #[inline]
    pub unsafe fn top_mut<const N: usize>(&self) -> Ptr<_Tp> { self.c.back_mut::<N>() }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_copy<const N: usize>(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<Ptr<_Tp>, allocator<Ptr<_Tp>>, SplitBufferAllocator<Ptr<_Tp>>>: rt::Destroy,
        SplitBufferAllocator<Ptr<_Tp>>: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    {
        self.c.push_back_copy::<N>(__v);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_move<const N: usize>(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<Ptr<_Tp>, allocator<Ptr<_Tp>>, SplitBufferAllocator<Ptr<_Tp>>>: rt::Destroy,
        SplitBufferAllocator<Ptr<_Tp>>: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>,
    {
        self.c.push_back_move::<N>(__v);
    }

    #[inline]
    pub unsafe fn pop<const N: usize>(&self) { self.c.pop_back::<N>(); }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> stack<_Tp, ZoneDeque<_Tp>> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(&self) { self.c.destroy::<N, M>(); }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.c.empty() }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.c.size() }

    #[inline]
    pub unsafe fn top_mut_3(&self) -> Ptr<_Tp> { self.c.back::<128>() }

    #[inline]
    pub unsafe fn top_mut(&self) -> Ptr<_Tp> { self.c.back::<64>() }

    #[inline]
    pub unsafe fn top_mut_2(&self) -> Ptr<_Tp> { self.c.back::<32>() }

    #[inline]
    pub unsafe fn push_copy_2(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<
            Ptr<_Tp>,
            RecyclingZoneAllocator<Ptr<_Tp>>,
            SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    {
        self.c.push_back_copy::<128>(__v);
    }

    #[inline]
    pub unsafe fn push_copy(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<
            Ptr<_Tp>,
            RecyclingZoneAllocator<Ptr<_Tp>>,
            SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    {
        self.c.push_back_copy::<64>(__v);
    }

    #[inline]
    pub unsafe fn push(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<
            Ptr<_Tp>,
            RecyclingZoneAllocator<Ptr<_Tp>>,
            SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>,
    {
        self.c.push_back::<64>(__v);
    }

    #[inline]
    pub unsafe fn push_move(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<
            Ptr<_Tp>,
            RecyclingZoneAllocator<Ptr<_Tp>>,
            SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>,
    {
        self.c.push_back::<32>(__v);
    }

    #[inline]
    pub unsafe fn push_move_2<const N: usize>(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<
            Ptr<_Tp>,
            RecyclingZoneAllocator<Ptr<_Tp>>,
            SplitBufferRecyclingZoneAllocator<Ptr<_Tp>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        self.c.push_back_2::<N>(__v);
    }

    #[inline]
    pub unsafe fn pop<const N: usize>(&self) { self.c.pop_back::<N>(); }
}

#[cfg(feature = "unittests")]
pub type StackBool = stack<WalkState<bool>, deque<WalkState<bool>>>;

#[cfg(feature = "unittests")]
pub type StackI32 = stack<WalkState<i32>, deque<WalkState<i32>>>;

#[cfg(feature = "unittests")]
pub type StackFrag = stack<WalkState<Frag>, deque<WalkState<Frag>>>;

#[cfg(feature = "unittests")]
pub type StackPrefilterInfo = stack<WalkState<Ptr<PrefilterInfo>>, deque<WalkState<Ptr<PrefilterInfo>>>>;

#[cfg(feature = "unittests")]
pub type StackRegexp = stack<WalkState<Ptr<Regexp>>, deque<WalkState<Ptr<Regexp>>>>;

#[cfg(feature = "v8")]
pub type StackString = stack<pair<Tagged<String>, i32>, deque<pair<Tagged<String>, i32>>>;

#[cfg(feature = "v8")]
pub type StackSourceTextModule = stack<
    Handle_2<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
    ZoneDequeSourceTextModule,
>;

impl<_Tp: Copy, _Container: Copy> stack<_Tp, _Container> {
    #[inline]
    pub unsafe fn with_move(__c: Ptr<_Container>) -> Self
    where
        _Container: NewMove,
    {
        Self { c: <_Container as NewMove>::new_move(__c), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> stack<WalkState<T>, deque<WalkState<T>>> {
    #[inline]
    pub unsafe fn push<const N: usize>(&self, __v: Ptr<WalkState<T>>)
    where
        SplitBufferConstructTransaction<
            Ptr<WalkState<T>>,
            allocator<Ptr<WalkState<T>>>,
            SplitBufferAllocator<Ptr<WalkState<T>>>,
        >: rt::Destroy,
        SplitBufferAllocator<Ptr<WalkState<T>>>: rt::Destroy,
        unique_ptr_2<Ptr<WalkState<T>>, __allocator_destructor<allocator<WalkState<T>>>, WalkState<T>>: rt::Destroy,
    {
        self.c.push_back::<N>(__v);
    }
}

pub trait NewMove: Sized {
    unsafe fn new_move(other: Ptr<Self>) -> Self;
}
