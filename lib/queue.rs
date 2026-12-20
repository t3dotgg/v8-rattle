// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/queue

use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_destructor::__allocator_destructor;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_b539b,
    unique_ptr_IdleTask,
};
use crate::lib::__split_buffer::{__Cr___split_buffer_1b0b7, __split_buffer__ConstructTransaction};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::deque::{__Cr_deque_04573, deque_pair_usize_usize, swap};
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
#[cfg(feature = "redline")]
use crate::lib::__vector::vector::__Cr_vector_Entry_ac739;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_DelayedEventBase;
#[cfg(feature = "v8")]
use crate::lib::__split_buffer::__Cr___split_buffer_f8d29;
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::__Cr_pair_fn_void_ptr_77475;
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{
    vector_BigUnit, vector_DelayedEntry, vector_DeserializationUnit, vector_InliningTree_ptr,
    vector_NonblockingPriorityUnit,
};
#[cfg(feature = "v8")]
use crate::lib::deque::__Cr_deque_ed089;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner_DelayedEntry, DefaultForegroundTaskRunner_DelayedEntryCompare,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::MaglevCallSiteInfo;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::{InliningTree, TreeNodeOrdering};
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{ZoneDeque, ZoneDeque_8f52, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue<_Tp, _Container> {
    pub c: _Container,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type queue_i32 = queue<i32, __Cr_deque_04573<i32>>;

impl<_Tp: Copy> queue<_Tp, __Cr_deque_04573<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_dtor_c3927<const N: usize, const M: isize>(this: *mut Self) {
        __Cr_deque_04573::<_Tp>::__Cr_dtor_9932f::<N, M>(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { c: __Cr_deque_04573::<_Tp>::new(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn __Cr_empty_const_db18b(this: *const Self) -> bool {
        __Cr_deque_04573::<_Tp>::empty(&raw const (*this).c)
    }

    #[inline]
    pub unsafe fn __Cr_front_b235f<const N: usize>(this: *mut Self) -> *mut _Tp {
        __Cr_deque_04573::<_Tp>::front::<N>(&raw mut (*this).c)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_T_6fcc7<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        __split_buffer__ConstructTransaction<*mut _Tp, allocator<*mut _Tp>, __Cr___split_buffer_1b0b7<*mut _Tp>>:
            rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut _Tp>: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        __Cr_deque_04573::<_Tp>::__Cr_push_back_T_c3cdb::<N>(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn __Cr_pop_14023<const N: usize>(this: *mut Self) {
        __Cr_deque_04573::<_Tp>::__Cr_pop_front_def4d::<N>(&raw mut (*this).c);
    }
}

#[cfg(feature = "v8")]
pub type queue_b848 = queue<pair<*const PendingAssessment, i32>, ZoneDeque_8f52>;

#[cfg(feature = "v8")]
impl<_Tp: Copy> queue<_Tp, ZoneDeque<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_dtor_eef3b<const N: usize, const M: isize>(this: *mut Self) {
        ZoneDeque::<_Tp>::dtor::<N, M>(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn new_T(__c: *mut ZoneDeque<_Tp>) -> Self {
        Self { c: ZoneDeque::<_Tp>::new(__c), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_empty_const_58325(this: *const Self) -> bool {
        __Cr_deque_ed089::<_Tp>::empty(&raw const (*this).c.base)
    }

    #[inline]
    pub unsafe fn __Cr_front_c336d<const N: usize>(this: *mut Self) -> *mut _Tp {
        __Cr_deque_ed089::<_Tp>::front::<N>(&raw mut (*this).c.base)
    }

    #[inline]
    pub unsafe fn __Cr_push_T_69f69<const N: usize>(this: *mut Self, __v: *mut _Tp)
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
    pub unsafe fn __Cr_pop_d05ad<const N: usize>(this: *mut Self) {
        __Cr_deque_ed089::<_Tp>::pop_front::<N>(&raw mut (*this).c.base);
    }
}

pub type queue_pair_usize_usize = queue<pair<usize, usize>, deque_pair_usize_usize>;

#[cfg(feature = "v8")]
pub type queue_pair_fn_void_ptr = queue<__Cr_pair_fn_void_ptr_77475, __Cr_deque_04573<__Cr_pair_fn_void_ptr_77475>>;

pub type queue_unique_ptr_IdleTask = queue<unique_ptr_IdleTask, __Cr_deque_04573<unique_ptr_IdleTask>>;

pub type queue_unique_ptr_Task = queue<__Cr_unique_ptr_Task_abff1, __Cr_deque_04573<__Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "v8")]
pub type queue_unique_ptr_DelayedEventBase =
    queue<unique_ptr_DelayedEventBase, __Cr_deque_04573<unique_ptr_DelayedEventBase>>;

#[cfg(feature = "v8")]
pub type queue_vector_DeserializationUnit =
    queue<vector_DeserializationUnit, __Cr_deque_04573<vector_DeserializationUnit>>;

#[cfg(feature = "v8")]
pub type queue_BasicBlock_ptr_69c1 = queue<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type queue_Node_ptr = queue<*mut Node, __Cr_deque_04573<*mut Node>>;

#[cfg(feature = "v8")]
pub type queue_Node_ptr_ZoneDeque_Node_ptr = queue<*mut Node, ZoneDeque<*mut Node>>;

#[cfg(feature = "torque_base")]
pub type queue_Block_ptr = queue<*mut Block, __Cr_deque_04573<*mut Block>>;

#[cfg(feature = "v8")]
impl<T: Copy> queue<*mut T, ZoneDeque<*mut T>> {
    #[inline]
    pub unsafe fn __Cr_push_T_64019(this: *mut Self, __v: *const *mut T)
    where
        __split_buffer__ConstructTransaction<
            *mut *mut T,
            RecyclingZoneAllocator<*mut *mut T>,
            __Cr___split_buffer_f8d29<*mut *mut T>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<*mut *mut T, __allocator_destructor<RecyclingZoneAllocator<*mut T>>, *mut T>: rt::Destroy,
    {
        __Cr_deque_ed089::<*mut T>::__Cr_push_back_T_5aedd::<64>(&raw mut (*this).c.base, __v);
    }
}

impl<T: Copy>
    queue<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __Cr_deque_04573<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_T_ea41d(this: *mut Self, __v: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>)
    where
        __split_buffer__ConstructTransaction<
            *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<*mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr___split_buffer_1b0b7<*mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >: rt::Destroy,
        __Cr___split_buffer_1b0b7<*mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>: rt::Destroy,
        __Cr_unique_ptr_b539b<
            *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __allocator_destructor<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        >: rt::Destroy,
    {
        __Cr_deque_04573::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__Cr_push_back_T_92217(
            &raw mut (*this).c,
            __v,
        );
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __q: *mut Self) { swap::<T>(&raw mut (*this).c, &raw mut (*__q).c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct priority_queue<_Tp, _Container, _Compare> {
    pub c: _Container,
    pub comp: _Compare,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "redline")]
pub type priority_queue_Entry_vector_Entry_less_Entry =
    priority_queue<RarityState_Entry, __Cr_vector_Entry_ac739, __Cr_less_755af<RarityState_Entry>>;

impl<_Tp: Copy, _Compare: Copy> priority_queue<_Tp, __Cr_vector_a38e9<_Tp, allocator<_Tp>>, _Compare> {
    #[inline]
    pub unsafe fn __Cr_dtor_ec3f5(this: *mut Self) {
        __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::__Cr_dtor_6810b(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            c: __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::new(),
            comp: rt::zeroed::<_Compare>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_empty_const_b9449(this: *const Self) -> bool {
        __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::empty(&raw const (*this).c)
    }

    #[inline]
    pub unsafe fn __Cr_top_const_44901(this: *const Self) -> *const _Tp {
        __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::front_const(&raw const (*this).c)
    }
}

#[cfg(feature = "v8")]
pub type priority_queue_64cc =
    priority_queue<*mut MaglevCallSiteInfo, ZoneVector<*mut MaglevCallSiteInfo>, MaglevCallSiteInfoCompare>;

#[cfg(feature = "v8")]
pub type priority_queue_BigUnit_77dd =
    priority_queue<CompilationUnitQueues_BigUnit, vector_BigUnit, __Cr_less_755af<CompilationUnitQueues_BigUnit>>;

#[cfg(feature = "v8")]
pub type priority_queue_20e0 = priority_queue<
    CompilationUnitQueues_NonblockingPriorityUnit,
    vector_NonblockingPriorityUnit,
    __Cr_less_755af<CompilationUnitQueues_NonblockingPriorityUnit>,
>;

#[cfg(feature = "v8")]
pub type priority_queue_InliningTree_ptr_6346 =
    priority_queue<*mut InliningTree, vector_InliningTree_ptr, TreeNodeOrdering>;

#[cfg(feature = "v8")]
pub type priority_queue_DelayedEntry_4b47 = priority_queue<
    DefaultForegroundTaskRunner_DelayedEntry,
    vector_DelayedEntry,
    DefaultForegroundTaskRunner_DelayedEntryCompare,
>;

impl<_Tp: Copy> priority_queue<_Tp, __Cr_vector_a38e9<_Tp, allocator<_Tp>>, __Cr_less_755af<_Tp>> {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::size(&raw const (*this).c)
    }
}
