// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.h

use crate::lib::__tree::{__tree_iterator_50e4, __tree_node_cc8f};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_pair_i32_Lambda_ptr_62c7c, pair};
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_i32_Segment};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::heap::base::stack::{Stack, Stack_Segment};
use crate::src::heap::local_heap::LocalHeap_ExecuteWhileParked_Lambda;
use crate::test_::cctest::cctest::StreamerThread_StartThreadForTaskAndJoin_Lambda;
use crate::test_::cctest::test_api::ApiTestFuzzer_ContextSwitch_Lambda;

impl Stack {
    /// Push callee-saved registers to the stack, set the stack marker to the
    /// current stack top and invoke the callback.
    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_390b9(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<StreamerThread_StartThreadForTaskAndJoin_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_9af5f),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_ffe29(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<StreamerThread_StartThreadForTaskAndJoin_Lambda>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_62c7c::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_246be),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_5d2b1(
        this: *mut Self,
        thread: i32,
        mut callback: ApiTestFuzzer_ContextSwitch_Lambda,
    ) {
        let mut info =
            pair::<i32, *mut ApiTestFuzzer_ContextSwitch_Lambda>::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_415c5),
        );
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_9af5f(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback =
            argument as *mut LocalHeap_ExecuteWhileParked_Lambda<StreamerThread_StartThreadForTaskAndJoin_Lambda>;
        LocalHeap_ExecuteWhileParked_Lambda::<StreamerThread_StartThreadForTaskAndJoin_Lambda>::internal_call_63237(
            callback,
        );
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_246be(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_62c7c);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<StreamerThread_StartThreadForTaskAndJoin_Lambda>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<StreamerThread_StartThreadForTaskAndJoin_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<StreamerThread_StartThreadForTaskAndJoin_Lambda>::internal_call_63237(
            *callback,
        );
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_415c5(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut pair<i32, *mut ApiTestFuzzer_ContextSwitch_Lambda>);
        let thread = __Cr_get_T_610_8d36b::<i32, *mut ApiTestFuzzer_ContextSwitch_Lambda>(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<i32, *mut ApiTestFuzzer_ContextSwitch_Lambda>(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        ApiTestFuzzer_ContextSwitch_Lambda::call(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }
}
