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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_destructor::__allocator_destructor;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_b539b;
use crate::lib::__split_buffer::{__Cr___split_buffer_1b0b7, __split_buffer__ConstructTransaction};
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::string::basic_string;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncContext;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter_Info;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::lib::__split_buffer::__Cr___split_buffer_f8d29;
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::pair_Tagged_String__i32;
#[cfg(feature = "v8")]
use crate::lib::deque::__Cr_deque_ed089;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::base_SmallVector_fb147;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins_console::Formatter_State;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::RpoNumber;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
#[cfg(feature = "v8")]
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
#[cfg(feature = "v8")]
use crate::src::objects::module::Module_InState_SourceTextModule_5_6;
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
pub type __Cr_stack_State_3e492 = stack<Formatter_State, __Cr_deque_04573<Formatter_State>>;

impl<_Tp: Copy> stack<_Tp, __Cr_deque_04573<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_dtor_1f129<const N: usize, const M: isize>(this: *mut Self) {
        __Cr_deque_04573::<_Tp>::__Cr_dtor_9932f::<N, M>(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { c: __Cr_deque_04573::<_Tp>::new(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn __Cr_empty_const_a3607(this: *const Self) -> bool {
        __Cr_deque_04573::<_Tp>::empty(&raw const (*this).c)
    }

    #[inline]
    pub unsafe fn __Cr_top_f4e57<const N: usize>(this: *mut Self) -> *mut _Tp {
        __Cr_deque_04573::<_Tp>::__Cr_back_9931f::<N>(&raw mut (*this).c)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_T_a53f5<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        __split_buffer__ConstructTransaction<*mut _Tp, allocator<*mut _Tp>, __Cr___split_buffer_1b0b7<*mut _Tp>>:
            rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut _Tp>: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        __Cr_deque_04573::<_Tp>::__Cr_push_back_T_8d4f9::<N>(&raw mut (*this).c, __v);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_T_13e19<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        __split_buffer__ConstructTransaction<*mut _Tp, allocator<*mut _Tp>, __Cr___split_buffer_1b0b7<*mut _Tp>>:
            rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut _Tp>: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        __Cr_deque_04573::<_Tp>::__Cr_push_back_T_c3cdb::<N>(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn __Cr_pop_60571<const N: usize>(this: *mut Self) {
        __Cr_deque_04573::<_Tp>::__Cr_pop_back_bd85d::<N>(&raw mut (*this).c);
    }
}

pub type stack_i32 = stack<i32, __Cr_deque_04573<i32>>;

#[cfg(feature = "unittests")]
pub type stack_i32_SmallVector_i32_2 = stack<i32, base_SmallVector_fb147<i32, 2>>;

#[cfg(feature = "v8")]
pub type stack_i32_ZoneDeque_i32 = stack<i32, ZoneDeque<i32>>;

#[cfg(feature = "v8")]
impl<_Tp: Copy> stack<_Tp, ZoneDeque<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_dtor_7be97<const N: usize, const M: isize>(this: *mut Self) {
        ZoneDeque::<_Tp>::dtor::<N, M>(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn new_T(__c: *mut ZoneDeque<_Tp>) -> Self {
        Self { c: ZoneDeque::<_Tp>::new(__c), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_empty_const_c3bf3(this: *const Self) -> bool {
        __Cr_deque_ed089::<_Tp>::empty(&raw const (*this).c.base)
    }

    #[inline]
    pub unsafe fn __Cr_size_const_0de81(this: *const Self) -> usize {
        __Cr_deque_ed089::<_Tp>::size(&raw const (*this).c.base)
    }

    #[inline]
    pub unsafe fn __Cr_top_ce181<const N: usize>(this: *mut Self) -> *mut _Tp {
        __Cr_deque_ed089::<_Tp>::back::<N>(&raw mut (*this).c.base)
    }

    #[inline]
    pub unsafe fn __Cr_push_T_a5aa7<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        __split_buffer__ConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            __Cr___split_buffer_f8d29<*mut _Tp>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        __Cr_deque_ed089::<_Tp>::__Cr_push_back_T_5aedd::<N>(&raw mut (*this).c.base, __v);
    }

    #[inline]
    pub unsafe fn __Cr_push_T_fe67f<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        __split_buffer__ConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            __Cr___split_buffer_f8d29<*mut _Tp>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        __Cr_deque_ed089::<_Tp>::__Cr_push_back_T_2488f::<N>(&raw mut (*this).c.base, __v);
    }

    #[inline]
    pub unsafe fn __Cr_push_T_bdb95<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        __split_buffer__ConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            __Cr___split_buffer_f8d29<*mut _Tp>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        __Cr_deque_ed089::<_Tp>::__Cr_push_back_T_061c9::<N>(&raw mut (*this).c.base, __v);
    }

    #[inline]
    pub unsafe fn __Cr_pop_ab3a7<const N: usize>(this: *mut Self) {
        __Cr_deque_ed089::<_Tp>::pop_back::<N>(&raw mut (*this).c.base);
    }
}

pub type stack_isize = stack<isize, __Cr_deque_04573<isize>>;

#[cfg(feature = "unittests")]
pub type stack_WalkState_bool = stack<WalkState<bool>, __Cr_deque_04573<WalkState<bool>>>;

#[cfg(feature = "unittests")]
pub type stack_WalkState_i32 = stack<WalkState<i32>, __Cr_deque_04573<WalkState<i32>>>;

#[cfg(feature = "unittests")]
pub type stack_WalkState_Frag = stack<WalkState<Frag>, __Cr_deque_04573<WalkState<Frag>>>;

#[cfg(feature = "unittests")]
pub type stack_WalkState_Info_ptr =
    stack<WalkState<*mut Prefilter_Info>, __Cr_deque_04573<WalkState<*mut Prefilter_Info>>>;

#[cfg(feature = "unittests")]
pub type stack_WalkState_Regexp_ptr = stack<WalkState<*mut Regexp>, __Cr_deque_04573<WalkState<*mut Regexp>>>;

#[cfg(feature = "v8")]
pub type stack_pair_Tagged_String__i32 = stack<pair_Tagged_String__i32, __Cr_deque_04573<pair_Tagged_String__i32>>;

pub type stack_string = stack<basic_string<i8>, __Cr_deque_04573<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type stack_usize_ZoneDeque_usize = stack<usize, ZoneDeque<usize>>;

#[cfg(feature = "shell")]
pub type stack_AsyncContext = stack<AsyncContext, __Cr_deque_04573<AsyncContext>>;

#[cfg(feature = "v8")]
pub type stack_f0ba =
    stack<Handle<Module_InState_SourceTextModule_5_6>, ZoneDeque<Handle<Module_InState_SourceTextModule_5_6>>>;

#[cfg(feature = "v8")]
pub type stack_LoopStackEntry_3fab = stack<
    BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    ZoneDeque<BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry>,
>;

#[cfg(feature = "v8")]
pub type stack_ExceptionHandler_4c0c =
    stack<BytecodeGraphBuilder_ExceptionHandler, ZoneDeque<BytecodeGraphBuilder_ExceptionHandler>>;

#[cfg(feature = "v8")]
pub type stack_IteratorsStates_0fee = stack<
    BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    ZoneDeque<BytecodeGraphBuilder_OsrIteratorState_IteratorsStates>,
>;

#[cfg(feature = "v8")]
pub type stack_DFSStackEntry_9771 =
    stack<ControlEquivalence_DFSStackEntry, ZoneDeque<ControlEquivalence_DFSStackEntry>>;

#[cfg(feature = "v8")]
pub type __Cr_stack_NodeState_ZoneDeque_NodeState_f8ce2 =
    stack<EffectGraphReducer_NodeState, ZoneDeque<EffectGraphReducer_NodeState>>;

#[cfg(feature = "v8")]
pub type __Cr_stack_NodeState_ZoneDeque_NodeState_f428c =
    stack<GraphReducer_NodeState, ZoneDeque<GraphReducer_NodeState>>;

#[cfg(feature = "v8")]
pub type stack_Node_ptr_ZoneDeque_Node_ptr = stack<*mut Node, ZoneDeque<*mut Node>>;

#[cfg(feature = "v8")]
pub type __Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c =
    stack<RepresentationSelector_NodeState, ZoneDeque<RepresentationSelector_NodeState>>;

#[cfg(feature = "v8")]
pub type stack_RpoNumber_ZoneDeque_RpoNumber = stack<RpoNumber, ZoneDeque<RpoNumber>>;

#[cfg(feature = "v8")]
pub type stack_430e = stack<MaglevGraphBuilder_HandlerTableEntry, ZoneDeque<MaglevGraphBuilder_HandlerTableEntry>>;

#[cfg(feature = "v8")]
pub type __Cr_stack_State_7d893 = stack<State, __Cr_deque_04573<State>>;

#[cfg(feature = "unittests")]
impl<T: Copy> stack<WalkState<T>, __Cr_deque_04573<WalkState<T>>> {
    #[inline]
    pub unsafe fn __Cr_push_T_28c6f<const N: usize>(this: *mut Self, __v: *mut WalkState<T>)
    where
        __split_buffer__ConstructTransaction<
            *mut WalkState<T>,
            allocator<*mut WalkState<T>>,
            __Cr___split_buffer_1b0b7<*mut WalkState<T>>,
        >: rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut WalkState<T>>: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut WalkState<T>, __allocator_destructor<allocator<WalkState<T>>>, WalkState<T>>:
            rt::Destroy,
    {
        __Cr_deque_04573::<WalkState<T>>::__Cr_push_back_T_27f41::<N>(&raw mut (*this).c, __v);
    }
}
