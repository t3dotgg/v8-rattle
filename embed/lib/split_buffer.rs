// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer
// What libv8.so has in another form than lib/split_buffer.rs, or alone.

use super::*;
use crate::lib::algorithm::move_v8_inspector_session_inspectable;
use crate::lib::memory::{AllocatorTraitsTask, __allocate_at_least_mut_fn, __uninitialized_allocator_relocate_fn};
use crate::lib::utility::{PairFn_3, swap_mut_7};
#[cfg(feature = "v8")]
use crate::lib::memory::{
    AllocatorTraitsDomain, AllocatorTraitsEmbedderGraphNode, AllocatorTraitsSearchMatch,
    AllocatorTraitsV8InspectorSessionInspectable,
};

pub type SplitBufferSizeLayoutFn_2 = __split_buffer_size_layout<
    SplitBufferFn,
    PairFn_3<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        *mut rt::c_void,
    >,
>;

pub type SplitBufferSizeLayoutFn_3 = __split_buffer_size_layout<
    __split_buffer<PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferSizeLayoutFnAllocator {
    pub __front_cap: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    pub __begin: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    pub __size: usize,
    pub __cap: usize,
}

impl SplitBufferSizeLayoutFnAllocator {
    #[inline]
    pub unsafe fn new(__alloc: allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>) -> Self {
        Self {
            __front_cap: std::ptr::null_mut::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(),
            __begin: std::ptr::null_mut::<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(),
            __size: 0,
            __cap: 0,
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__front_cap
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__begin
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        (*this).__begin.add((*this).__size)
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap }

    #[inline]
    pub unsafe fn __get_allocator(
        this: *mut Self,
    ) -> *mut allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        &raw mut (*this).__front_cap as *mut allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>
    }

    #[inline]
    pub unsafe fn __set_data(
        this: *mut Self,
        __new_first: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        (*this).__front_cap = __new_first;
    }

    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __new_end: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        (*this).__begin = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }

    #[inline]
    pub unsafe fn __set_sentinel(
        this: *mut Self,
        __new_end: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        (*this).__size = rt::ptr_diff(__new_end, (*this).__begin) as usize;
    }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap = __new_capacity; }

    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_mut_7::<*mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>(&raw mut (*this).__begin, __begin);
        swap_mut::<usize>(&raw mut (*this).__size, __size);
        swap_mut::<usize>(&raw mut (*this).__cap, __capacity);
    }

    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_fn(
            &raw mut (*this).__front_cap as *mut allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl<_Tp: Copy> __split_buffer_size_layout<__split_buffer<_Tp>, _Tp> {
    #[inline]
    pub unsafe fn __relocate_ptr(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_ptr(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp
    where
        _Tp: Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin = new_begin;
        (*this).__size = (*this).__size.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
        result
    }
}

pub type SplitBufferFn = __split_buffer<
    PairFn_3<
        Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>,
        *mut rt::c_void,
    >,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferFnAllocator {
    pub base: SplitBufferSizeLayoutFnAllocator,
}

impl __split_buffer<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>> {
    #[inline]
    pub unsafe fn clear_embedder_graph_node(this: *mut Self) {
        Self::__destruct_at_end_embedder_graph_node(
            this,
            SplitBufferSizeLayoutEmbedderGraphNode::begin(this as *mut SplitBufferSizeLayoutEmbedderGraphNode),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_embedder_graph_node(
        this: *mut Self,
        __new_last: *mut unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
    ) {
        Self::__destruct_at_end_with_false_type_embedder_graph_node(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_embedder_graph_node(
        this: *mut Self,
        __new_last: *mut unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
        p2: false_type,
    ) {
        let mut end = SplitBufferSizeLayoutEmbedderGraphNode::end(this as *mut SplitBufferSizeLayoutEmbedderGraphNode);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            AllocatorTraitsEmbedderGraphNode::destroy_embedder_graph_node(
                *SplitBufferSizeLayoutEmbedderGraphNode::__get_allocator(
                    this as *mut SplitBufferSizeLayoutEmbedderGraphNode,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutEmbedderGraphNode::__set_sentinel(
            this as *mut SplitBufferSizeLayoutEmbedderGraphNode,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_embedder_graph_node(this: *mut Self) {
        Self::clear_embedder_graph_node(this);
        if !SplitBufferSizeLayoutEmbedderGraphNode::__front_cap(this as *mut SplitBufferSizeLayoutEmbedderGraphNode)
            .is_null()
        {
            AllocatorTraitsEmbedderGraphNode::deallocate::<
                unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
            >(
                SplitBufferSizeLayoutEmbedderGraphNode::__get_allocator(
                    this as *mut SplitBufferSizeLayoutEmbedderGraphNode,
                ),
                SplitBufferSizeLayoutEmbedderGraphNode::__front_cap(
                    this as *mut SplitBufferSizeLayoutEmbedderGraphNode,
                ),
                SplitBufferSizeLayoutEmbedderGraphNode::capacity(this as *const SplitBufferSizeLayoutEmbedderGraphNode),
            );
        }
    }
}

impl __split_buffer<unique_ptr<Task, default_delete<Task>>> {
    #[inline]
    pub unsafe fn clear_task(this: *mut Self) {
        Self::__destruct_at_end_task(this, SplitBufferSizeLayoutTask::begin(this as *mut SplitBufferSizeLayoutTask));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_task(this: *mut Self, __new_last: *mut unique_ptr<Task, default_delete<Task>>) {
        Self::__destruct_at_end_with_false_type_task(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_task(
        this: *mut Self,
        __new_last: *mut unique_ptr<Task, default_delete<Task>>,
        p2: false_type,
    ) {
        let mut end = SplitBufferSizeLayoutTask::end(this as *mut SplitBufferSizeLayoutTask);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            AllocatorTraitsTask::destroy_task(
                *SplitBufferSizeLayoutTask::__get_allocator(this as *mut SplitBufferSizeLayoutTask),
                end,
            );
        }
        SplitBufferSizeLayoutTask::__set_sentinel(this as *mut SplitBufferSizeLayoutTask, end);
    }

    #[inline]
    pub unsafe fn destroy_task(this: *mut Self) {
        Self::clear_task(this);
        if !SplitBufferSizeLayoutTask::__front_cap(this as *mut SplitBufferSizeLayoutTask).is_null() {
            AllocatorTraitsTask::deallocate::<unique_ptr<Task, default_delete<Task>>>(
                SplitBufferSizeLayoutTask::__get_allocator(this as *mut SplitBufferSizeLayoutTask),
                SplitBufferSizeLayoutTask::__front_cap(this as *mut SplitBufferSizeLayoutTask),
                SplitBufferSizeLayoutTask::capacity(this as *const SplitBufferSizeLayoutTask),
            );
        }
    }
}

impl __split_buffer<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>> {
    #[inline]
    pub unsafe fn clear_v8_inspector_session_inspectable(this: *mut Self) {
        Self::__destruct_at_end_v8_inspector_session_inspectable(
            this,
            SplitBufferSizeLayoutV8InspectorSessionInspectable::begin(
                this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_v8_inspector_session_inspectable(
        this: *mut Self,
        __new_last: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) {
        Self::__destruct_at_end_with_false_type_v8_inspector_session_inspectable(
            this,
            __new_last,
            rt::zeroed!(false_type),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_v8_inspector_session_inspectable(
        this: *mut Self,
        __new_last: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
        p2: false_type,
    ) {
        let mut end = SplitBufferSizeLayoutV8InspectorSessionInspectable::end(
            this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            AllocatorTraitsV8InspectorSessionInspectable::destroy_v8_inspector_session_inspectable(
                *SplitBufferSizeLayoutV8InspectorSessionInspectable::__get_allocator(
                    this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutV8InspectorSessionInspectable::__set_sentinel(
            this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_v8_inspector_session_inspectable(this: *mut Self) {
        Self::clear_v8_inspector_session_inspectable(this);
        if !SplitBufferSizeLayoutV8InspectorSessionInspectable::__front_cap(
            this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
        )
        .is_null()
        {
            AllocatorTraitsV8InspectorSessionInspectable::deallocate::<
                unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
            >(
                SplitBufferSizeLayoutV8InspectorSessionInspectable::__get_allocator(
                    this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
                ),
                SplitBufferSizeLayoutV8InspectorSessionInspectable::__front_cap(
                    this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
                ),
                SplitBufferSizeLayoutV8InspectorSessionInspectable::capacity(
                    this as *const SplitBufferSizeLayoutV8InspectorSessionInspectable,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn emplace_back_v8_inspector_session_inspectable(
        this: *mut Self,
        __args: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) {
        let mut end = SplitBufferSizeLayoutV8InspectorSessionInspectable::end(
            this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
        );
        if SplitBufferSizeLayoutV8InspectorSessionInspectable::__back_spare(
            this as *const SplitBufferSizeLayoutV8InspectorSessionInspectable,
        ) == 0
        {
            if SplitBufferSizeLayoutV8InspectorSessionInspectable::__front_spare(
                this as *const SplitBufferSizeLayoutV8InspectorSessionInspectable,
            ) > 0
            {
                let mut d = SplitBufferSizeLayoutV8InspectorSessionInspectable::__front_spare(
                    this as *const SplitBufferSizeLayoutV8InspectorSessionInspectable,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_v8_inspector_session_inspectable(
                    SplitBufferSizeLayoutV8InspectorSessionInspectable::begin(
                        this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
                    ),
                    end,
                    SplitBufferSizeLayoutV8InspectorSessionInspectable::begin(
                        this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
                    )
                    .offset(d.wrapping_neg()),
                );
                SplitBufferSizeLayoutV8InspectorSessionInspectable::__set_valid_range(
                    this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
                    SplitBufferSizeLayoutV8InspectorSessionInspectable::begin(
                        this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(SplitBufferSizeLayoutV8InspectorSessionInspectable::capacity(
                        this as *const SplitBufferSizeLayoutV8InspectorSessionInspectable,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *SplitBufferSizeLayoutV8InspectorSessionInspectable::__get_allocator(
                            this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable
                        )
                    )
                );
                Self::__construct_at_end_ptr_move_iterator(
                    &raw mut t,
                    move_iterator::<
                        *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                    >::new(SplitBufferSizeLayoutV8InspectorSessionInspectable::begin(
                        this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
                    )),
                    move_iterator::<
                        *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
                    >::new(end),
                );
                SplitBufferSizeLayoutV8InspectorSessionInspectable::__swap_without_allocator(
                    this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
                    &raw mut t.base,
                );
            }
        }
        AllocatorTraitsV8InspectorSessionInspectable::construct::<
            unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
            *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
            (),
            false,
            (),
            (),
            false,
        >(
            *SplitBufferSizeLayoutV8InspectorSessionInspectable::__get_allocator(
                this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
            ),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutV8InspectorSessionInspectable::__set_sentinel(
            this as *mut SplitBufferSizeLayoutV8InspectorSessionInspectable,
            end,
        );
    }
}

impl __split_buffer<unique_ptr<SearchMatch, default_delete<SearchMatch>>> {
    #[inline]
    pub unsafe fn clear_search_match(this: *mut Self) {
        Self::__destruct_at_end_search_match(
            this,
            SplitBufferSizeLayoutSearchMatch::begin(this as *mut SplitBufferSizeLayoutSearchMatch),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_search_match(
        this: *mut Self,
        __new_last: *mut unique_ptr<SearchMatch, default_delete<SearchMatch>>,
    ) {
        Self::__destruct_at_end_with_false_type_search_match(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_search_match(
        this: *mut Self,
        __new_last: *mut unique_ptr<SearchMatch, default_delete<SearchMatch>>,
        p2: false_type,
    ) {
        let mut end = SplitBufferSizeLayoutSearchMatch::end(this as *mut SplitBufferSizeLayoutSearchMatch);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            AllocatorTraitsSearchMatch::destroy_search_match(
                *SplitBufferSizeLayoutSearchMatch::__get_allocator(this as *mut SplitBufferSizeLayoutSearchMatch),
                end,
            );
        }
        SplitBufferSizeLayoutSearchMatch::__set_sentinel(this as *mut SplitBufferSizeLayoutSearchMatch, end);
    }

    #[inline]
    pub unsafe fn destroy_search_match(this: *mut Self) {
        Self::clear_search_match(this);
        if !SplitBufferSizeLayoutSearchMatch::__front_cap(this as *mut SplitBufferSizeLayoutSearchMatch).is_null() {
            AllocatorTraitsSearchMatch::deallocate::<unique_ptr<SearchMatch, default_delete<SearchMatch>>>(
                SplitBufferSizeLayoutSearchMatch::__get_allocator(this as *mut SplitBufferSizeLayoutSearchMatch),
                SplitBufferSizeLayoutSearchMatch::__front_cap(this as *mut SplitBufferSizeLayoutSearchMatch),
                SplitBufferSizeLayoutSearchMatch::capacity(this as *const SplitBufferSizeLayoutSearchMatch),
            );
        }
    }
}

impl __split_buffer<unique_ptr<Domain, default_delete<Domain>>> {
    #[inline]
    pub unsafe fn clear_domain(this: *mut Self) {
        Self::__destruct_at_end_domain(
            this,
            SplitBufferSizeLayoutDomain::begin(this as *mut SplitBufferSizeLayoutDomain),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_domain(
        this: *mut Self,
        __new_last: *mut unique_ptr<Domain, default_delete<Domain>>,
    ) {
        Self::__destruct_at_end_with_false_type_domain(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_domain(
        this: *mut Self,
        __new_last: *mut unique_ptr<Domain, default_delete<Domain>>,
        p2: false_type,
    ) {
        let mut end = SplitBufferSizeLayoutDomain::end(this as *mut SplitBufferSizeLayoutDomain);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            AllocatorTraitsDomain::destroy_domain(
                *SplitBufferSizeLayoutDomain::__get_allocator(this as *mut SplitBufferSizeLayoutDomain),
                end,
            );
        }
        SplitBufferSizeLayoutDomain::__set_sentinel(this as *mut SplitBufferSizeLayoutDomain, end);
    }

    #[inline]
    pub unsafe fn destroy_domain(this: *mut Self) {
        Self::clear_domain(this);
        if !SplitBufferSizeLayoutDomain::__front_cap(this as *mut SplitBufferSizeLayoutDomain).is_null() {
            AllocatorTraitsDomain::deallocate::<unique_ptr<Domain, default_delete<Domain>>>(
                SplitBufferSizeLayoutDomain::__get_allocator(this as *mut SplitBufferSizeLayoutDomain),
                SplitBufferSizeLayoutDomain::__front_cap(this as *mut SplitBufferSizeLayoutDomain),
                SplitBufferSizeLayoutDomain::capacity(this as *const SplitBufferSizeLayoutDomain),
            );
        }
    }
}

impl SplitBufferFnAllocator {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            SplitBufferSizeLayoutFnAllocator::begin(this as *mut SplitBufferSizeLayoutFnAllocator),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(
        this: *mut Self,
        __new_last: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(
        this: *mut Self,
        __new_last: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
        p2: false_type,
    ) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        SplitBufferSizeLayoutFnAllocator::__set_sentinel(this as *mut SplitBufferSizeLayoutFnAllocator, end);
    }

    #[inline]
    pub unsafe fn new(
        mut __cap: usize,
        __start: usize,
        __a: allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> Self {
        let mut this = Self { base: SplitBufferSizeLayoutFnAllocator::new(__a) };
        if __cap > 0 {
            let allocation = __allocate_at_least_mut_fn(
                SplitBufferSizeLayoutFnAllocator::__get_allocator(
                    &raw mut this as *mut SplitBufferSizeLayoutFnAllocator,
                ),
                __cap,
            );
            SplitBufferSizeLayoutFnAllocator::__set_data(
                &raw mut this as *mut SplitBufferSizeLayoutFnAllocator,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin =
            SplitBufferSizeLayoutFnAllocator::__front_cap(&raw mut this as *mut SplitBufferSizeLayoutFnAllocator)
                .add(__start);
        SplitBufferSizeLayoutFnAllocator::__set_valid_range(
            &raw mut this as *mut SplitBufferSizeLayoutFnAllocator,
            begin,
            begin,
        );
        SplitBufferSizeLayoutFnAllocator::__set_capacity(&raw mut this as *mut SplitBufferSizeLayoutFnAllocator, __cap);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        if !SplitBufferSizeLayoutFnAllocator::__front_cap(this as *mut SplitBufferSizeLayoutFnAllocator).is_null() {
            allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>>::deallocate_fn(
                SplitBufferSizeLayoutFnAllocator::__get_allocator(this as *mut SplitBufferSizeLayoutFnAllocator),
                SplitBufferSizeLayoutFnAllocator::__front_cap(this as *mut SplitBufferSizeLayoutFnAllocator),
                SplitBufferSizeLayoutFnAllocator::capacity(this as *const SplitBufferSizeLayoutFnAllocator),
            );
        }
    }
}

pub type SplitBufferConstructTransactionFn = SplitBufferConstructTransaction<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<*mut PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    SplitBufferAllocator<
        *mut PairFn_3<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    >,
>;
