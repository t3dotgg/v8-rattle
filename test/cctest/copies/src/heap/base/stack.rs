// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.h

use crate::src::base::platform::mutex::MutexGuard;
use crate::src::copies::lib::map::{__map_iterator_cf98, map_i32_Segment, op_ne___map_iterator_cf98_ref};
use crate::src::heap::base::stack::{Stack, Stack_Segment};
use crate::test_::cctest::copies::lib::__utility::pair::{
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_98bd0,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9c148,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9be69,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_f8604, __Cr_pair_i32_Lambda_ptr_62c7c,
    __Cr_pair_i32_Lambda_ptr_9e57d,
};
use crate::test_::cctest::copies::src::heap::local_heap::LocalHeap_ExecuteWhileParked_Lambda_Lambda;
use crate::test_::cctest::test_api::ApiTestFuzzer_ContextSwitch_Lambda;

impl Stack {
    // Push callee-saved registers to the stack, set the stack marker to the
    // current stack top and invoke the callback.
    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_390b9(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda_Lambda,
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
        mut callback: LocalHeap_ExecuteWhileParked_Lambda_Lambda,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_62c7c::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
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
        let mut info = __Cr_pair_i32_Lambda_ptr_9e57d::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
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
        let callback = argument as *mut LocalHeap_ExecuteWhileParked_Lambda_Lambda;
        LocalHeap_ExecuteWhileParked_Lambda_Lambda::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_246be(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_62c7c);
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9c148(&raw mut parts);
        let callback: *mut *mut LocalHeap_ExecuteWhileParked_Lambda_Lambda =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_f8604(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda_Lambda::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_415c5(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_9e57d);
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_98bd0(&raw mut parts);
        let callback: *mut *mut ApiTestFuzzer_ContextSwitch_Lambda =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9be69(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        ApiTestFuzzer_ContextSwitch_Lambda::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
            }
        }
    }
}
