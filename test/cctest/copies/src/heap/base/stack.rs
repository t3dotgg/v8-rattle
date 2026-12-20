// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.h

use crate::lib::map::{MapStackSegment, __map_iterator, ne};
use crate::lib::tree::{TreeIteratorStackSegment, TreeNodeStackSegment};
use crate::lib::utility::{PairI32ExecuteWhileParkedClosure_9, pair};
use crate::src::base::platform::platform;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::heap::base::stack::{Stack, StackSegment};
use crate::src::heap::local_heap::ExecuteWhileParkedClosure;
use crate::test_::cctest::cctest::StartThreadForTaskAndJoinClosure;
use crate::test_::cctest::test_api::ContextSwitchClosure;

impl Stack {
    /// Push callee-saved registers to the stack, set the stack marker to the
    /// current stack top and invoke the callback.
    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_14(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_14),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_14(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_9::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_14),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_context_switch_closure(
        this: *mut Self,
        thread: i32,
        mut callback: ContextSwitchClosure,
    ) {
        let mut info = pair::<i32, *mut ContextSwitchClosure>::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_context_switch_closure),
        );
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_14(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>;
        ExecuteWhileParkedClosure::<StartThreadForTaskAndJoinClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_14(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_9 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_9);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<StartThreadForTaskAndJoinClosure>::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_context_switch_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let pair { first: thread, second: callback } = *(argument as *mut pair<i32, *mut ContextSwitchClosure>);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ContextSwitchClosure::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }
}
