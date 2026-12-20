// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque
// What libv8.so has in another form than lib/deque.rs, or alone.

use super::*;
use crate::lib::memory::{AllocatorTraitsIdleTask, AllocatorTraitsTask};
use crate::lib::utility::PairFn_3;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunnerNestability;

pub type DequeIteratorFn = __deque_iterator<
    PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

impl deque<PairDefaultForegroundTaskRunnerNestability> {
    #[inline]
    pub unsafe fn destroy_default_foreground_task_runner_nestability(this: *mut Self) {
        Self::clear_default_foreground_task_runner_nestability(this);
        let mut i = __split_buffer_pointer_layout::<*mut PairDefaultForegroundTaskRunnerNestability>::begin_mut(
            &raw mut (*this).__map.base,
        );
        let e = __split_buffer_pointer_layout::<*mut PairDefaultForegroundTaskRunnerNestability>::end(
            &raw mut (*this).__map.base,
        );
        while i != e {
            allocator_traits::<allocator<PairDefaultForegroundTaskRunnerNestability>>::deallocate::<
                PairDefaultForegroundTaskRunnerNestability,
            >(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        SplitBufferAllocator::<*mut PairDefaultForegroundTaskRunnerNestability>::destroy(&raw mut (*this).__map);
    }

    pub unsafe fn pop_front_default_foreground_task_runner_nestability(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<PairDefaultForegroundTaskRunnerNestability>>::destroy_pair_6_2::<
            DefaultForegroundTaskRunnerNestability,
        >(
            *a,
            (*__split_buffer_pointer_layout::<*mut PairDefaultForegroundTaskRunnerNestability>::begin_mut(
                &raw mut (*this).__map.base,
            )
            .add((*this).__start / 32))
            .add((*this).__start % 32),
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<32>(this, true);
    }

    #[inline]
    pub unsafe fn clear_default_foreground_task_runner_nestability(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::begin_mut::<32>(this);
        let e = Self::end_mut::<32>(this);
        while !eq::<PairDefaultForegroundTaskRunnerNestability>(i, e) {
            allocator_traits::<allocator<PairDefaultForegroundTaskRunnerNestability>>::destroy_pair_6_2::<
                DefaultForegroundTaskRunnerNestability,
            >(*a, i.deref());
            __deque_iterator::<
                PairDefaultForegroundTaskRunnerNestability,
                *mut PairDefaultForegroundTaskRunnerNestability,
                *mut *mut PairDefaultForegroundTaskRunnerNestability,
            >::inc::<32>(&raw mut i);
        }
        *Self::__size_mut(this) = 0;
        while __split_buffer_pointer_layout::<*mut PairDefaultForegroundTaskRunnerNestability>::size(
            &raw const (*this).__map.base,
        ) > 2
        {
            allocator_traits::<allocator<PairDefaultForegroundTaskRunnerNestability>>::deallocate::<
                PairDefaultForegroundTaskRunnerNestability,
            >(
                a,
                *SplitBufferAllocator::<*mut PairDefaultForegroundTaskRunnerNestability>::front(&raw mut (*this).__map),
                32,
            );
            SplitBufferAllocator::<*mut PairDefaultForegroundTaskRunnerNestability>::pop_front(&raw mut (*this).__map);
        }
        match __split_buffer_pointer_layout::<*mut PairDefaultForegroundTaskRunnerNestability>::size(
            &raw const (*this).__map.base,
        ) {
            1 => {
                (*this).__start = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start = 32;
            }
            _ => {}
        }
    }
}

impl deque<unique_ptr<IdleTask, default_delete<IdleTask>>> {
    #[inline]
    pub unsafe fn destroy_idle_task(this: *mut Self) {
        Self::clear_idle_task(this);
        let mut i = __split_buffer_pointer_layout::<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>::begin_mut(
            &raw mut (*this).__map.base,
        );
        let e = __split_buffer_pointer_layout::<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>::end(
            &raw mut (*this).__map.base,
        );
        while i != e {
            AllocatorTraitsIdleTask::deallocate::<unique_ptr<IdleTask, default_delete<IdleTask>>>(
                Self::__alloc(this),
                *i,
                64,
            );
            i = i.add(1);
        }
        SplitBufferAllocator::<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>::destroy(&raw mut (*this).__map);
    }

    pub unsafe fn pop_front_idle_task(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        AllocatorTraitsIdleTask::destroy_idle_task(
            *a,
            (*__split_buffer_pointer_layout::<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>::begin_mut(
                &raw mut (*this).__map.base,
            )
            .add((*this).__start / 64))
            .add((*this).__start % 64),
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<64>(this, true);
    }

    #[inline]
    pub unsafe fn clear_idle_task(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::begin_mut::<64>(this);
        let e = Self::end_mut::<64>(this);
        while !eq::<unique_ptr<IdleTask, default_delete<IdleTask>>>(i, e) {
            AllocatorTraitsIdleTask::destroy_idle_task(*a, i.deref());
            DequeIteratorIdleTask::inc::<64>(&raw mut i);
        }
        *Self::__size_mut(this) = 0;
        while __split_buffer_pointer_layout::<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>::size(
            &raw const (*this).__map.base,
        ) > 2
        {
            AllocatorTraitsIdleTask::deallocate::<unique_ptr<IdleTask, default_delete<IdleTask>>>(
                a,
                *SplitBufferAllocator::<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>::front(
                    &raw mut (*this).__map,
                ),
                64,
            );
            SplitBufferAllocator::<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>::pop_front(
                &raw mut (*this).__map,
            );
        }
        match __split_buffer_pointer_layout::<*mut unique_ptr<IdleTask, default_delete<IdleTask>>>::size(
            &raw const (*this).__map.base,
        ) {
            1 => {
                (*this).__start = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start = 64;
            }
            _ => {}
        }
    }
}

impl deque<unique_ptr<Task, default_delete<Task>>> {
    #[inline]
    pub unsafe fn destroy_task(this: *mut Self) {
        Self::clear_task(this);
        let mut i = __split_buffer_pointer_layout::<*mut unique_ptr<Task, default_delete<Task>>>::begin_mut(
            &raw mut (*this).__map.base,
        );
        let e = __split_buffer_pointer_layout::<*mut unique_ptr<Task, default_delete<Task>>>::end(
            &raw mut (*this).__map.base,
        );
        while i != e {
            AllocatorTraitsTask::deallocate::<unique_ptr<Task, default_delete<Task>>>(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        SplitBufferAllocator::<*mut unique_ptr<Task, default_delete<Task>>>::destroy(&raw mut (*this).__map);
    }

    pub unsafe fn pop_front_task(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        AllocatorTraitsTask::destroy_task(
            *a,
            (*__split_buffer_pointer_layout::<*mut unique_ptr<Task, default_delete<Task>>>::begin_mut(
                &raw mut (*this).__map.base,
            )
            .add((*this).__start / 64))
            .add((*this).__start % 64),
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<64>(this, true);
    }

    #[inline]
    pub unsafe fn clear_task(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::begin_mut::<64>(this);
        let e = Self::end_mut::<64>(this);
        while !eq::<unique_ptr<Task, default_delete<Task>>>(i, e) {
            AllocatorTraitsTask::destroy_task(*a, i.deref());
            DequeIteratorTask::inc::<64>(&raw mut i);
        }
        *Self::__size_mut(this) = 0;
        while __split_buffer_pointer_layout::<*mut unique_ptr<Task, default_delete<Task>>>::size(
            &raw const (*this).__map.base,
        ) > 2
        {
            AllocatorTraitsTask::deallocate::<unique_ptr<Task, default_delete<Task>>>(
                a,
                *SplitBufferAllocator::<*mut unique_ptr<Task, default_delete<Task>>>::front(&raw mut (*this).__map),
                64,
            );
            SplitBufferAllocator::<*mut unique_ptr<Task, default_delete<Task>>>::pop_front(&raw mut (*this).__map);
        }
        match __split_buffer_pointer_layout::<*mut unique_ptr<Task, default_delete<Task>>>::size(
            &raw const (*this).__map.base,
        ) {
            1 => {
                (*this).__start = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start = 64;
            }
            _ => {}
        }
    }
}
