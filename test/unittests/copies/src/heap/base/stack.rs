// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.h

use crate::src::base::platform::mutex::MutexGuard;
use crate::src::copies::lib::map::{__map_iterator_cf98, map_i32_Segment, op_ne___map_iterator_cf98_ref};
use crate::src::heap::base::stack::{Stack, Stack_Segment};
use crate::test_::unittests::copies::lib::__utility::pair::{
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_39c06,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_4538f,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_4d703,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_61fcd,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_6ad26,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_7dff6,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_8a5c3,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_0183a,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_48cd4,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_4f305,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9d0f7,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_ab6e3,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_b6b7b,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_e1e1e, __Cr_pair_i32_Lambda_ptr_4c677,
    __Cr_pair_i32_Lambda_ptr_54fa1, __Cr_pair_i32_Lambda_ptr_5a888, __Cr_pair_i32_Lambda_ptr_a5b87,
    __Cr_pair_i32_Lambda_ptr_cabd9, __Cr_pair_i32_Lambda_ptr_cfd65, __Cr_pair_i32_Lambda_ptr_d3a69,
};
use crate::test_::unittests::copies::src::heap::local_heap::{
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_217b8,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_22203,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_31451,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_393ed,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_406ec,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4b066,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_5a84f,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_915f8,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_aa28c,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_abec7,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_b11be,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_cbd8d,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_e1fd5,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_eaed0,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f112d,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f4a37,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_fc8f9,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff,
};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::MarkingVerifierTest_VerifyMarking_Lambda;

impl Stack {
    // Push callee-saved registers to the stack, set the stack marker to the
    // current stack top and invoke the callback.
    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_ef517(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_2cf31),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_13e33(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3dd8b),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_43c6a(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_a9e69),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_ab49d(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_9a7e5),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_155d4(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_006d6),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_b8dfe(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_30c31),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_94cdf(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_ab2b5),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_86207(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_e1fd5,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_0acdb),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_ca19f(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4b066,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_60f96),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_3c6f4(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_31451,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_65ac2),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_3a550(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f4a37,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_bd30e),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_24267(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_393ed,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3cac9),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_0dde8(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_abec7,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_d8fcb),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_b7ae7(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_cbd8d,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3ed4e),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_813e3(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f112d,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_742ad),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_86ed2(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_b11be,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_7f554),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_2fd94(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_fc8f9,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_709c4),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_21539(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_915f8,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_ffbe2),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_423c0(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_217b8,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_8355f),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_03faf(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_aa28c,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_855c2),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_1e547(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_5a84f,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_23891),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_ee804(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_22203,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_d61db),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_506f7(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_406ec,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_07afa),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_a9f3a(
        this: *mut Self,
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_eaed0,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_856e8),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_2b9ab(
        this: *mut Self,
        mut callback: MarkingVerifierTest_VerifyMarking_Lambda,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_503ec),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_4bdae(
        this: *mut Self,
        thread: i32,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_d3a69::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_f4f05),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_8fb98(
        this: *mut Self,
        thread: i32,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_a5b87::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_f70a7),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_8a197(
        this: *mut Self,
        thread: i32,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_4c677::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_78ab6),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_7e5f6(
        this: *mut Self,
        thread: i32,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_54fa1::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_2f585),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_68443(
        this: *mut Self,
        thread: i32,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_cabd9::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_dcea1),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_9b528(
        this: *mut Self,
        thread: i32,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_cfd65::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_1e499),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_a6a7e(
        this: *mut Self,
        thread: i32,
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_5a888::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_1b0bf),
        );
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_2cf31(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3dd8b(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_a9e69(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_9a7e5(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_006d6(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_30c31(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_ab2b5(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_0acdb(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_e1fd5;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_e1fd5::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_60f96(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4b066;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4b066::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_65ac2(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_31451;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_31451::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_bd30e(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f4a37;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f4a37::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3cac9(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_393ed;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_393ed::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_d8fcb(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_abec7;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_abec7::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3ed4e(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_cbd8d;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_cbd8d::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_742ad(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f112d;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_f112d::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_7f554(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_b11be;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_b11be::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_709c4(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_fc8f9;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_fc8f9::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_ffbe2(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_915f8;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_915f8::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_8355f(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_217b8;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_217b8::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_855c2(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_aa28c;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_aa28c::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_23891(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_5a84f;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_5a84f::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_d61db(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_22203;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_22203::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_07afa(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_406ec;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_406ec::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_856e8(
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_eaed0;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_eaed0::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_503ec(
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
        let callback = argument as *mut MarkingVerifierTest_VerifyMarking_Lambda;
        MarkingVerifierTest_VerifyMarking_Lambda::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_f70a7(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_a5b87);
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_39c06(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33 =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_ab6e3(&raw mut parts);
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
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33::call(*callback);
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
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_1e499(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_cfd65);
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_6ad26(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_48cd4(&raw mut parts);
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
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff::call(*callback);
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
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_2f585(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_54fa1);
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_4538f(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_e1e1e(&raw mut parts);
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
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d::call(*callback);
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
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_78ab6(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_4c677);
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_8a5c3(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6 =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_0183a(&raw mut parts);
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
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6::call(*callback);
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
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_f4f05(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_d3a69);
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_4d703(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78 =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9d0f7(&raw mut parts);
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
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78::call(*callback);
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
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_1b0bf(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_5a888);
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_61fcd(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_4f305(&raw mut parts);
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
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b::call(*callback);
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
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_dcea1(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_cabd9);
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_7dff6(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247 =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_b6b7b(&raw mut parts);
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
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247::call(*callback);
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
