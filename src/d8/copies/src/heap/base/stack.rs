// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.h

use crate::src::d8::copies::src::heap::local_heap::{
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_05db6,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_159f7,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_72d29,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_ad24c,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_bdc04,
};
use crate::src::heap::base::stack::Stack;

impl Stack {
    // Push callee-saved registers to the stack, set the stack marker to the
    // current stack top and invoke the callback.
    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_2a4d8(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_159f7,
    ) {
        let _callback = rt::guard(&raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_2b361),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_7d9c8(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_bdc04,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_ac7da),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_f34fb(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_72d29,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_7c9b8),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_c2f05(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_ad24c,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_c89a7),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_944a6(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_05db6,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_63ab5),
        );
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_2b361(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_159f7;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_159f7::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_ac7da(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_bdc04;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_bdc04::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_7c9b8(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_72d29;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_72d29::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_c89a7(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_ad24c;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_ad24c::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_63ab5(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_05db6;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_05db6::call(callback);
        (*stack).current_segment_ = previous_segment;
    }
}
