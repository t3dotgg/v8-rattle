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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_local_handle::Size;
use crate::lib::deque::deque;
use crate::lib::memory::{__allocator_destructor, allocator, unique_ptr_2};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, SplitBufferPtrAllocator};
use crate::lib::string::basic_string;
use crate::src::base::small_vector::{Back, PushBack, SmallVector};
use crate::src::handles::handles::Handle;
use crate::src::zone::zone_containers::NewMove;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncContext;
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
use crate::lib::split_buffer::SplitBufferPtrRecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::lib::utility::PairStringTagged;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins_console::FormatterState;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::RpoNumber;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::LoopStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_graph_builder::{ExceptionHandler, IteratorsStates};
#[cfg(feature = "v8")]
use crate::src::compiler::control_equivalence::DFSStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::EffectGraphReducerNodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::graph_reducer::GraphReducerNodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_lowering::RepresentationSelectorNodeState;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::HandlerTableEntry;
#[cfg(feature = "v8")]
use crate::src::objects::module::ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneDeque;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::json::State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack<_Tp, _Container> {
    pub c: _Container,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "v8")]
pub type StackFormatterState = stack<FormatterState, deque<FormatterState>>;

impl<_Tp: Copy, _Container: Copy> stack<_Tp, _Container> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self)
    where
        _Container: Destroy<(), (), (), N, M, 0>,
    {
        <_Container as Destroy<(), (), (), N, M, 0>>::destroy(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn with_c(__c: *mut _Container) -> Self
    where
        _Container: NewMove,
    {
        Self { c: <_Container as NewMove>::new_move(__c), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn top<const N: usize>(this: *mut Self) -> *mut _Tp
    where
        _Container: Back<_Tp, N>,
    {
        <_Container as Back<_Tp, N>>::back(&raw mut (*this).c)
    }

    #[inline]
    pub unsafe fn push_move_move_2<T: Copy, const N: usize>(this: *mut Self, __v: T)
    where
        _Container: PushBack<T, N>,
    {
        <_Container as PushBack<T, N>>::push_back(&raw mut (*this).c, __v);
    }
}

pub type StackI32Deque = stack<i32, deque<i32>>;

pub type StackI32SmallVector = stack<i32, SmallVector<i32, 2>>;

#[cfg(feature = "v8")]
pub type StackI32ZoneDeque = stack<i32, ZoneDeque<i32>>;

pub type StackIsize = stack<isize, deque<isize>>;

#[cfg(feature = "unittests")]
pub type StackBool = stack<WalkState<bool>, deque<WalkState<bool>>>;

#[cfg(feature = "unittests")]
pub type StackI32WalkStateDeque = stack<WalkState<i32>, deque<WalkState<i32>>>;

#[cfg(feature = "unittests")]
pub type StackFrag = stack<WalkState<Frag>, deque<WalkState<Frag>>>;

#[cfg(feature = "unittests")]
pub type StackPrefilterInfo = stack<WalkState<*mut PrefilterInfo>, deque<WalkState<*mut PrefilterInfo>>>;

#[cfg(feature = "unittests")]
pub type StackRegexp = stack<WalkState<*mut Regexp>, deque<WalkState<*mut Regexp>>>;

#[cfg(feature = "v8")]
pub type StackString = stack<PairStringTagged, deque<PairStringTagged>>;

pub type StackString_2 = stack<basic_string<i8>, deque<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type StackUsize = stack<usize, ZoneDeque<usize>>;

#[cfg(feature = "shell")]
pub type StackAsyncContext = stack<AsyncContext, deque<AsyncContext>>;

#[cfg(feature = "v8")]
pub type StackSourceTextModule = stack<
    Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>,
    ZoneDeque<Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>>,
>;

#[cfg(feature = "v8")]
pub type StackLoopStackEntry = stack<LoopStackEntry, ZoneDeque<LoopStackEntry>>;

#[cfg(feature = "v8")]
pub type StackExceptionHandler = stack<ExceptionHandler, ZoneDeque<ExceptionHandler>>;

#[cfg(feature = "v8")]
pub type StackIteratorsStates = stack<IteratorsStates, ZoneDeque<IteratorsStates>>;

#[cfg(feature = "v8")]
pub type StackDFSStackEntry = stack<DFSStackEntry, ZoneDeque<DFSStackEntry>>;

#[cfg(feature = "v8")]
pub type StackNodeState = stack<EffectGraphReducerNodeState, ZoneDeque<EffectGraphReducerNodeState>>;

#[cfg(feature = "v8")]
pub type StackNodeState_2 = stack<GraphReducerNodeState, ZoneDeque<GraphReducerNodeState>>;

#[cfg(feature = "v8")]
pub type StackNode = stack<*mut Node, ZoneDeque<*mut Node>>;

#[cfg(feature = "v8")]
pub type StackNodeState_3 = stack<RepresentationSelectorNodeState, ZoneDeque<RepresentationSelectorNodeState>>;

#[cfg(feature = "v8")]
pub type StackRpoNumber = stack<RpoNumber, ZoneDeque<RpoNumber>>;

#[cfg(feature = "v8")]
pub type StackHandlerTableEntry = stack<HandlerTableEntry, ZoneDeque<HandlerTableEntry>>;

#[cfg(feature = "v8")]
pub type StackState = stack<State, deque<State>>;

impl<_Tp: Copy> stack<_Tp, deque<_Tp>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque::<_Tp>::new(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque::<_Tp>::empty(&raw const (*this).c) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_2<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferPtrAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferPtrAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        deque::<_Tp>::push_back::<N>(&raw mut (*this).c, __v);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_move_move<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferPtrAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferPtrAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        deque::<_Tp>::push_back_move::<N>(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn pop_2<const N: usize>(this: *mut Self) { deque::<_Tp>::pop_back::<N>(&raw mut (*this).c); }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> stack<_Tp, ZoneDeque<_Tp>> {
    #[inline]
    pub unsafe fn empty_2(this: *const Self) -> bool {
        DequeRecyclingZoneAllocator::<_Tp>::empty(&raw const (*this).c.base)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        DequeRecyclingZoneAllocator::<_Tp>::size(&raw const (*this).c.base)
    }

    #[inline]
    pub unsafe fn top_2<const N: usize>(this: *mut Self) -> *mut _Tp {
        DequeRecyclingZoneAllocator::<_Tp>::back::<N>(&raw mut (*this).c.base)
    }

    #[inline]
    pub unsafe fn push<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferPtrRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        DequeRecyclingZoneAllocator::<_Tp>::push_back::<N>(&raw mut (*this).c.base, __v);
    }

    #[inline]
    pub unsafe fn push_move<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferPtrRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        DequeRecyclingZoneAllocator::<_Tp>::push_back_move::<N>(&raw mut (*this).c.base, __v);
    }

    #[inline]
    pub unsafe fn push_move_move_3<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferPtrRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        DequeRecyclingZoneAllocator::<_Tp>::push_back_move_2::<N>(&raw mut (*this).c.base, __v);
    }

    #[inline]
    pub unsafe fn pop<const N: usize>(this: *mut Self) {
        DequeRecyclingZoneAllocator::<_Tp>::pop_back::<N>(&raw mut (*this).c.base);
    }
}

impl<_Container: Copy> stack<i32, _Container> {
    #[inline]
    pub unsafe fn size_2(this: *const Self) -> usize
    where
        _Container: Size,
    {
        <_Container as Size>::size(&raw const (*this).c)
    }
}
