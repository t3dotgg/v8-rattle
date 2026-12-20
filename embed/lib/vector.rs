//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/swap.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h
// What libv8.so has in another form than lib/vector.rs, or alone.

use super::*;
use crate::lib::algorithm::{__copy_n_task, move_backward_task, move_backward_v8_inspector_session_inspectable, move_fn};
use crate::lib::iterator::{MoveIteratorTask, WrapIterFnPtr, eq_wrap_iter_ptr_fn, sub_wrap_iter_fn};
use crate::lib::memory::{AllocatorTraitsTask, __allocate_at_least_mut_fn, __uninitialized_allocator_copy_fn};
use crate::lib::split_buffer::{SplitBufferFnAllocator, SplitBufferSizeLayoutFnAllocator};
use crate::lib::utility::{ExceptionGuardNoexceptionsDestroyVector_4, PairFn_3};
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
#[cfg(feature = "v8")]
use crate::lib::memory::{
    AllocatorTraitsCustomSpaceBase, AllocatorTraitsDomain, AllocatorTraitsEmbedderGraphNode,
    AllocatorTraitsSearchMatch, AllocatorTraitsV8InspectorSessionInspectable,
};
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::GCCallbacksInSafepointGCType;

pub type VectorLayoutFn_2 = __vector_layout<
    PairFn_3<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        *mut rt::c_void,
    >,
    AllocatorFnPair,
>;

pub type VectorLayoutFn_3 = __vector_layout<
    PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorLayoutFn_4 {
    pub __begin: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    pub __size: usize,
    pub __capacity: usize,
}

impl<_Tp: Copy> __vector_layout<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn __relocate_split_buffer(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_split_buffer_ref_3(
        this: *mut Self,
        __buffer: *mut __split_buffer<_Tp>,
        __pivot: *mut _Tp,
    ) -> *mut _Tp
    where
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let result = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_with_pivot_ptr(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            __pivot,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
        result
    }
}

impl VectorLayoutFn_4 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __begin: std::ptr::null_mut::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(),
            __size: 0,
            __capacity: 0,
        }
    }

    #[inline]
    pub unsafe fn with_a_allocator(__a: allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>) -> Self {
        Self {
            __begin: std::ptr::null_mut::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(),
            __size: 0,
            __capacity: 0,
        }
    }

    /// Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc_mut(
        this: *mut Self,
    ) -> *mut allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        &raw mut (*this).__begin as *mut allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>
    }

    #[inline]
    pub unsafe fn __alloc(
        this: *const Self,
    ) -> *const allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        &raw const (*this).__begin as *const allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>
    }

    /// Returns a pointer to the beginning of the buffer.
    ///
    /// `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    /// is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr_mut(this: *mut Self) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__begin
    }

    #[inline]
    pub unsafe fn __begin_ptr(this: *const Self) -> *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__begin
    }

    #[inline]
    pub unsafe fn __change_size(this: *mut Self, __more: isize) {
        (*this).__size = (*this).__size.wrapping_add(__more as usize);
    }

    /// Sets the member pointing to the first element in the vector to `__new_begin`, the member used
    /// to obtain the vector's bound to the equivalent of `__new_size`, and the member that represents
    /// the vector's capacity to the equivalent to `__new_capacity`.
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin = __new_begin;
        (*this).__size = __new_size;
        (*this).__capacity = __new_capacity;
    }

    /// Sets the member used to obtain the vector's bound to the equivalent of `__ptr`.
    #[inline]
    pub unsafe fn __set_bound_using_pointer(
        this: *mut Self,
        __ptr: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        (*this).__size = rt::ptr_diff(__ptr, (*this).__begin) as usize;
    }

    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut SplitBufferFnAllocator) {
        SplitBufferSizeLayoutFnAllocator::__relocate(
            __buffer as *mut SplitBufferSizeLayoutFnAllocator,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity }

    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size == 0 }

    #[inline]
    pub unsafe fn __end_ptr_mut(this: *mut Self) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__begin.add((*this).__size)
    }

    #[inline]
    pub unsafe fn __end_ptr(this: *const Self) -> *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__begin.add((*this).__size)
    }
}

impl<_Tp: Copy, _Allocator: Copy> __vector_layout<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn __alloc_mut(this: *mut Self) -> *mut _Allocator { &raw mut (*this).__begin as *mut _Allocator }

    #[inline]
    pub unsafe fn __begin_ptr_mut(this: *mut Self) -> *mut _Tp { (*this).__begin }

    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut _Tp, __new_size: usize, __new_capacity: usize) {
        (*this).__begin = __new_begin;
        (*this).__size = __new_size;
        (*this).__capacity = __new_capacity;
    }

    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut _Tp) {
        (*this).__size = rt::ptr_diff(__ptr, (*this).__begin) as usize;
    }
}

pub type VectorFn_2 = vector<
    PairFn_3<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        *mut rt::c_void,
    >,
    AllocatorFnPair,
>;

pub type VectorFn_3 = vector<
    PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorFn_4 {
    pub __layout: VectorLayoutFn_4,
}

impl VectorDestroyVectorCustomSpaceBase {
    #[inline]
    pub unsafe fn call_custom_space_base(this: *mut Self) {
        if !VectorLayoutCustomSpaceBase::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorCustomSpaceBase::clear_custom_space_base((*this).__vec);
            AllocatorTraitsCustomSpaceBase::deallocate::<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>(
                VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutCustomSpaceBase::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorCustomSpaceBase::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorEmbedderGraphNode {
    #[inline]
    pub unsafe fn call_embedder_graph_node(this: *mut Self) {
        if !VectorLayoutEmbedderGraphNode::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorEmbedderGraphNode::clear_embedder_graph_node((*this).__vec);
            AllocatorTraitsEmbedderGraphNode::deallocate::<
                unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
            >(
                VectorLayoutEmbedderGraphNode::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutEmbedderGraphNode::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorEmbedderGraphNode::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorTask {
    #[inline]
    pub unsafe fn call_task(this: *mut Self) {
        if !VectorLayoutTask::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorTask::clear_task((*this).__vec);
            AllocatorTraitsTask::deallocate::<unique_ptr<Task, default_delete<Task>>>(
                VectorLayoutTask::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutTask::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorTask::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorV8InspectorSessionInspectable {
    #[inline]
    pub unsafe fn call_v8_inspector_session_inspectable(this: *mut Self) {
        if !VectorLayoutV8InspectorSessionInspectable::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorV8InspectorSessionInspectable::clear_v8_inspector_session_inspectable((*this).__vec);
            AllocatorTraitsV8InspectorSessionInspectable::deallocate::<
                unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
            >(
                VectorLayoutV8InspectorSessionInspectable::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutV8InspectorSessionInspectable::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorV8InspectorSessionInspectable::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorSearchMatch {
    #[inline]
    pub unsafe fn call_search_match(this: *mut Self) {
        if !VectorLayoutSearchMatch::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorSearchMatch::clear_search_match((*this).__vec);
            AllocatorTraitsSearchMatch::deallocate::<unique_ptr<SearchMatch, default_delete<SearchMatch>>>(
                VectorLayoutSearchMatch::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutSearchMatch::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorSearchMatch::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorDomain {
    #[inline]
    pub unsafe fn call_domain(this: *mut Self) {
        if !VectorLayoutDomain::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorDomain::clear_domain((*this).__vec);
            AllocatorTraitsDomain::deallocate::<unique_ptr<Domain, default_delete<Domain>>>(
                VectorLayoutDomain::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutDomain::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorDomain::capacity((*this).__vec),
            );
        }
    }
}

impl
    vector_destroy_vector<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
        VectorFn_4,
    >
{
    #[inline]
    pub unsafe fn call_4(this: *mut Self) {
        if !VectorLayoutFn_4::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorFn_4::clear((*this).__vec);
            allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::deallocate_fn(
                VectorLayoutFn_4::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutFn_4::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorFn_4::capacity((*this).__vec),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorConstructTransactionFnAllocator {
    pub __v: *mut VectorFn_4,
    pub __pos: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    pub __new_end: *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
}

impl VectorConstructTransactionFnAllocator {
    #[inline]
    pub unsafe fn new(__v: *mut VectorFn_4, __n: usize) -> Self {
        let mut this = Self {
            __v,
            __pos: VectorLayoutFn_4::__end_ptr_mut(&raw mut (*__v).__layout),
            __new_end: std::ptr::null::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(),
        };
        this.__new_end = this.__pos.add(__n);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorLayoutFn_4::__set_bound_using_pointer(&raw mut (*(*this).__v).__layout, (*this).__pos);
    }
}

impl<_Tp: Copy> vector<_Tp, allocator<_Tp>> {
    #[inline]
    pub unsafe fn assign_initializer_list_initializer_list_2(this: *mut Self, __il: initializer_list<_Tp>) -> *mut Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: AssignMove<*const _Tp, (), (), ()>
            + Destroy<(), (), (), 0, 0, 0>
            + NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        Self::assign_first_ptr_2(this, __il.begin(), __il.end());
        this
    }

    #[inline]
    pub unsafe fn assign_first_ptr_2(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: AssignMove<*const _Tp, (), (), ()>
            + Destroy<(), (), (), 0, 0, 0>
            + NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        Self::__assign_with_size_ptr_2(this, __first, __last, distance::<*const _Tp>(__first, __last));
    }

    #[inline]
    pub unsafe fn push_back_copy_3(this: *mut Self, __x: *const _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Destroy<(), (), (), 0, 0, 0>
            + NewWithZone<*const _Tp, (), false, (), (), false>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self::emplace_back_12::<*const _Tp>(this, __x);
    }

    #[inline]
    pub unsafe fn push_back_move_6(this: *mut Self, __x: *mut _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self::emplace_back_12::<*mut _Tp>(this, __x);
    }

    #[inline]
    pub unsafe fn assign_x_vector_2(this: *mut Self, __x: *const Self) -> *mut Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: AssignMove<*const _Tp, (), (), ()>
            + Destroy<(), (), (), 0, 0, 0>
            + NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        if this as *const Self != __x {
            Self::assign_first_ptr_2(
                this,
                __vector_layout::<_Tp, allocator<_Tp>>::__begin_ptr(&raw const (*__x).__layout),
                __vector_layout::<_Tp, allocator<_Tp>>::__end_ptr(&raw const (*__x).__layout),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __assign_with_size_ptr_2(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: isize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: AssignMove<*const _Tp, (), (), ()>
            + Destroy<(), (), (), 0, 0, 0>
            + NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n::<_Tp>(
                    __first,
                    size as isize,
                    __vector_layout::<_Tp, allocator<_Tp>>::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__in;
                Self::__construct_at_end_first::<*const _Tp, *const _Tp>(
                    this,
                    mid,
                    __last,
                    new_size.wrapping_sub(size),
                );
            } else {
                let m = __copy_3::<*const _Tp, _Tp>(
                    __first,
                    __last,
                    __vector_layout::<_Tp, allocator<_Tp>>::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__out;
                Self::__destruct_at_end_ptr(this, m);
            }
        } else {
            Self::__vdeallocate_2(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first::<*const _Tp, *const _Tp>(this, __first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn reserve_2(this: *mut Self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::<_Tp>::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_12<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Destroy<(), (), (), 0, 0, 0>
            + NewWithZone<T, (), false, (), (), false>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct::<_Tp, T, (), false, (), (), false>(
            *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_3(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: v8_maybe::New + Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_allocator(
            *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_9<T: Copy>(this: *mut Self, __args: *mut T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<T, (), false, (), (), false>
            + Destroy<(), (), (), 0, 0, 0>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct::<_Tp, T, (), false, (), (), false>(
            *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_ref_ref<T: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAt<T, U, *mut T, *mut U>,
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_ptr_ref::<allocator<_Tp>, _Tp, T, U, *mut T, *mut U>(
            *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_2<_Args0: Copy, T: Copy, _Args2: Copy>(
        this: *mut Self,
        __args: _Args0,
        __args_2: *mut T,
        __args_3: _Args2,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAtClassType<_Args0, *mut T, _Args2, _Args0, *mut T, _Args2>,
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_allocator_16::<_Tp, _Args0, *mut T, _Args2, _Args0, *mut T, _Args2>(
            *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_4<T: Copy, U: Copy, _Args2: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
        __args_3: *mut _Args2,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAtClassType<T, U, *mut _Args2, *mut T, _Args1, _Args2>,
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::<_Tp>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_allocator_16::<_Tp, T, U, *mut _Args2, *mut T, _Args1, _Args2>(
            *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
            *__args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_12<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Destroy<(), (), (), 0, 0, 0>
            + NewWithZone<T, (), false, (), (), false>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct::<_Tp, T, (), false, (), (), false>(
                *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<_Tp, allocator<_Tp>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_12::<T>(this, __args);
        }
        __vector_layout::<_Tp, allocator<_Tp>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_3(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: v8_maybe::New + Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_allocator(
                *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<_Tp, allocator<_Tp>>::__end_ptr_mut(&raw mut (*this).__layout),
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_3(this);
        }
        __vector_layout::<_Tp, allocator<_Tp>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_ref_2<_Args0: Copy, T: Copy, _Args2: Copy>(
        this: *mut Self,
        __args: _Args0,
        __args_2: *mut T,
        __args_3: _Args2,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAtClassType<_Args0, *mut T, _Args2, _Args0, *mut T, _Args2>,
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_allocator_16::<
                _Tp,
                _Args0,
                *mut T,
                _Args2,
                _Args0,
                *mut T,
                _Args2,
            >(
                *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<_Tp, allocator<_Tp>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_ref_2::<_Args0, T, _Args2>(this, __args, __args_2, __args_3);
        }
        __vector_layout::<_Tp, allocator<_Tp>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_ref_3<T: Copy, U: Copy, _Args2: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
        __args_3: *mut _Args2,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAtClassType<T, U, *mut _Args2, *mut T, _Args1, _Args2>,
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_allocator_16::<_Tp, T, U, *mut _Args2, *mut T, _Args1, _Args2>(
                *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<_Tp, allocator<_Tp>>::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
                *__args_2,
                __args_3,
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_ref_4::<T, U, _Args2, _Args1>(this, __args, __args_2, __args_3);
        }
        __vector_layout::<_Tp, allocator<_Tp>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn erase_pair(this: *mut Self, __position: __wrap_iter<*const _Tp>) -> __wrap_iter<*mut _Tp>
    where
        _Tp: AssignMove<*mut _Tp, (), (), ()>,
    {
        rt::check!(!eq_wrap_iter_ptr::<_Tp>(__position, Self::end_mut(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = sub_wrap_iter::<_Tp>(__position, Self::cbegin(this));
        let p = __vector_layout::<_Tp, allocator<_Tp>>::__begin_ptr_mut(&raw mut (*this).__layout).offset(ps);
        Self::__destruct_at_end(
            this,
            move__2::<_Tp>(
                p.add(1),
                __vector_layout::<_Tp, allocator<_Tp>>::__end_ptr_mut(&raw mut (*this).__layout),
                p,
            ),
        );
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __move_range(this: *mut Self, __from_s: *mut _Tp, __from_e: *mut _Tp, __to: *mut _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: AssignMove<*mut _Tp, (), (), ()> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let old_last = __vector_layout::<_Tp, allocator<_Tp>>::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, rt::ptr_diff(__from_e, i) as usize));
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<_Tp>>::construct::<_Tp, *mut _Tp, (), false, (), (), false>(
                    *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_2::<_Tp>(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn resize_usize_3(this: *mut Self, __new_size: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: crate::lib::absl::memory::memory::Construct<allocator<_Tp>, _Tp>,
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::<_Tp>::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *__vector_layout::<_Tp, allocator<_Tp>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<_Tp>::__construct_at_end(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_ptr(
                this,
                __vector_layout::<_Tp, allocator<_Tp>>::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }
}

impl VectorFn_4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout: VectorLayoutFn_4::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector_destroy_vector::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
            allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
            Self,
        >::call_4(&mut vector_destroy_vector::<
            Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
            allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
            Self,
        >::new(this));
    }

    #[inline]
    pub unsafe fn new_copy(__x: *const Self) -> Self {
        let mut this = Self {
            __layout: VectorLayoutFn_4::with_a_allocator(allocator_traits::<
                allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
            >::select_on_container_copy_construction(
                *VectorLayoutFn_4::__alloc(&raw const (*__x).__layout)
            )),
        };
        Self::__init_with_size_2(
            &raw mut this,
            VectorLayoutFn_4::__begin_ptr(&raw const (*__x).__layout),
            VectorLayoutFn_4::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn begin_mut(
        this: *mut Self,
    ) -> WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption::<*mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(
                VectorLayoutFn_4::__begin_ptr_mut(&raw mut (*this).__layout),
            ),
        )
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> WrapIterFnPtr<*const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        Self::__make_iter_p(
            this,
            Self::__add_alignment_assumption::<*const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(
                VectorLayoutFn_4::__begin_ptr(&raw const (*this).__layout),
            ),
        )
    }

    #[inline]
    pub unsafe fn end_mut(
        this: *mut Self,
    ) -> WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption::<*mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(
                VectorLayoutFn_4::__end_ptr_mut(&raw mut (*this).__layout),
            ),
        )
    }

    #[inline]
    pub unsafe fn cbegin(
        this: *const Self,
    ) -> WrapIterFnPtr<*const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        Self::begin(this)
    }

    ///
    /// [vector.capacity], capacity
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { VectorLayoutFn_4::__size(&raw const (*this).__layout) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { VectorLayoutFn_4::__capacity(&raw const (*this).__layout) }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { VectorLayoutFn_4::__empty(&raw const (*this).__layout) }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::max_size_fn(
            *VectorLayoutFn_4::__alloc(&raw const (*this).__layout),
        )
        .min(isize::MAX as usize)
    }

    #[inline]
    pub unsafe fn push_back_copy(this: *mut Self, __x: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>) {
        Self::emplace_back_13(this, __x);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__base_destruct_at_end_ptr(this, VectorLayoutFn_4::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_mut_fn(VectorLayoutFn_4::__alloc_mut(&raw mut (*this).__layout), __n);
        VectorLayoutFn_4::__set_layout(&raw mut (*this).__layout, allocation.ptr, 0, allocation.count);
    }

    #[inline]
    pub unsafe fn __init_with_size_2(
        this: *mut Self,
        __first: *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __last: *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __n: usize,
    ) {
        let mut guard = rt::room!(ExceptionGuardNoexceptionsDestroyVector_4);
        __make_exception_guard::<
            ExceptionGuardNoexceptionsDestroyVector_4,
            vector_destroy_vector<
                Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
                allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
                Self,
            >,
        >(
            &raw mut guard,
            vector_destroy_vector::<
                Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
                allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
                Self,
            >::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_2(this, __first, __last, __n);
        }
        ExceptionGuardNoexceptionsDestroyVector_4::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) -> WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        WrapIterFnPtr::<*mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>::with_x(__p)
    }

    #[inline]
    pub unsafe fn __make_iter_p(
        this: *const Self,
        __p: *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) -> WrapIterFnPtr<*const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        WrapIterFnPtr::<*const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>::with_x(__p)
    }

    #[inline]
    pub unsafe fn __destruct_at_end(
        this: *mut Self,
        __new_last: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        Self::__base_destruct_at_end_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ptr(
        this: *mut Self,
        __new_last: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        let soon_to_be_end = __new_last;
        VectorLayoutFn_4::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __throw_length_error_2(c"vector".as_ptr()) }

    #[inline]
    pub unsafe fn __add_alignment_assumption<_Ptr: Copy>(__p: _Ptr) -> _Ptr { __p }

    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        (2 * cap).max(__new_size)
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_2(
        this: *mut Self,
        __first: *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __last: *const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __n: usize,
    ) {
        rt::scoped!(VectorConstructTransactionFnAllocator, tx = VectorConstructTransactionFnAllocator::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_fn(
            *VectorLayoutFn_4::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_10(
        this: *mut Self,
        __args: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        rt::scoped!(
            SplitBufferFnAllocator,
            v = SplitBufferFnAllocator::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutFn_4::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutFnAllocator::end(&raw mut v.base);
        allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::construct_fn_allocator(
            *VectorLayoutFn_4::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutFnAllocator::__set_sentinel(&raw mut v.base, end);
        VectorLayoutFn_4::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_13(
        this: *mut Self,
        __args: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::construct_fn_allocator(*VectorLayoutFn_4::__alloc_mut(&raw mut (*this).__layout), VectorLayoutFn_4::__end_ptr_mut(&raw mut (*this).__layout), __args);
            VectorLayoutFn_4::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_10(this, __args);
        }
        VectorLayoutFn_4::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn erase_ptr(
        this: *mut Self,
        __position: WrapIterFnPtr<*const Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        rt::check!(!eq_wrap_iter_ptr_fn(__position, Self::end_mut(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = sub_wrap_iter_fn(__position, Self::cbegin(this));
        let p = VectorLayoutFn_4::__begin_ptr_mut(&raw mut (*this).__layout).offset(ps);
        Self::__destruct_at_end(this, move_fn(p.add(1), VectorLayoutFn_4::__end_ptr_mut(&raw mut (*this).__layout), p));
        Self::__make_iter(this, p)
    }
}

impl<_Tp: Copy, _Allocator: Copy> vector<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout::<_Tp, _Allocator>::__size(&raw const (*this).__layout)
    }
}

impl VectorCustomSpaceBase {
    #[inline]
    pub unsafe fn destroy_custom_space_base(this: *mut Self) {
        VectorDestroyVectorCustomSpaceBase::call_custom_space_base(&mut VectorDestroyVectorCustomSpaceBase::new(this));
    }

    #[inline]
    pub unsafe fn clear_custom_space_base(this: *mut Self) {
        Self::__base_destruct_at_end_custom_space_base(
            this,
            VectorLayoutCustomSpaceBase::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_custom_space_base(
        this: *mut Self,
        __new_last: *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>,
    ) {
        let mut soon_to_be_end = VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsCustomSpaceBase::destroy_custom_space_base(
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutCustomSpaceBase::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorEmbedderGraphNode {
    #[inline]
    pub unsafe fn destroy_embedder_graph_node(this: *mut Self) {
        VectorDestroyVectorEmbedderGraphNode::call_embedder_graph_node(&mut VectorDestroyVectorEmbedderGraphNode::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn clear_embedder_graph_node(this: *mut Self) {
        Self::__base_destruct_at_end_embedder_graph_node(
            this,
            VectorLayoutEmbedderGraphNode::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_embedder_graph_node(
        this: *mut Self,
        __new_last: *mut unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
    ) {
        let mut soon_to_be_end = VectorLayoutEmbedderGraphNode::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsEmbedderGraphNode::destroy_embedder_graph_node(
                *VectorLayoutEmbedderGraphNode::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutEmbedderGraphNode::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorTask {
    #[inline]
    pub unsafe fn destroy_task(this: *mut Self) {
        VectorDestroyVectorTask::call_task(&mut VectorDestroyVectorTask::new(this));
    }

    #[inline]
    pub unsafe fn assign_move_task(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_task(this, __x, rt::zeroed!(false_type));
        this
    }

    #[inline]
    pub unsafe fn clear_task(this: *mut Self) {
        Self::__base_destruct_at_end_task(this, VectorLayoutTask::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_task(
        this: *mut Self,
        __first: MoveIteratorTask,
        __n: isize,
        __position: *mut unique_ptr<Task, default_delete<Task>>,
    ) {
        __copy_n_task(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_task(
        this: *mut Self,
        __new_last: *mut unique_ptr<Task, default_delete<Task>>,
    ) {
        let mut soon_to_be_end = VectorLayoutTask::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsTask::destroy_task(
                *VectorLayoutTask::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutTask::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __vdeallocate_task(this: *mut Self) {
        if !VectorLayoutTask::__begin_ptr_mut(&raw mut (*this).__layout).is_null() {
            Self::clear_task(this);
            AllocatorTraitsTask::deallocate::<unique_ptr<Task, default_delete<Task>>>(
                VectorLayoutTask::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutTask::__begin_ptr_mut(&raw mut (*this).__layout),
                Self::capacity(this),
            );
            VectorLayoutTask::__reset_without_allocator(&raw mut (*this).__layout);
        }
    }

    #[inline]
    pub unsafe fn __move_assign_task(this: *mut Self, __c: *mut Self, p2: false_type) {
        Self::__vdeallocate_task(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        VectorLayoutTask::__move_assign_without_allocator(&raw mut (*this).__layout, &raw mut (*__c).__layout);
    }

    #[inline]
    pub unsafe fn __move_range_task(
        this: *mut Self,
        __from_s: *mut unique_ptr<Task, default_delete<Task>>,
        __from_e: *mut unique_ptr<Task, default_delete<Task>>,
        __to: *mut unique_ptr<Task, default_delete<Task>>,
    ) {
        let old_last = VectorLayoutTask::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionTask,
                tx = VectorConstructTransactionTask::new(this, rt::ptr_diff(__from_e, i) as usize)
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                AllocatorTraitsTask::construct::<
                    unique_ptr<Task, default_delete<Task>>,
                    *mut unique_ptr<Task, default_delete<Task>>,
                    (),
                    false,
                    (),
                    (),
                    false,
                >(*VectorLayoutTask::__alloc_mut(&raw mut (*this).__layout), pos, i);
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_task(__from_s, __from_s.offset(n), old_last);
    }
}

impl VectorV8InspectorSessionInspectable {
    #[inline]
    pub unsafe fn destroy_v8_inspector_session_inspectable(this: *mut Self) {
        VectorDestroyVectorV8InspectorSessionInspectable::call_v8_inspector_session_inspectable(
            &mut VectorDestroyVectorV8InspectorSessionInspectable::new(this),
        );
    }

    #[inline]
    pub unsafe fn insert_wrap_iter_4(
        this: *mut Self,
        __position: __wrap_iter<
            *const unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
        >,
        __x: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) -> __wrap_iter<*mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>
    {
        Self::emplace_wrap_iter_4(this, __position, __x)
    }

    #[inline]
    pub unsafe fn clear_v8_inspector_session_inspectable(this: *mut Self) {
        Self::__base_destruct_at_end_v8_inspector_session_inspectable(
            this,
            VectorLayoutV8InspectorSessionInspectable::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_v8_inspector_session_inspectable(
        this: *mut Self,
        __new_last: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) {
        Self::__base_destruct_at_end_v8_inspector_session_inspectable(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_v8_inspector_session_inspectable(
        this: *mut Self,
        __new_last: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) {
        let mut soon_to_be_end = VectorLayoutV8InspectorSessionInspectable::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsV8InspectorSessionInspectable::destroy_v8_inspector_session_inspectable(
                *VectorLayoutV8InspectorSessionInspectable::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutV8InspectorSessionInspectable::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __move_range_v8_inspector_session_inspectable(
        this: *mut Self,
        __from_s: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
        __from_e: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
        __to: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) {
        let old_last = VectorLayoutV8InspectorSessionInspectable::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionV8InspectorSessionInspectable,
                tx = VectorConstructTransactionV8InspectorSessionInspectable::new(
                    this,
                    rt::ptr_diff(__from_e, i) as usize
                )
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                AllocatorTraitsV8InspectorSessionInspectable::construct::<
                    unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                    *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                    (),
                    false,
                    (),
                    (),
                    false,
                >(
                    *VectorLayoutV8InspectorSessionInspectable::__alloc_mut(&raw mut (*this).__layout), pos, i
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_v8_inspector_session_inspectable(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_wrap_iter_4(
        this: *mut Self,
        __position: __wrap_iter<
            *const unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
        >,
        __args: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) -> __wrap_iter<*mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>
    {
        let mut p = VectorLayoutV8InspectorSessionInspectable::__begin_ptr_mut(&raw mut (*this).__layout).offset(
            sub_wrap_iter_ptr_wrap_iter::<
                unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
            >(__position, Self::begin_mut(this)),
        );
        if Self::size(this) != Self::capacity(this) {
            let end = VectorLayoutV8InspectorSessionInspectable::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity(this, __args);
            } else {
                rt::object!(
                    tmp = __temp_value::<
                        unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                    >::construct_allocator(
                        VectorLayoutV8InspectorSessionInspectable::__alloc_mut(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_v8_inspector_session_inspectable(this, p, end, p.add(1));
                unique_ptr::<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>::assign_move_v8_inspector_session_inspectable(p, __temp_value::<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>::get(tmp));
            }
        } else {
            rt::scoped!(
                __split_buffer<
                    unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                >,
                v = __split_buffer::<
                    unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                >::new(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(
                        p,
                        VectorLayoutV8InspectorSessionInspectable::__begin_ptr_mut(&raw mut (*this).__layout)
                    ) as usize,
                    *VectorLayoutV8InspectorSessionInspectable::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>::emplace_back_v8_inspector_session_inspectable(&raw mut v, __args);
            p = VectorLayoutV8InspectorSessionInspectable::__relocate_with_pivot::<
                __split_buffer<
                    unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                >,
            >(&raw mut (*this).__layout, &raw mut v, p);
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn resize_usize_2(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<
                        unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                    >,
                    v = __split_buffer::<
                        unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                    >::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *VectorLayoutV8InspectorSessionInspectable::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<
                    unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                >::__construct_at_end(&raw mut v, __new_size.wrapping_sub(current_size));
                VectorLayoutV8InspectorSessionInspectable::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_v8_inspector_session_inspectable(
                this,
                VectorLayoutV8InspectorSessionInspectable::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }
}

impl VectorSearchMatch {
    #[inline]
    pub unsafe fn destroy_search_match(this: *mut Self) {
        VectorDestroyVectorSearchMatch::call_search_match(&mut VectorDestroyVectorSearchMatch::new(this));
    }

    #[inline]
    pub unsafe fn clear_search_match(this: *mut Self) {
        Self::__base_destruct_at_end_search_match(
            this,
            VectorLayoutSearchMatch::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_search_match(
        this: *mut Self,
        __new_last: *mut unique_ptr<SearchMatch, default_delete<SearchMatch>>,
    ) {
        let mut soon_to_be_end = VectorLayoutSearchMatch::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsSearchMatch::destroy_search_match(
                *VectorLayoutSearchMatch::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutSearchMatch::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorDomain {
    #[inline]
    pub unsafe fn destroy_domain(this: *mut Self) {
        VectorDestroyVectorDomain::call_domain(&mut VectorDestroyVectorDomain::new(this));
    }

    #[inline]
    pub unsafe fn clear_domain(this: *mut Self) {
        Self::__base_destruct_at_end_domain(this, VectorLayoutDomain::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_domain(
        this: *mut Self,
        __new_last: *mut unique_ptr<Domain, default_delete<Domain>>,
    ) {
        let mut soon_to_be_end = VectorLayoutDomain::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsDomain::destroy_domain(
                *VectorLayoutDomain::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutDomain::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

pub type VectorDestroyVectorFnPair_3 = vector_destroy_vector<
    PairFn_3<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        *mut rt::c_void,
    >,
    AllocatorFnPair,
    VectorFn_2,
>;

pub type VectorDestroyVectorFnPair_4 = vector_destroy_vector<
    PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    VectorFn_3,
>;

pub type VectorConstructTransactionFnPair = VectorConstructTransaction<
    PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    VectorFn_3,
>;

impl vector<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_isolate(
        this: *mut Self,
        __args: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        __args_2: *mut v8_isolate::Isolate,
        __args_3: GCType,
        __args_4: *mut rt::c_void,
    ) -> *mut GCCallbacksCallbackData {
        rt::scoped!(
            __split_buffer<GCCallbacksCallbackData>,
            v = __split_buffer::<GCCallbacksCallbackData>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>::__alloc_mut(
                    &raw mut (*this).__layout
                )
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __split_buffer_size_layout::<__split_buffer<GCCallbacksCallbackData>, GCCallbacksCallbackData>::end(
                &raw mut v.base,
            );
        allocator_traits::<allocator<GCCallbacksCallbackData>>::construct_0_callback_data(
            *__vector_layout::<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>::__alloc_mut(
                &raw mut (*this).__layout,
            ),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<GCCallbacksCallbackData>, GCCallbacksCallbackData>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>::__relocate(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_fn(
        this: *mut Self,
        __args: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        __args_2: *mut v8_isolate::Isolate,
        __args_3: GCType,
        __args_4: *mut rt::c_void,
    ) -> *mut GCCallbacksCallbackData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<GCCallbacksCallbackData>>::construct_0_callback_data(
                *__vector_layout::<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>::__alloc_mut(
                    &raw mut (*this).__layout,
                ),
                __vector_layout::<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                ),
                __args,
                __args_2,
                __args_3,
                __args_4,
            );
            __vector_layout::<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>::__change_size(
                &raw mut (*this).__layout,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_isolate(this, __args, __args_2, __args_3, __args_4);
        }
        __vector_layout::<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>::__end_ptr_mut(
            &raw mut (*this).__layout,
        )
        .sub(1)
    }
}

impl vector<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_void(
        this: *mut Self,
        __args: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        __args_2: *mut rt::c_void,
        __args_3: GCCallbacksInSafepointGCType,
    ) -> *mut GCCallbacksInSafepointCallbackData {
        rt::scoped!(__split_buffer<GCCallbacksInSafepointCallbackData>, v = __split_buffer::<GCCallbacksInSafepointCallbackData>::new(Self::__recommend(this, Self::size(this).wrapping_add(1)), Self::size(this), *__vector_layout::<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>::__alloc_mut(&raw mut (*this).__layout)));
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<
            __split_buffer<GCCallbacksInSafepointCallbackData>,
            GCCallbacksInSafepointCallbackData,
        >::end(&raw mut v.base);
        allocator_traits::<allocator<GCCallbacksInSafepointCallbackData>>::construct_callback_data(*__vector_layout::<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>::__alloc_mut(&raw mut (*this).__layout), end, __args, __args_2, __args_3);
        end = end.add(1);
        __split_buffer_size_layout::<
            __split_buffer<GCCallbacksInSafepointCallbackData>,
            GCCallbacksInSafepointCallbackData,
        >::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_fn(
        this: *mut Self,
        __args: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        __args_2: *mut rt::c_void,
        __args_3: GCCallbacksInSafepointGCType,
    ) -> *mut GCCallbacksInSafepointCallbackData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<GCCallbacksInSafepointCallbackData>>::construct_callback_data(*__vector_layout::<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>::__alloc_mut(&raw mut (*this).__layout), __vector_layout::<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>::__end_ptr_mut(&raw mut (*this).__layout), __args, __args_2, __args_3);
            __vector_layout::<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_void(this, __args, __args_2, __args_3);
        }
        __vector_layout::<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<string, allocator<string>> {
    #[inline]
    pub unsafe fn resize_usize_2(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<string>,
                    v = __split_buffer::<string>::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *__vector_layout::<string, allocator<string>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<string>::__construct_at_end(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout::<string, allocator<string>>::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_ptr(
                this,
                __vector_layout::<string, allocator<string>>::__begin_ptr_mut(&raw mut (*this).__layout)
                    .add(__new_size),
            );
        }
    }
}
