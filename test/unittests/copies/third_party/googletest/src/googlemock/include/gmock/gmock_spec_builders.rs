// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_function_7c2b3, __Cr_function_8eaa9, __Cr_function_fn_0dc22, __Cr_function_fn_1027a,
    __Cr_function_fn_28431, __Cr_function_fn_3eedd, __Cr_function_fn_5b4b3, __Cr_function_fn_83133,
    __Cr_function_fn_8b189, __Cr_function_fn_96194, __Cr_function_fn_ccfbc, __Cr_function_fn_d0930,
    __Cr_function_fn_d6036, __Cr_function_fn_e17d7, __policy_storage,
};
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_92fb3, reverse_iterator, reverse_iterator_6255};
use crate::lib::__iterator::wrap_iter::{__wrap_iter, op_eq_194};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_IdleTask};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_Expectation_9f63};
use crate::lib::__vector::vector::{vector_const_void_ptr, vector_shared_ptr_ExpectationBase};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
};
use crate::lib::tuple::{
    __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_01b8, tuple_0804, tuple_122e, tuple_6c30, tuple_FunctionRef_fn,
    tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_u32,
    tuple_Matcher_Isolate_ptr_Matcher_u32, tuple_Matcher_Node_ptr_829d, tuple_Matcher_Node_ptr_c7d4,
    tuple_Matcher_Node_ptr_fb6a, tuple_Node_ptr_458a, tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr_u32, tuple_b8cb,
    tuple_fe2e, tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_e724,
};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_2be08,
    __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_44c25,
    __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_45348,
    __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_4b418,
    __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_946b0,
    __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_a3b1e,
    __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_ed03a,
    __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_ef07c,
};
use crate::test_::unittests::copies::lib::tuple::{
    make_tuple_Matcher_GCConfig, make_tuple_Matcher_Isolate_ptr_Matcher_u32, make_tuple_Matcher_Node_ptr_41fb,
    make_tuple_Matcher_Node_ptr_5dd3, make_tuple_Matcher_f64, make_tuple_Matcher_usize, make_tuple_a29b,
    make_tuple_e74e, make_tuple_f8b0,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    A_0400, A_8414, A_cd09, A_dd2d, A_tuple_GCConfig_ref, A_tuple_Isolate_ptr_ref, A_tuple_Isolate_ptr_u32_ref,
    A_tuple_Node_ptr_Node_ptr_ref, A_tuple_Node_ptr_ref, A_tuple_f64_ref, A_tuple_ref, A_tuple_usize_ref,
    ExplainMatchFailureTupleTo_0c42, ExplainMatchFailureTupleTo_24d5, ExplainMatchFailureTupleTo_26b6,
    ExplainMatchFailureTupleTo_3821, ExplainMatchFailureTupleTo_4b92, ExplainMatchFailureTupleTo_7b27,
    ExplainMatchFailureTupleTo_7da7, ExplainMatchFailureTupleTo_9674, ExplainMatchFailureTupleTo_a85c,
    ExplainMatchFailureTupleTo_a867, ExplainMatchFailureTupleTo_c21f, ExplainMatchFailureTupleTo_d8f4,
    ExplainMatchFailureTupleTo_tuple_Matcher_f64_tuple_f64, ExplainMatchFailureTupleTo_tuple_Matcher_usize_tuple_usize,
    TupleMatches_03ee, TupleMatches_04b0, TupleMatches_1cef, TupleMatches_2769, TupleMatches_4746, TupleMatches_7a34,
    TupleMatches_8f64, TupleMatches_b311, TupleMatches_b9ae,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrint_4dd3, UniversalPrint_61c5, UniversalPrint_82ca, UniversalPrint_ad59, UniversalPrint_c872,
    UniversalPrint_tuple, UniversalPrint_tuple_Isolate_ptr_Local_Object, UniversalPrint_tuple_Isolate_ptr_u32,
    UniversalPrint_tuple_Node_ptr_Node_ptr, UniversalPrint_tuple_Node_ptr_Node_ptr_u32, UniversalPrint_tuple_f64,
    UniversalPrint_tuple_usize,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, DefaultValue, DefaultValue_void, DoDefault, DoDefaultAction, OnceAction, OnceAction_fn,
    testing_Action_fn_1387d, testing_Action_fn_558c8, testing_Action_fn_724bb, testing_Action_fn_800e0,
    testing_Action_fn_ac04e, testing_Action_fn_b56b2, testing_Action_fn_c55fc, testing_Action_fn_dd7b1,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PrintIfNotEmpty, StringMatchResultListener, TupleMatches,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, ExpectationBase, ExpectationSet, FunctionMocker, FunctionMocker_vtable, Mock, MockSpec,
    PrintAsActionResult, Sequence, TypedExpectation_ActionAdaptor, TypedExpectation_fn_ActionAdaptor,
    UntypedFunctionMockerBase, UntypedFunctionMockerBase_FailureCleanupHandler,
    UntypedFunctionMockerBase_UninterestingCallCleanupHandler, UntypedOnCallSpecBase, internal_MockSpec_fn_079f7,
    internal_MockSpec_fn_75dfe, internal_MockSpec_fn_a2b42, internal_MockSpec_fn_a9d77, internal_MockSpec_fn_af0de,
    internal_OnCallSpec_fn_171b6, internal_OnCallSpec_fn_3a1ff, internal_OnCallSpec_fn_52142,
    internal_OnCallSpec_fn_68677, internal_OnCallSpec_fn_73fad, internal_OnCallSpec_fn_75868,
    internal_OnCallSpec_fn_80b09, internal_OnCallSpec_fn_88a5d, internal_OnCallSpec_fn_8a91a,
    internal_OnCallSpec_fn_8ce2f, internal_OnCallSpec_fn_8da9f, internal_OnCallSpec_fn_973a4,
    internal_OnCallSpec_fn_a8351, internal_OnCallSpec_fn_ae9c5, internal_OnCallSpec_fn_b8747,
    internal_OnCallSpec_fn_c77c6, internal_OnCallSpec_fn_e6235, internal_OnCallSpec_fn_ee30a,
    internal_OnCallSpec_fn_ef10f, internal_OnCallSpec_fn_f178b, internal_OnCallSpec_fn_f1aeb,
    internal_OnCallSpec_fn_f3915, internal_OnCallSpec_fn_fd7a1, internal_TypedExpectation_fn_0a38c,
    internal_TypedExpectation_fn_288ca, internal_TypedExpectation_fn_2d598, internal_TypedExpectation_fn_2de1a,
    internal_TypedExpectation_fn_3916f, internal_TypedExpectation_fn_4099d, internal_TypedExpectation_fn_40b6e,
    internal_TypedExpectation_fn_466db, internal_TypedExpectation_fn_4ad7a, internal_TypedExpectation_fn_51e9f,
    internal_TypedExpectation_fn_73b12, internal_TypedExpectation_fn_93854, internal_TypedExpectation_fn_94e9d,
    internal_TypedExpectation_fn_a107c, internal_TypedExpectation_fn_bd0b6, internal_TypedExpectation_fn_d81f1,
    internal_TypedExpectation_fn_e2b09, internal_TypedExpectation_fn_e88a1, internal_TypedExpectation_fn_ee164,
    internal_TypedExpectation_fn_ee398, internal_TypedExpectation_fn_f1f5f, internal_TypedExpectation_fn_f9d31,
    internal_TypedExpectation_fn_feda6, internal_TypedExpectation_fn_vtable_0ae26,
    internal_TypedExpectation_fn_vtable_0f1d4, internal_TypedExpectation_fn_vtable_30280,
    internal_TypedExpectation_fn_vtable_518df, internal_TypedExpectation_fn_vtable_60595,
    internal_TypedExpectation_fn_vtable_874ee, internal_TypedExpectation_fn_vtable_93ec3,
    internal_TypedExpectation_fn_vtable_a762a, internal_TypedExpectation_fn_vtable_b76f9,
    internal_TypedExpectation_fn_vtable_bf4d5, internal_TypedExpectation_fn_vtable_c252d,
    internal_TypedExpectation_fn_vtable_c2567, internal_TypedExpectation_fn_vtable_ea8f3,
    internal_TypedExpectation_fn_vtable_f7de6, internal_TypedExpectation_fn_vtable_ffc62, kAllow, kWarn,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Assert, kInfo, kWarning,
};
use crate::third_party::googletest::src::googlemock::src::gmock_cardinalities::{AtLeast, Exactly};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::{Log, LogIsVisible};
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::{
    LogWithLocation, g_gmock_implicit_sequence, g_gmock_mutex,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, Matcher, MatcherBase, MatcherBase_tuple_EmbedderStackState_ref,
    MatcherBase_tuple_GCConfig_ref, MatcherBase_tuple_Isolate_ptr_ref, MatcherBase_tuple_Node_ptr_ref,
    MatcherBase_tuple_f64_ref, MatcherBase_tuple_usize_ref, Matcher_FunctionRef_fn,
    Matcher_tuple_EmbedderStackState_ref, Matcher_tuple_GCConfig_ref, Matcher_tuple_Isolate_ptr_ref,
    Matcher_tuple_Node_ptr_ref, Matcher_tuple_f64_ref, Matcher_tuple_usize_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    internal_UniversalPrint_T_ostream_ptr_1190_27115, internal_UniversalPrint_T_ostream_ptr_1190_78cab,
    internal_UniversalPrinter_13655, internal_UniversalPrinter_b752d,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestMutexLock, MutexBase, ThreadLocal,
};
use crate::third_party::googletest::src::googletest::src::gtest_port::FormatFileLocation;
use rt::offset_of;

impl internal_OnCallSpec_fn_75868 {
    #[inline]
    pub unsafe fn internal_dtor_c1c7f(this: *mut Self) {
        Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_dtor_45d1f(&raw mut (*this).action_);
        Matcher_tuple_Isolate_ptr_ref::testing_dtor_15daf(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<*mut Isolate>>::__Cr_dtor_1f48e(&raw mut (*this).matchers_);
    }

    /// Constructs an OnCallSpec object from the information inside
    /// the parenthesis of an ON_CALL() statement.
    #[inline]
    pub unsafe fn ctor_tuple_Matcher_Isolate_ptr_ref(
        this: *mut Self,
        a_file: *const i8,
        a_line: i32,
        matchers: *const __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
    ) {
        *(this as *mut UntypedOnCallSpecBase) = UntypedOnCallSpecBase::new(a_file, a_line);
        (*this).matchers_ = __Cr_tuple_39ed7::<Matcher<*mut Isolate>>::new_tuple_Matcher_Isolate_ptr_ref(matchers);
        A_tuple_Isolate_ptr_ref(&raw mut (*this).extra_matcher_);
        (*this).action_ = Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_new_41598();
    }

    /// Implements the .WillByDefault() clause.
    #[inline]
    pub unsafe fn internal_WillByDefault_Action_fn_ref_584c2(
        this: *mut Self,
        action: *const Action<__Cr_function_8eaa9<*mut Isolate>>,
    ) -> *mut Self {
        {
            rt::temp!(t_1, basic_string<i8>);
            let a_2 = ((*this).base.last_clause_ as i32) < UntypedOnCallSpecBase::kWillByDefault as i32;
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c".WillByDefault() must appear exactly once in an ON_CALL().".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let a_3 = t_1.live() as *const basic_string<i8>;
            (*this).base.ExpectSpecProperty(a_2, a_3);
        }
        (*this).base.last_clause_ = UntypedOnCallSpecBase::kWillByDefault;
        {
            rt::temp!(t_4, basic_string<i8>);
            let a_5 = !Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_IsDoDefault_const_5e369(action);
            <basic_string<i8>>::ctor_0(
                t_4.p(),
                c"DoDefault() cannot be used in ON_CALL().".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let a_6 = t_4.live() as *const basic_string<i8>;
            (*this).base.ExpectSpecProperty(a_5, a_6);
        }
        Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_op_assign_Action_fn_ref_eed40(
            &raw mut (*this).action_,
            action,
        );
        this
    }
}

impl internal_OnCallSpec_fn_c77c6 {
    #[inline]
    pub unsafe fn internal_dtor_0eec3(this: *mut Self) {
        Action::<__Cr_function_fn_0dc22>::testing_dtor_95dd8(&raw mut (*this).action_);
        Matcher::<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn>::testing_dtor_22cb9(
            &raw mut (*this).extra_matcher_,
        );
        __Cr_tuple_39ed7::<Matcher_FunctionRef_fn>::__Cr_dtor_27a83(&raw mut (*this).matchers_);
    }
}

impl internal_OnCallSpec_fn_f1aeb {
    #[inline]
    pub unsafe fn internal_dtor_2426f(this: *mut Self) {
        Action::<__Cr_function_7c2b3<*const i8>>::testing_dtor_42f62(&raw mut (*this).action_);
        Matcher::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::testing_dtor_7cfb9(&raw mut (*this).extra_matcher_);
    }
}

impl internal_OnCallSpec_fn_8a91a {
    #[inline]
    pub unsafe fn internal_dtor_81640(this: *mut Self) {
        testing_Action_fn_ac04e::testing_dtor_3f5d9(&raw mut (*this).action_);
        Matcher::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::testing_dtor_7cfb9(&raw mut (*this).extra_matcher_);
    }
}

impl internal_OnCallSpec_fn_68677 {
    #[inline]
    pub unsafe fn internal_dtor_b9861(this: *mut Self) {
        testing_Action_fn_1387d::dtor(&raw mut (*this).action_);
        Matcher::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::testing_dtor_7cfb9(&raw mut (*this).extra_matcher_);
    }
}

impl internal_OnCallSpec_fn_ee30a {
    #[inline]
    pub unsafe fn internal_dtor_08c1b(this: *mut Self) {
        Action::<__Cr_function_7c2b3<usize>>::testing_dtor_83bee(&raw mut (*this).action_);
        Matcher::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::testing_dtor_7cfb9(&raw mut (*this).extra_matcher_);
    }
}

impl internal_OnCallSpec_fn_b8747 {
    #[inline]
    pub unsafe fn internal_dtor_f476a(this: *mut Self) {
        Action::<__Cr_function_fn_ccfbc>::testing_dtor_e9d4e(&raw mut (*this).action_);
        Matcher::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::testing_dtor_7babf(
            &raw mut (*this).extra_matcher_,
        );
        tuple_b8cb::__Cr_dtor_51975(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, a_file: *const i8, a_line: i32, matchers: *const tuple_b8cb) {
        *(this as *mut UntypedOnCallSpecBase) = UntypedOnCallSpecBase::new(a_file, a_line);
        (*this).matchers_ = tuple_b8cb::new_tuple_b8cb_ref(matchers);
        A_dd2d(&raw mut (*this).extra_matcher_);
        (*this).action_ = Action::<__Cr_function_fn_ccfbc>::testing_new_2e823();
    }

    #[inline]
    pub unsafe fn internal_WillByDefault_Action_fn_ref_684ff(
        this: *mut Self,
        action: *const Action<__Cr_function_fn_ccfbc>,
    ) -> *mut Self {
        {
            rt::temp!(t_1, basic_string<i8>);
            let a_2 = ((*this).base.last_clause_ as i32) < UntypedOnCallSpecBase::kWillByDefault as i32;
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c".WillByDefault() must appear exactly once in an ON_CALL().".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let a_3 = t_1.live() as *const basic_string<i8>;
            (*this).base.ExpectSpecProperty(a_2, a_3);
        }
        (*this).base.last_clause_ = UntypedOnCallSpecBase::kWillByDefault;
        {
            rt::temp!(t_4, basic_string<i8>);
            let a_5 = !Action::<__Cr_function_fn_ccfbc>::testing_IsDoDefault_const_0754d(action);
            <basic_string<i8>>::ctor_0(
                t_4.p(),
                c"DoDefault() cannot be used in ON_CALL().".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let a_6 = t_4.live() as *const basic_string<i8>;
            (*this).base.ExpectSpecProperty(a_5, a_6);
        }
        Action::<__Cr_function_fn_ccfbc>::testing_op_assign_Action_fn_ref_9fc67(&raw mut (*this).action_, action);
        this
    }

    /// Returns true if and only if the given arguments match the matchers.
    #[inline]
    pub unsafe fn Matches_tuple_Isolate_ptr_Local_Object_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_Local_Object,
    ) -> bool {
        TupleMatches_7a34(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }
}

impl internal_OnCallSpec_fn_973a4 {
    #[inline]
    pub unsafe fn internal_dtor_fa4ea(this: *mut Self) {
        Action::<__Cr_function_fn_1027a>::testing_dtor_0e0f5(&raw mut (*this).action_);
        Matcher::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::testing_dtor_703be(
            &raw mut (*this).extra_matcher_,
        );
        tuple_0804::__Cr_dtor_07c65(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn Matches_tuple_Isolate_ptr_8b82_ref(this: *const Self, args: *const tuple_Isolate_ptr_8b82) -> bool {
        TupleMatches_8f64(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }
}

impl internal_OnCallSpec_fn_80b09 {
    #[inline]
    pub unsafe fn internal_dtor_68d73(this: *mut Self) {
        Action::<__Cr_function_fn_96194>::testing_dtor_770f1(&raw mut (*this).action_);
        Matcher_tuple_Isolate_ptr_ref::testing_dtor_15daf(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<*mut Isolate>>::__Cr_dtor_1f48e(&raw mut (*this).matchers_);
    }
}

impl internal_OnCallSpec_fn_e6235 {
    #[inline]
    pub unsafe fn internal_dtor_29fb2(this: *mut Self) {
        Action::<__Cr_function_fn_3eedd>::testing_dtor_aab37(&raw mut (*this).action_);
        Matcher::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::testing_dtor_e10b4(
            &raw mut (*this).extra_matcher_,
        );
        tuple_Matcher_Isolate_ptr_Matcher_u32::__Cr_dtor_8f14e(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn Matches_tuple_Isolate_ptr_u32_ref(this: *const Self, args: *const tuple_Isolate_ptr_u32) -> bool {
        TupleMatches_b9ae(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }
}

impl internal_OnCallSpec_fn_3a1ff {
    #[inline]
    pub unsafe fn internal_dtor_3bdb6(this: *mut Self) {
        testing_Action_fn_800e0::testing_dtor_9ebbe(&raw mut (*this).action_);
        Matcher_tuple_Node_ptr_ref::testing_dtor_861ee(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<*mut Node>>::__Cr_dtor_79d53(&raw mut (*this).matchers_);
    }
}

impl internal_OnCallSpec_fn_171b6 {
    #[inline]
    pub unsafe fn internal_dtor_c9dbc(this: *mut Self) {
        Action::<__Cr_function_fn_d0930>::testing_dtor_82107(&raw mut (*this).action_);
        Matcher::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::testing_dtor_7cfb9(&raw mut (*this).extra_matcher_);
    }
}

impl internal_OnCallSpec_fn_f178b {
    #[inline]
    pub unsafe fn internal_dtor_c45d8(this: *mut Self) {
        testing_Action_fn_724bb::testing_dtor_49645(&raw mut (*this).action_);
        Matcher_tuple_EmbedderStackState_ref::testing_dtor_47881(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<EmbedderStackState>>::__Cr_dtor_983ad(&raw mut (*this).matchers_);
    }
}

impl internal_OnCallSpec_fn_fd7a1 {
    #[inline]
    pub unsafe fn internal_dtor_dfc69(this: *mut Self) {
        testing_Action_fn_dd7b1::testing_dtor_721ce(&raw mut (*this).action_);
        Matcher_tuple_GCConfig_ref::testing_dtor_30331(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<GCConfig>>::__Cr_dtor_4a34e(&raw mut (*this).matchers_);
    }
}

impl internal_OnCallSpec_fn_8ce2f {
    #[inline]
    pub unsafe fn internal_dtor_4a3ab(this: *mut Self) {
        testing_Action_fn_c55fc::testing_dtor_8cacc(&raw mut (*this).action_);
        Matcher_tuple_f64_ref::testing_dtor_304d1(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<f64>>::__Cr_dtor_b3f80(&raw mut (*this).matchers_);
    }
}

impl internal_OnCallSpec_fn_ef10f {
    #[inline]
    pub unsafe fn internal_dtor_f3950(this: *mut Self) {
        Action::<__Cr_function_fn_d6036>::testing_dtor_bab4b(&raw mut (*this).action_);
        Matcher::<*const tuple_122e, tuple_122e>::testing_dtor_2b372(&raw mut (*this).extra_matcher_);
        tuple_6c30::__Cr_dtor_22596(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn Matches_tuple_122e_ref(this: *const Self, args: *const tuple_122e) -> bool {
        TupleMatches_04b0(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_122e, tuple_122e>::Matches(&raw const (*this).extra_matcher_.base, args)
    }
}

impl internal_OnCallSpec_fn_8da9f {
    #[inline]
    pub unsafe fn internal_dtor_62056(this: *mut Self) {
        Action::<__Cr_function_fn_83133>::testing_dtor_b4b24(&raw mut (*this).action_);
        Matcher::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::testing_dtor_3e10f(
            &raw mut (*this).extra_matcher_,
        );
        tuple_fe2e::__Cr_dtor_f72dc(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn Matches_tuple_unique_ptr_Task_e724_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_e724,
    ) -> bool {
        TupleMatches_2769(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }
}

impl internal_OnCallSpec_fn_a8351 {
    #[inline]
    pub unsafe fn internal_dtor_8afcb(this: *mut Self) {
        Action::<__Cr_function_fn_5b4b3>::testing_dtor_3156b(&raw mut (*this).action_);
        Matcher::<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d>::testing_dtor_fb8cc(
            &raw mut (*this).extra_matcher_,
        );
        tuple_01b8::__Cr_dtor_a948b(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn Matches_tuple_unique_ptr_Task_cb6d_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_cb6d,
    ) -> bool {
        TupleMatches_03ee(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }
}

impl internal_OnCallSpec_fn_88a5d {
    #[inline]
    pub unsafe fn internal_dtor_d042d(this: *mut Self) {
        testing_Action_fn_b56b2::testing_dtor_c52b2(&raw mut (*this).action_);
        Matcher_tuple_usize_ref::testing_dtor_4dbf1(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<usize>>::__Cr_dtor_759e4(&raw mut (*this).matchers_);
    }
}

impl internal_OnCallSpec_fn_73fad {
    #[inline]
    pub unsafe fn internal_dtor_d2a28(this: *mut Self) {
        testing_Action_fn_558c8::testing_dtor_93b01(&raw mut (*this).action_);
        Matcher_tuple_Node_ptr_ref::testing_dtor_861ee(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<*mut Node>>::__Cr_dtor_79d53(&raw mut (*this).matchers_);
    }
}

impl internal_OnCallSpec_fn_52142 {
    #[inline]
    pub unsafe fn internal_dtor_d2c9c(this: *mut Self) {
        Action::<__Cr_function_fn_e17d7>::testing_dtor_586c5(&raw mut (*this).action_);
        Matcher::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::testing_dtor_2fe73(
            &raw mut (*this).extra_matcher_,
        );
        tuple_Matcher_Node_ptr_829d::__Cr_dtor_1a170(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn Matches_tuple_Node_ptr_Node_ptr_ref(this: *const Self, args: *const tuple_Node_ptr_Node_ptr) -> bool {
        TupleMatches_1cef(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }
}

impl internal_OnCallSpec_fn_f3915 {
    #[inline]
    pub unsafe fn internal_dtor_7a258(this: *mut Self) {
        Action::<__Cr_function_fn_8b189>::testing_dtor_e7c84(&raw mut (*this).action_);
        Matcher::<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32>::testing_dtor_3c9e3(
            &raw mut (*this).extra_matcher_,
        );
        tuple_Matcher_Node_ptr_fb6a::__Cr_dtor_4397c(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn Matches_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr_u32,
    ) -> bool {
        TupleMatches_b311(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }
}

impl internal_OnCallSpec_fn_ae9c5 {
    #[inline]
    pub unsafe fn internal_dtor_743b1(this: *mut Self) {
        Action::<__Cr_function_fn_28431>::testing_dtor_ebf3d(&raw mut (*this).action_);
        Matcher::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::testing_dtor_69564(&raw mut (*this).extra_matcher_);
        tuple_Matcher_Node_ptr_c7d4::__Cr_dtor_74c20(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn Matches_tuple_Node_ptr_458a_ref(this: *const Self, args: *const tuple_Node_ptr_458a) -> bool {
        TupleMatches_4746(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }
}

/// Implements an expectation for the given function type.
/// class TypedExpectation
pub static internal_TypedExpectation_fn_VTABLE_e6050: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_874ee>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_874ee {
        destroy: internal_TypedExpectation_fn_0a38c::internal_dtor_391f8,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_0a38c::internal_dtor_391f8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_0a38c::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_9b044,
        GetHandle: internal_TypedExpectation_fn_0a38c::internal_GetHandle_907e3,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_4e8c1: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_c2567>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_c2567 {
        destroy: internal_TypedExpectation_fn_4ad7a::internal_dtor_b193b,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_4ad7a::internal_dtor_b193b(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_4ad7a::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_8d356,
        GetHandle: internal_TypedExpectation_fn_4ad7a::internal_GetHandle_7c94c,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_553e5: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_30280>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_30280 {
        destroy: internal_TypedExpectation_fn_40b6e::internal_dtor_d4afc,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_40b6e::internal_dtor_d4afc(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_40b6e::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_e63e6,
        GetHandle: internal_TypedExpectation_fn_40b6e::internal_GetHandle_b68ce,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_df241: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_b76f9>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_b76f9 {
        destroy: internal_TypedExpectation_fn_bd0b6::internal_dtor_ba343,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_bd0b6::internal_dtor_ba343(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_bd0b6::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_ef42d,
        GetHandle: internal_TypedExpectation_fn_bd0b6::internal_GetHandle_aaafa,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_3352e: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_bf4d5>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_bf4d5 {
        destroy: internal_TypedExpectation_fn_e88a1::internal_dtor_922c2,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_e88a1::internal_dtor_922c2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_e88a1::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_4a9b9,
        GetHandle: internal_TypedExpectation_fn_e88a1::internal_GetHandle_ed77b,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_469b0: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_0ae26>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_0ae26 {
        destroy: internal_TypedExpectation_fn_51e9f::internal_dtor_e9d2f,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_51e9f::internal_dtor_e9d2f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_51e9f::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_a13b2,
        GetHandle: internal_TypedExpectation_fn_51e9f::internal_GetHandle_10473,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_1f5f8: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_c252d>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_c252d {
        destroy: internal_TypedExpectation_fn_e2b09::internal_dtor_6163f,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_e2b09::internal_dtor_6163f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_e2b09::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_df151,
        GetHandle: internal_TypedExpectation_fn_e2b09::internal_GetHandle_28035,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_c2c99: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_93ec3>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_93ec3 {
        destroy: internal_TypedExpectation_fn_f1f5f::internal_dtor_d2be8,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_f1f5f::internal_dtor_d2be8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_f1f5f::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_808f3,
        GetHandle: internal_TypedExpectation_fn_f1f5f::internal_GetHandle_278e7,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_4e4ed: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_ffc62>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_ffc62 {
        destroy: internal_TypedExpectation_fn_a107c::internal_dtor_4bc52,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_a107c::internal_dtor_4bc52(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_a107c::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_815d1,
        GetHandle: internal_TypedExpectation_fn_a107c::internal_GetHandle_f77dd,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_6f6d8: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_60595>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_60595 {
        destroy: internal_TypedExpectation_fn_93854::internal_dtor_ef1bc,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_93854::internal_dtor_ef1bc(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_93854::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_4a5ad,
        GetHandle: internal_TypedExpectation_fn_93854::internal_GetHandle_f7b56,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_70229: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_a762a>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_a762a {
        destroy: internal_TypedExpectation_fn_288ca::internal_dtor_77301,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_288ca::internal_dtor_77301(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_288ca::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_5faac,
        GetHandle: internal_TypedExpectation_fn_288ca::internal_GetHandle_a10ae,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_bdc54: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_ea8f3>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_ea8f3 {
        destroy: internal_TypedExpectation_fn_94e9d::internal_dtor_14e7e,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_94e9d::internal_dtor_14e7e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_94e9d::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_93253,
        GetHandle: internal_TypedExpectation_fn_94e9d::internal_GetHandle_9834f,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_2554f: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_f7de6>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_f7de6 {
        destroy: internal_TypedExpectation_fn_466db::internal_dtor_01898,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_466db::internal_dtor_01898(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_466db::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_209cc,
        GetHandle: internal_TypedExpectation_fn_466db::internal_GetHandle_f5a17,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_17224: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_518df>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_518df {
        destroy: internal_TypedExpectation_fn_d81f1::internal_dtor_83566,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_d81f1::internal_dtor_83566(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_d81f1::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_4fad1,
        GetHandle: internal_TypedExpectation_fn_d81f1::internal_GetHandle_1c03b,
    },
},));

pub static internal_TypedExpectation_fn_VTABLE_1eeae: rt::Const<(
    rt::VTable<internal_TypedExpectation_fn_vtable_0f1d4>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: internal_TypedExpectation_fn_vtable_0f1d4 {
        destroy: internal_TypedExpectation_fn_2d598::internal_dtor_496bd,
        delete: |p0| unsafe {
            internal_TypedExpectation_fn_2d598::internal_dtor_496bd(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo:
            internal_TypedExpectation_fn_2d598::internal_MaybeDescribeExtraMatcherTo_ostream_ptr_92e09,
        GetHandle: internal_TypedExpectation_fn_2d598::internal_GetHandle_b93fe,
    },
},));

impl internal_TypedExpectation_fn_0a38c {
    #[inline]
    pub unsafe fn internal_ctor_FunctionMocker_fn_ptr_i8_ptr_i32_string_ref_tup_21703(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_e6050.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = __Cr_tuple_39ed7::<Matcher<*mut Isolate>>::new_tuple_Matcher_Isolate_ptr_ref(m);
        A_tuple_Isolate_ptr_ref(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_2dfa7(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_391f8(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_e6050.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut Action<__Cr_function_8eaa9<*mut Isolate>>;
            if !p_1.is_null() {
                Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_dtor_45d1f(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_dtor_45d1f(&raw mut (*this).repeated_action_);
        Matcher_tuple_Isolate_ptr_ref::testing_dtor_15daf(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<*mut Isolate>>::__Cr_dtor_1f48e(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    /// Preferred, type-safe overload: consume anything that can be directly
    /// converted to a OnceAction, except for Action<F> objects themselves.
    #[inline]
    pub unsafe fn internal_WillOnce_OnceAction_fn_dcd62(
        this: *mut Self,
        once_action: *mut OnceAction<__Cr_function_8eaa9<*mut Isolate>>,
    ) -> *mut Self {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a WillOnce action will not be called more
        // than once.
        rt::temp!(t_2, TypedExpectation_ActionAdaptor<__Cr_function_8eaa9<*mut Isolate>>);
        rt::temp!(t_1, Action<__Cr_function_8eaa9<*mut Isolate>>);
        Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_c2fbc(
            t_1.p(),
            {
                *t_2.p() = TypedExpectation_ActionAdaptor::<__Cr_function_8eaa9<*mut Isolate>> {
                    once_action: __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_946b0(
                        once_action,
                    ),
                    _of: std::marker::PhantomData,
                };
                t_2.live()
            },
        );
        Self::internal_WillOnce_void_Action_fn_1018_828e2(this, t_1.live())
    }

    /// Fallback overload: accept Action<F> objects and those actions that define
    /// `operator Action<F>` but not `operator OnceAction<F>`.
    ///
    /// This is templated in order to cause the overload above to be preferred
    /// when the input is convertible to either type.
    #[inline]
    pub unsafe fn internal_WillOnce_void_Action_fn_1018_828e2(
        this: *mut Self,
        action: *mut Action<__Cr_function_8eaa9<*mut Isolate>>,
    ) -> *mut Self {
        {
            rt::temp!(t_1, basic_string<i8>);
            ExpectationBase::ExpectSpecProperty(
                this as *const ExpectationBase,
                (*this).base.last_clause_ as i32 <= ExpectationBase::kWillOnce as i32,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c".WillOnce() cannot appear after .WillRepeatedly() or .RetiresOnSaturation().".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        (*this).base.last_clause_ = ExpectationBase::kWillOnce;
        vector_const_void_ptr::__Cr_push_back_T_780bf(
            &raw mut (*this).base.untyped_actions_,
            rt::new_at(
                rt::operator_new(size_of::<Action<__Cr_function_8eaa9<*mut Isolate>>>())
                    as *mut Action<__Cr_function_8eaa9<*mut Isolate>>,
                Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_new_Action_fn_ref_5e27f(action),
            ) as *const rt::c_void,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(Exactly(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        this
    }

    /// If this mock method has an extra matcher (i.e. .With(matcher)),
    /// describes it to the ostream.
    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_9b044(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase_tuple_Isolate_ptr_ref::internal_DescribeTo_ostream_ptr_const_a5e11(
                &raw const (*this).extra_matcher_.base,
                os,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    /// Returns an Expectation object that references and co-owns this
    /// expectation.
    #[inline]
    pub unsafe fn internal_GetHandle_907e3(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl internal_TypedExpectation_fn_4ad7a {
    #[inline]
    pub unsafe fn internal_ctor_FunctionMocker_fn_ptr_i8_ptr_i32_string_ref_tup_c02d4(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_ae173,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_4e8c1.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        A_tuple_ref(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_d9ca0(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_b193b(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_4e8c1.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut Action<__Cr_function_7c2b3<usize>>;
            if !p_1.is_null() {
                Action::<__Cr_function_7c2b3<usize>>::testing_dtor_83bee(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        Action::<__Cr_function_7c2b3<usize>>::testing_dtor_83bee(&raw mut (*this).repeated_action_);
        Matcher::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::testing_dtor_7cfb9(&raw mut (*this).extra_matcher_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_WillOnce_OnceAction_fn_6b196(
        this: *mut Self,
        once_action: *mut OnceAction<__Cr_function_7c2b3<usize>>,
    ) -> *mut Self {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a WillOnce action will not be called more
        // than once.
        rt::temp!(t_2, TypedExpectation_ActionAdaptor<__Cr_function_7c2b3<usize>>);
        rt::temp!(t_1, Action<__Cr_function_7c2b3<usize>>);
        Action::<__Cr_function_7c2b3<usize>>::testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_1f8ff(t_1.p(), {
            *t_2.p() = TypedExpectation_ActionAdaptor::<__Cr_function_7c2b3<usize>> {
                once_action: __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_4b418(once_action),
                _of: std::marker::PhantomData,
            };
            t_2.live()
        });
        Self::internal_WillOnce_void_Action_fn_1018_cf3c4(this, t_1.live())
    }

    #[inline]
    pub unsafe fn internal_WillOnce_void_Action_fn_1018_cf3c4(
        this: *mut Self,
        action: *mut Action<__Cr_function_7c2b3<usize>>,
    ) -> *mut Self {
        {
            rt::temp!(t_1, basic_string<i8>);
            ExpectationBase::ExpectSpecProperty(
                this as *const ExpectationBase,
                (*this).base.last_clause_ as i32 <= ExpectationBase::kWillOnce as i32,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c".WillOnce() cannot appear after .WillRepeatedly() or .RetiresOnSaturation().".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        (*this).base.last_clause_ = ExpectationBase::kWillOnce;
        vector_const_void_ptr::__Cr_push_back_T_780bf(
            &raw mut (*this).base.untyped_actions_,
            rt::new_at(
                rt::operator_new(size_of::<Action<__Cr_function_7c2b3<usize>>>())
                    as *mut Action<__Cr_function_7c2b3<usize>>,
                Action::<__Cr_function_7c2b3<usize>>::testing_new_Action_fn_ref_e6320(action),
            ) as *const rt::c_void,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(Exactly(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        this
    }

    /// Implements the .WillRepeatedly() clause.
    #[inline]
    pub unsafe fn internal_WillRepeatedly_Action_fn_ref_ff0c5(
        this: *mut Self,
        action: *const Action<__Cr_function_7c2b3<usize>>,
    ) -> *mut Self {
        if (*this).base.last_clause_ == ExpectationBase::kWillRepeatedly {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c".WillRepeatedly() cannot appear more than once in an EXPECT_CALL().".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                ExpectationBase::ExpectSpecProperty(this as *const ExpectationBase, false, t_1.live());
            }
        } else {
            {
                rt::temp!(t_2, basic_string<i8>);
                ExpectationBase::ExpectSpecProperty(
                    this as *const ExpectationBase,
                    ((*this).base.last_clause_ as i32) < ExpectationBase::kWillRepeatedly as i32,
                    {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            c".WillRepeatedly() cannot appear after .RetiresOnSaturation().".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                );
            }
        }
        (*this).base.last_clause_ = ExpectationBase::kWillRepeatedly;
        (*this).base.repeated_action_specified_ = true;
        Action::<__Cr_function_7c2b3<usize>>::testing_op_assign_Action_fn_ref_0fdcf(
            &raw mut (*this).repeated_action_,
            action,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(AtLeast(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        // Now that no more action clauses can be specified, we check
        // whether their count makes sense.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        this
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_8d356(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::internal_DescribeTo_ostream_ptr_const_585a3(
                &raw const (*this).extra_matcher_.base,
                os,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_7c94c(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl internal_TypedExpectation_fn_40b6e {
    #[inline]
    pub unsafe fn ctor_tuple_b8cb_ref(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple_b8cb,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_553e5.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = tuple_b8cb::new_tuple_b8cb_ref(m);
        A_dd2d(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_175c8(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_d4afc(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_553e5.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut Action<__Cr_function_fn_ccfbc>;
            if !p_1.is_null() {
                Action::<__Cr_function_fn_ccfbc>::testing_dtor_e9d4e(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        Action::<__Cr_function_fn_ccfbc>::testing_dtor_e9d4e(&raw mut (*this).repeated_action_);
        Matcher::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::testing_dtor_7babf(
            &raw mut (*this).extra_matcher_,
        );
        tuple_b8cb::__Cr_dtor_51975(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_WillOnce_OnceAction_fn_0c0ea(
        this: *mut Self,
        once_action: *mut OnceAction<__Cr_function_fn_ccfbc>,
    ) -> *mut Self {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a WillOnce action will not be called more
        // than once.
        rt::temp!(t_2, TypedExpectation_ActionAdaptor<__Cr_function_fn_ccfbc>);
        rt::temp!(t_1, Action<__Cr_function_fn_ccfbc>);
        Action::<__Cr_function_fn_ccfbc>::testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_ee01e(t_1.p(), {
            *t_2.p() = TypedExpectation_ActionAdaptor::<__Cr_function_fn_ccfbc> {
                once_action: __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_44c25(once_action),
                _of: std::marker::PhantomData,
            };
            t_2.live()
        });
        Self::internal_WillOnce_void_Action_fn_1018_b45c9(this, t_1.live())
    }

    #[inline]
    pub unsafe fn internal_WillOnce_void_Action_fn_1018_b45c9(
        this: *mut Self,
        action: *mut Action<__Cr_function_fn_ccfbc>,
    ) -> *mut Self {
        {
            rt::temp!(t_1, basic_string<i8>);
            ExpectationBase::ExpectSpecProperty(
                this as *const ExpectationBase,
                (*this).base.last_clause_ as i32 <= ExpectationBase::kWillOnce as i32,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c".WillOnce() cannot appear after .WillRepeatedly() or .RetiresOnSaturation().".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        (*this).base.last_clause_ = ExpectationBase::kWillOnce;
        vector_const_void_ptr::__Cr_push_back_T_780bf(
            &raw mut (*this).base.untyped_actions_,
            rt::new_at(
                rt::operator_new(size_of::<Action<__Cr_function_fn_ccfbc>>()) as *mut Action<__Cr_function_fn_ccfbc>,
                Action::<__Cr_function_fn_ccfbc>::testing_new_Action_fn_ref_6b0d5(action),
            ) as *const rt::c_void,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(Exactly(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn internal_WillRepeatedly_Action_fn_ref_66132(
        this: *mut Self,
        action: *const Action<__Cr_function_fn_ccfbc>,
    ) -> *mut Self {
        if (*this).base.last_clause_ == ExpectationBase::kWillRepeatedly {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c".WillRepeatedly() cannot appear more than once in an EXPECT_CALL().".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                ExpectationBase::ExpectSpecProperty(this as *const ExpectationBase, false, t_1.live());
            }
        } else {
            {
                rt::temp!(t_2, basic_string<i8>);
                ExpectationBase::ExpectSpecProperty(
                    this as *const ExpectationBase,
                    ((*this).base.last_clause_ as i32) < ExpectationBase::kWillRepeatedly as i32,
                    {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            c".WillRepeatedly() cannot appear after .RetiresOnSaturation().".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                );
            }
        }
        (*this).base.last_clause_ = ExpectationBase::kWillRepeatedly;
        (*this).base.repeated_action_specified_ = true;
        Action::<__Cr_function_fn_ccfbc>::testing_op_assign_Action_fn_ref_9fc67(
            &raw mut (*this).repeated_action_,
            action,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(AtLeast(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        // Now that no more action clauses can be specified, we check
        // whether their count makes sense.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        this
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_e63e6(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::internal_DescribeTo_ostream_ptr_const_9bfc8(&raw const (*this).extra_matcher_.base, os);
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_b68ce(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }

    // The following methods will be called only after the EXPECT_CALL()
    // statement finishes and when the current thread holds
    // g_gmock_mutex.

    /// Returns true if and only if this expectation matches the given arguments.
    #[inline]
    pub unsafe fn Matches_tuple_Isolate_ptr_Local_Object_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_Local_Object,
    ) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        TupleMatches_7a34(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }

    /// Returns true if and only if this expectation should handle the given
    /// arguments.
    #[inline]
    pub unsafe fn ShouldHandleArguments_tuple_Isolate_ptr_Local_Object_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_Local_Object,
    ) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no WillRepeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase)
            && Self::Matches_tuple_Isolate_ptr_Local_Object_ref(this, args)
    }

    /// Describes the result of matching the arguments against this
    /// expectation to the given ostream.
    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_Isolate_ptr_Local_Object_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_Local_Object,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches_tuple_Isolate_ptr_Local_Object_ref(this, args) {
            if !TupleMatches_7a34(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_c21f(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::internal_DescribeTo_ostream_ptr_const_9bfc8(&raw const (*this).extra_matcher_.base, os);
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }

    /// Returns the action that should be taken for the current invocation.
    #[inline]
    pub unsafe fn GetCurrentAction_tuple_Isolate_ptr_Local_Object_ref(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const tuple_Isolate_ptr_Local_Object,
    ) -> *const Action<__Cr_function_fn_ccfbc> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        {
            rt::temp!(t_1, basic_string<i8>);
            Assert(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        let action_count = vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified_ && count > action_count {
            // If there is at least one WillOnce() and no WillRepeatedly(),
            // we warn the user when the WillOnce() clauses ran out.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            ExpectationBase::DescribeLocationTo(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
                                                    c"Actions ran out in ".as_ptr(),
                                                ),
                                                ExpectationBase::source_text(this as *const ExpectationBase),
                                            ),
                                            c"...\n".as_ptr(),
                                        ),
                                        c"Called ".as_ptr(),
                                    ),
                                    count,
                                ),
                                c" times, but only ".as_ptr(),
                            ),
                            action_count,
                        ),
                        c" WillOnce()".as_ptr(),
                    ),
                    if action_count == 1 { c" is".as_ptr() } else { c"s are".as_ptr() },
                ),
                c" specified - ".as_ptr(),
            );
            FunctionMocker::DescribeDefaultActionTo_tuple_Isolate_ptr_Local_Object_ref(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                stringstream::str__const(t_2.p(), ss);
                Log(kWarning, t_2.live(), 1);
            }
        }
        if count <= action_count {
            *vector_const_void_ptr::op_index_const(
                &raw const (*this).base.untyped_actions_,
                count.wrapping_sub(1) as usize,
            ) as *const Action<__Cr_function_fn_ccfbc>
        } else {
            Self::repeated_action(this)
        }
    }

    /// Given the arguments of a mock function call, if the call will
    /// over-saturate this expectation, returns the default action;
    /// otherwise, returns the next action in this expectation.  Also
    /// describes *what* happened to 'what', and explains *why* Google
    /// Mock does it to 'why'.  This method is not const as it calls
    /// IncrementCallCount().  A return value of NULL means the default
    /// action.
    #[inline]
    pub unsafe fn GetActionForArguments_tuple_Isolate_ptr_Local_Object_ref(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const tuple_Isolate_ptr_Local_Object,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<__Cr_function_fn_ccfbc> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let expectation_description = ExpectationBase::GetDescription(this as *const ExpectationBase);
        if ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
            op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
            if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                        expectation_description,
                    ),
                    c"\" ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::DescribeDefaultActionTo_tuple_Isolate_ptr_Local_Object_ref(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<__Cr_function_fn_ccfbc>>();
        }
        ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
        ExpectationBase::RetireAllPreRequisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation_ && ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            ExpectationBase::Retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
        if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                    expectation_description,
                ),
                c"\" ".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::GetCurrentAction_tuple_Isolate_ptr_Local_Object_ref(this, mocker, args)
    }
}

impl internal_TypedExpectation_fn_bd0b6 {
    #[inline]
    pub unsafe fn ctor_tuple_0804_ref(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple_0804,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_df241.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = tuple_0804::new_tuple_0804_ref(m);
        A_0400(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_f18fe(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_ba343(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_df241.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut Action<__Cr_function_fn_1027a>;
            if !p_1.is_null() {
                Action::<__Cr_function_fn_1027a>::testing_dtor_0e0f5(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        Action::<__Cr_function_fn_1027a>::testing_dtor_0e0f5(&raw mut (*this).repeated_action_);
        Matcher::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::testing_dtor_703be(
            &raw mut (*this).extra_matcher_,
        );
        tuple_0804::__Cr_dtor_07c65(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_WillOnce_OnceAction_fn_89806(
        this: *mut Self,
        once_action: *mut OnceAction<__Cr_function_fn_1027a>,
    ) -> *mut Self {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a WillOnce action will not be called more
        // than once.
        rt::temp!(t_2, TypedExpectation_ActionAdaptor<__Cr_function_fn_1027a>);
        rt::temp!(t_1, Action<__Cr_function_fn_1027a>);
        Action::<__Cr_function_fn_1027a>::testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_feb3e(t_1.p(), {
            *t_2.p() = TypedExpectation_ActionAdaptor::<__Cr_function_fn_1027a> {
                once_action: __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_45348(once_action),
                _of: std::marker::PhantomData,
            };
            t_2.live()
        });
        Self::internal_WillOnce_void_Action_fn_1018_eab35(this, t_1.live())
    }

    #[inline]
    pub unsafe fn internal_WillOnce_void_Action_fn_1018_eab35(
        this: *mut Self,
        action: *mut Action<__Cr_function_fn_1027a>,
    ) -> *mut Self {
        {
            rt::temp!(t_1, basic_string<i8>);
            ExpectationBase::ExpectSpecProperty(
                this as *const ExpectationBase,
                (*this).base.last_clause_ as i32 <= ExpectationBase::kWillOnce as i32,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c".WillOnce() cannot appear after .WillRepeatedly() or .RetiresOnSaturation().".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        (*this).base.last_clause_ = ExpectationBase::kWillOnce;
        vector_const_void_ptr::__Cr_push_back_T_780bf(
            &raw mut (*this).base.untyped_actions_,
            rt::new_at(
                rt::operator_new(size_of::<Action<__Cr_function_fn_1027a>>()) as *mut Action<__Cr_function_fn_1027a>,
                Action::<__Cr_function_fn_1027a>::testing_new_Action_fn_ref_fe19a(action),
            ) as *const rt::c_void,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(Exactly(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn internal_WillRepeatedly_Action_fn_ref_72363(
        this: *mut Self,
        action: *const Action<__Cr_function_fn_1027a>,
    ) -> *mut Self {
        if (*this).base.last_clause_ == ExpectationBase::kWillRepeatedly {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c".WillRepeatedly() cannot appear more than once in an EXPECT_CALL().".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                ExpectationBase::ExpectSpecProperty(this as *const ExpectationBase, false, t_1.live());
            }
        } else {
            {
                rt::temp!(t_2, basic_string<i8>);
                ExpectationBase::ExpectSpecProperty(
                    this as *const ExpectationBase,
                    ((*this).base.last_clause_ as i32) < ExpectationBase::kWillRepeatedly as i32,
                    {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            c".WillRepeatedly() cannot appear after .RetiresOnSaturation().".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                );
            }
        }
        (*this).base.last_clause_ = ExpectationBase::kWillRepeatedly;
        (*this).base.repeated_action_specified_ = true;
        Action::<__Cr_function_fn_1027a>::testing_op_assign_Action_fn_ref_7b09f(
            &raw mut (*this).repeated_action_,
            action,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(AtLeast(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        // Now that no more action clauses can be specified, we check
        // whether their count makes sense.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        this
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_ef42d(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::internal_DescribeTo_ostream_ptr_const_bba47(&raw const (*this).extra_matcher_.base, os);
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_aaafa(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }

    #[inline]
    pub unsafe fn Matches_tuple_Isolate_ptr_8b82_ref(this: *const Self, args: *const tuple_Isolate_ptr_8b82) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        TupleMatches_8f64(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }

    #[inline]
    pub unsafe fn ShouldHandleArguments_tuple_Isolate_ptr_8b82_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_8b82,
    ) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no WillRepeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase)
            && Self::Matches_tuple_Isolate_ptr_8b82_ref(this, args)
    }

    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_Isolate_ptr_8b82_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_8b82,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches_tuple_Isolate_ptr_8b82_ref(this, args) {
            if !TupleMatches_8f64(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_24d5(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::internal_DescribeTo_ostream_ptr_const_bba47(&raw const (*this).extra_matcher_.base, os);
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn GetCurrentAction_tuple_Isolate_ptr_8b82_ref(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const tuple_Isolate_ptr_8b82,
    ) -> *const Action<__Cr_function_fn_1027a> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        {
            rt::temp!(t_1, basic_string<i8>);
            Assert(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        let action_count = vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified_ && count > action_count {
            // If there is at least one WillOnce() and no WillRepeatedly(),
            // we warn the user when the WillOnce() clauses ran out.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            ExpectationBase::DescribeLocationTo(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
                                                    c"Actions ran out in ".as_ptr(),
                                                ),
                                                ExpectationBase::source_text(this as *const ExpectationBase),
                                            ),
                                            c"...\n".as_ptr(),
                                        ),
                                        c"Called ".as_ptr(),
                                    ),
                                    count,
                                ),
                                c" times, but only ".as_ptr(),
                            ),
                            action_count,
                        ),
                        c" WillOnce()".as_ptr(),
                    ),
                    if action_count == 1 { c" is".as_ptr() } else { c"s are".as_ptr() },
                ),
                c" specified - ".as_ptr(),
            );
            FunctionMocker::DescribeDefaultActionTo_tuple_Isolate_ptr_8b82_ref(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                stringstream::str__const(t_2.p(), ss);
                Log(kWarning, t_2.live(), 1);
            }
        }
        if count <= action_count {
            *vector_const_void_ptr::op_index_const(
                &raw const (*this).base.untyped_actions_,
                count.wrapping_sub(1) as usize,
            ) as *const Action<__Cr_function_fn_1027a>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn GetActionForArguments_tuple_Isolate_ptr_8b82_ref(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const tuple_Isolate_ptr_8b82,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<__Cr_function_fn_1027a> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let expectation_description = ExpectationBase::GetDescription(this as *const ExpectationBase);
        if ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
            op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
            if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                        expectation_description,
                    ),
                    c"\" ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::DescribeDefaultActionTo_tuple_Isolate_ptr_8b82_ref(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<__Cr_function_fn_1027a>>();
        }
        ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
        ExpectationBase::RetireAllPreRequisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation_ && ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            ExpectationBase::Retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
        if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                    expectation_description,
                ),
                c"\" ".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::GetCurrentAction_tuple_Isolate_ptr_8b82_ref(this, mocker, args)
    }
}

impl internal_TypedExpectation_fn_e88a1 {
    #[inline]
    pub unsafe fn internal_ctor_FunctionMocker_fn_ptr_i8_ptr_i32_string_ref_tup_96836(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_3352e.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = __Cr_tuple_39ed7::<Matcher<*mut Isolate>>::new_tuple_Matcher_Isolate_ptr_ref(m);
        A_tuple_Isolate_ptr_ref(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_fcf1f(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_922c2(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_3352e.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut Action<__Cr_function_fn_96194>;
            if !p_1.is_null() {
                Action::<__Cr_function_fn_96194>::testing_dtor_770f1(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        Action::<__Cr_function_fn_96194>::testing_dtor_770f1(&raw mut (*this).repeated_action_);
        Matcher_tuple_Isolate_ptr_ref::testing_dtor_15daf(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<*mut Isolate>>::__Cr_dtor_1f48e(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_WillOnce_OnceAction_fn_9ba24(
        this: *mut Self,
        once_action: *mut OnceAction<__Cr_function_fn_96194>,
    ) -> *mut Self {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a WillOnce action will not be called more
        // than once.
        rt::temp!(t_2, TypedExpectation_ActionAdaptor<__Cr_function_fn_96194>);
        rt::temp!(t_1, Action<__Cr_function_fn_96194>);
        Action::<__Cr_function_fn_96194>::testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_3eaa4(t_1.p(), {
            *t_2.p() = TypedExpectation_ActionAdaptor::<__Cr_function_fn_96194> {
                once_action: __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_ef07c(once_action),
                _of: std::marker::PhantomData,
            };
            t_2.live()
        });
        Self::internal_WillOnce_void_Action_fn_1018_e060d(this, t_1.live())
    }

    #[inline]
    pub unsafe fn internal_WillOnce_void_Action_fn_1018_e060d(
        this: *mut Self,
        action: *mut Action<__Cr_function_fn_96194>,
    ) -> *mut Self {
        {
            rt::temp!(t_1, basic_string<i8>);
            ExpectationBase::ExpectSpecProperty(
                this as *const ExpectationBase,
                (*this).base.last_clause_ as i32 <= ExpectationBase::kWillOnce as i32,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c".WillOnce() cannot appear after .WillRepeatedly() or .RetiresOnSaturation().".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        (*this).base.last_clause_ = ExpectationBase::kWillOnce;
        vector_const_void_ptr::__Cr_push_back_T_780bf(
            &raw mut (*this).base.untyped_actions_,
            rt::new_at(
                rt::operator_new(size_of::<Action<__Cr_function_fn_96194>>()) as *mut Action<__Cr_function_fn_96194>,
                Action::<__Cr_function_fn_96194>::testing_new_Action_fn_ref_24a60(action),
            ) as *const rt::c_void,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(Exactly(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn internal_WillRepeatedly_Action_fn_ref_e3f8b(
        this: *mut Self,
        action: *const Action<__Cr_function_fn_96194>,
    ) -> *mut Self {
        if (*this).base.last_clause_ == ExpectationBase::kWillRepeatedly {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c".WillRepeatedly() cannot appear more than once in an EXPECT_CALL().".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                ExpectationBase::ExpectSpecProperty(this as *const ExpectationBase, false, t_1.live());
            }
        } else {
            {
                rt::temp!(t_2, basic_string<i8>);
                ExpectationBase::ExpectSpecProperty(
                    this as *const ExpectationBase,
                    ((*this).base.last_clause_ as i32) < ExpectationBase::kWillRepeatedly as i32,
                    {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            c".WillRepeatedly() cannot appear after .RetiresOnSaturation().".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                );
            }
        }
        (*this).base.last_clause_ = ExpectationBase::kWillRepeatedly;
        (*this).base.repeated_action_specified_ = true;
        Action::<__Cr_function_fn_96194>::testing_op_assign_Action_fn_ref_ec5c7(
            &raw mut (*this).repeated_action_,
            action,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(AtLeast(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        // Now that no more action clauses can be specified, we check
        // whether their count makes sense.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        this
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_4a9b9(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase_tuple_Isolate_ptr_ref::internal_DescribeTo_ostream_ptr_const_a5e11(
                &raw const (*this).extra_matcher_.base,
                os,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_ed77b(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl internal_TypedExpectation_fn_51e9f {
    #[inline]
    pub unsafe fn ctor_tuple_Matcher_Isolate_ptr_Matcher_u32_ref(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple_Matcher_Isolate_ptr_Matcher_u32,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_469b0.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = tuple_Matcher_Isolate_ptr_Matcher_u32::new_tuple_Matcher_Isolate_ptr_Matcher_u32_ref(m);
        A_tuple_Isolate_ptr_u32_ref(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_701a6(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_e9d2f(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_469b0.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut Action<__Cr_function_fn_3eedd>;
            if !p_1.is_null() {
                Action::<__Cr_function_fn_3eedd>::testing_dtor_aab37(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        Action::<__Cr_function_fn_3eedd>::testing_dtor_aab37(&raw mut (*this).repeated_action_);
        Matcher::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::testing_dtor_e10b4(
            &raw mut (*this).extra_matcher_,
        );
        tuple_Matcher_Isolate_ptr_Matcher_u32::__Cr_dtor_8f14e(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_WillOnce_OnceAction_fn_df34f(
        this: *mut Self,
        once_action: *mut OnceAction<__Cr_function_fn_3eedd>,
    ) -> *mut Self {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a WillOnce action will not be called more
        // than once.
        rt::temp!(t_2, TypedExpectation_ActionAdaptor<__Cr_function_fn_3eedd>);
        rt::temp!(t_1, Action<__Cr_function_fn_3eedd>);
        Action::<__Cr_function_fn_3eedd>::testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_a22fd(t_1.p(), {
            *t_2.p() = TypedExpectation_ActionAdaptor::<__Cr_function_fn_3eedd> {
                once_action: __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_a3b1e(once_action),
                _of: std::marker::PhantomData,
            };
            t_2.live()
        });
        Self::internal_WillOnce_void_Action_fn_1018_ed9ac(this, t_1.live())
    }

    #[inline]
    pub unsafe fn internal_WillOnce_void_Action_fn_1018_ed9ac(
        this: *mut Self,
        action: *mut Action<__Cr_function_fn_3eedd>,
    ) -> *mut Self {
        {
            rt::temp!(t_1, basic_string<i8>);
            ExpectationBase::ExpectSpecProperty(
                this as *const ExpectationBase,
                (*this).base.last_clause_ as i32 <= ExpectationBase::kWillOnce as i32,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c".WillOnce() cannot appear after .WillRepeatedly() or .RetiresOnSaturation().".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        (*this).base.last_clause_ = ExpectationBase::kWillOnce;
        vector_const_void_ptr::__Cr_push_back_T_780bf(
            &raw mut (*this).base.untyped_actions_,
            rt::new_at(
                rt::operator_new(size_of::<Action<__Cr_function_fn_3eedd>>()) as *mut Action<__Cr_function_fn_3eedd>,
                Action::<__Cr_function_fn_3eedd>::testing_new_Action_fn_ref_4a56b(action),
            ) as *const rt::c_void,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(Exactly(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn internal_WillRepeatedly_Action_fn_ref_87e46(
        this: *mut Self,
        action: *const Action<__Cr_function_fn_3eedd>,
    ) -> *mut Self {
        if (*this).base.last_clause_ == ExpectationBase::kWillRepeatedly {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c".WillRepeatedly() cannot appear more than once in an EXPECT_CALL().".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                ExpectationBase::ExpectSpecProperty(this as *const ExpectationBase, false, t_1.live());
            }
        } else {
            {
                rt::temp!(t_2, basic_string<i8>);
                ExpectationBase::ExpectSpecProperty(
                    this as *const ExpectationBase,
                    ((*this).base.last_clause_ as i32) < ExpectationBase::kWillRepeatedly as i32,
                    {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            c".WillRepeatedly() cannot appear after .RetiresOnSaturation().".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                );
            }
        }
        (*this).base.last_clause_ = ExpectationBase::kWillRepeatedly;
        (*this).base.repeated_action_specified_ = true;
        Action::<__Cr_function_fn_3eedd>::testing_op_assign_Action_fn_ref_7c63c(
            &raw mut (*this).repeated_action_,
            action,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(AtLeast(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        // Now that no more action clauses can be specified, we check
        // whether their count makes sense.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        this
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_a13b2(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::internal_DescribeTo_ostream_ptr_const_f5465(&raw const (*this).extra_matcher_.base, os);
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_10473(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }

    #[inline]
    pub unsafe fn Matches_tuple_Isolate_ptr_u32_ref(this: *const Self, args: *const tuple_Isolate_ptr_u32) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        TupleMatches_b9ae(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }

    #[inline]
    pub unsafe fn ShouldHandleArguments_tuple_Isolate_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_u32,
    ) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no WillRepeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase)
            && Self::Matches_tuple_Isolate_ptr_u32_ref(this, args)
    }

    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_Isolate_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_u32,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches_tuple_Isolate_ptr_u32_ref(this, args) {
            if !TupleMatches_b9ae(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_a867(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::internal_DescribeTo_ostream_ptr_const_f5465(&raw const (*this).extra_matcher_.base, os);
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn GetCurrentAction_tuple_Isolate_ptr_u32_ref(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const tuple_Isolate_ptr_u32,
    ) -> *const Action<__Cr_function_fn_3eedd> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        {
            rt::temp!(t_1, basic_string<i8>);
            Assert(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        let action_count = vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified_ && count > action_count {
            // If there is at least one WillOnce() and no WillRepeatedly(),
            // we warn the user when the WillOnce() clauses ran out.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            ExpectationBase::DescribeLocationTo(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
                                                    c"Actions ran out in ".as_ptr(),
                                                ),
                                                ExpectationBase::source_text(this as *const ExpectationBase),
                                            ),
                                            c"...\n".as_ptr(),
                                        ),
                                        c"Called ".as_ptr(),
                                    ),
                                    count,
                                ),
                                c" times, but only ".as_ptr(),
                            ),
                            action_count,
                        ),
                        c" WillOnce()".as_ptr(),
                    ),
                    if action_count == 1 { c" is".as_ptr() } else { c"s are".as_ptr() },
                ),
                c" specified - ".as_ptr(),
            );
            FunctionMocker::DescribeDefaultActionTo_tuple_Isolate_ptr_u32_ref(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                stringstream::str__const(t_2.p(), ss);
                Log(kWarning, t_2.live(), 1);
            }
        }
        if count <= action_count {
            *vector_const_void_ptr::op_index_const(
                &raw const (*this).base.untyped_actions_,
                count.wrapping_sub(1) as usize,
            ) as *const Action<__Cr_function_fn_3eedd>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn GetActionForArguments_tuple_Isolate_ptr_u32_ref(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const tuple_Isolate_ptr_u32,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<__Cr_function_fn_3eedd> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let expectation_description = ExpectationBase::GetDescription(this as *const ExpectationBase);
        if ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
            op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
            if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                        expectation_description,
                    ),
                    c"\" ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::DescribeDefaultActionTo_tuple_Isolate_ptr_u32_ref(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<__Cr_function_fn_3eedd>>();
        }
        ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
        ExpectationBase::RetireAllPreRequisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation_ && ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            ExpectationBase::Retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
        if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                    expectation_description,
                ),
                c"\" ".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::GetCurrentAction_tuple_Isolate_ptr_u32_ref(this, mocker, args)
    }
}

impl internal_TypedExpectation_fn_e2b09 {
    #[inline]
    pub unsafe fn internal_ctor_FunctionMocker_fn_ptr_i8_ptr_i32_string_ref_tup_85544(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<*mut Node>>,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_1f5f8.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = __Cr_tuple_39ed7::<Matcher<*mut Node>>::new_tuple_Matcher_Node_ptr_ref(m);
        A_tuple_Node_ptr_ref(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_918ef(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_6163f(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_1f5f8.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut testing_Action_fn_800e0;
            if !p_1.is_null() {
                testing_Action_fn_800e0::testing_dtor_9ebbe(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        testing_Action_fn_800e0::testing_dtor_9ebbe(&raw mut (*this).repeated_action_);
        Matcher_tuple_Node_ptr_ref::testing_dtor_861ee(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<*mut Node>>::__Cr_dtor_79d53(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    /// Implements the .InSequence() clause.
    #[inline]
    pub unsafe fn InSequence(this: *mut Self, s: *const Sequence) -> *mut Self {
        {
            rt::temp!(t_1, basic_string<i8>);
            ExpectationBase::ExpectSpecProperty(
                this as *const ExpectationBase,
                (*this).base.last_clause_ as i32 <= ExpectationBase::kInSequence as i32,
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c".InSequence() cannot appear after .After(), .WillOnce(), .WillRepeatedly(), or .RetiresOnSaturation().".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
            );
        }
        (*this).base.last_clause_ = ExpectationBase::kInSequence;
        {
            rt::temp!(t_2, Expectation);
            Self::internal_GetHandle_28035(t_2.p(), this);
            Sequence::AddExpectation(s, t_2.live());
        }
        this
    }

    #[inline]
    pub unsafe fn InSequence_Sequence_ref_Sequence_ref(
        this: *mut Self,
        s1: *const Sequence,
        s2: *const Sequence,
    ) -> *mut Self {
        Self::InSequence(Self::InSequence(this, s1), s2)
    }

    #[inline]
    pub unsafe fn InSequence_Sequence_ref_Sequence_ref_Sequence_ref(
        this: *mut Self,
        s1: *const Sequence,
        s2: *const Sequence,
        s3: *const Sequence,
    ) -> *mut Self {
        Self::InSequence(Self::InSequence_Sequence_ref_Sequence_ref(this, s1, s2), s3)
    }

    #[inline]
    pub unsafe fn internal_WillOnce_OnceAction_fn_6671d(this: *mut Self, once_action: *mut OnceAction_fn) -> *mut Self {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a WillOnce action will not be called more
        // than once.
        rt::temp!(t_2, TypedExpectation_fn_ActionAdaptor);
        rt::temp!(t_1, testing_Action_fn_800e0);
        testing_Action_fn_800e0::testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_b0e1e(t_1.p(), {
            *t_2.p() = TypedExpectation_fn_ActionAdaptor {
                once_action: __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_ed03a(once_action),
                _of: std::marker::PhantomData,
            };
            t_2.live()
        });
        Self::internal_WillOnce_void_Action_fn_1018_c8687(this, t_1.live())
    }

    #[inline]
    pub unsafe fn internal_WillOnce_void_Action_fn_1018_c8687(
        this: *mut Self,
        action: *mut testing_Action_fn_800e0,
    ) -> *mut Self {
        {
            rt::temp!(t_1, basic_string<i8>);
            ExpectationBase::ExpectSpecProperty(
                this as *const ExpectationBase,
                (*this).base.last_clause_ as i32 <= ExpectationBase::kWillOnce as i32,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c".WillOnce() cannot appear after .WillRepeatedly() or .RetiresOnSaturation().".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        (*this).base.last_clause_ = ExpectationBase::kWillOnce;
        vector_const_void_ptr::__Cr_push_back_T_780bf(
            &raw mut (*this).base.untyped_actions_,
            rt::new_at(
                rt::operator_new(size_of::<testing_Action_fn_800e0>()) as *mut testing_Action_fn_800e0,
                testing_Action_fn_800e0::testing_new_Action_fn_ref_dc0a6(action),
            ) as *const rt::c_void,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(Exactly(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_df151(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase_tuple_Node_ptr_ref::internal_DescribeTo_ostream_ptr_const_b16c7(
                &raw const (*this).extra_matcher_.base,
                os,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_28035(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl internal_TypedExpectation_fn_f1f5f {
    #[inline]
    pub unsafe fn internal_ctor_FunctionMocker_fn_ptr_i8_ptr_i32_string_ref_tup_be490(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_ae173,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_c2c99.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        A_tuple_ref(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_8ebf5(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_d2be8(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_c2c99.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut Action<__Cr_function_fn_d0930>;
            if !p_1.is_null() {
                Action::<__Cr_function_fn_d0930>::testing_dtor_82107(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        Action::<__Cr_function_fn_d0930>::testing_dtor_82107(&raw mut (*this).repeated_action_);
        Matcher::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::testing_dtor_7cfb9(&raw mut (*this).extra_matcher_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_WillOnce_OnceAction_fn_1d494(
        this: *mut Self,
        once_action: *mut OnceAction<__Cr_function_fn_d0930>,
    ) -> *mut Self {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a WillOnce action will not be called more
        // than once.
        rt::temp!(t_2, TypedExpectation_ActionAdaptor<__Cr_function_fn_d0930>);
        rt::temp!(t_1, Action<__Cr_function_fn_d0930>);
        Action::<__Cr_function_fn_d0930>::testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_9fed2(t_1.p(), {
            *t_2.p() = TypedExpectation_ActionAdaptor::<__Cr_function_fn_d0930> {
                once_action: __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_2be08(once_action),
                _of: std::marker::PhantomData,
            };
            t_2.live()
        });
        Self::internal_WillOnce_void_Action_fn_1018_e2089(this, t_1.live())
    }

    #[inline]
    pub unsafe fn internal_WillOnce_void_Action_fn_1018_e2089(
        this: *mut Self,
        action: *mut Action<__Cr_function_fn_d0930>,
    ) -> *mut Self {
        {
            rt::temp!(t_1, basic_string<i8>);
            ExpectationBase::ExpectSpecProperty(
                this as *const ExpectationBase,
                (*this).base.last_clause_ as i32 <= ExpectationBase::kWillOnce as i32,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c".WillOnce() cannot appear after .WillRepeatedly() or .RetiresOnSaturation().".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        (*this).base.last_clause_ = ExpectationBase::kWillOnce;
        vector_const_void_ptr::__Cr_push_back_T_780bf(
            &raw mut (*this).base.untyped_actions_,
            rt::new_at(
                rt::operator_new(size_of::<Action<__Cr_function_fn_d0930>>()) as *mut Action<__Cr_function_fn_d0930>,
                Action::<__Cr_function_fn_d0930>::testing_new_Action_fn_ref_8d8dc(action),
            ) as *const rt::c_void,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(Exactly(vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32)).0,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_808f3(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::internal_DescribeTo_ostream_ptr_const_585a3(
                &raw const (*this).extra_matcher_.base,
                os,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_278e7(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }

    #[inline]
    pub unsafe fn internal_GetCurrentAction_FunctionMocker_fn_ptr_tuple_ref_const_bf172(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const __Cr_tuple_ae173,
    ) -> *const Action<__Cr_function_fn_d0930> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        {
            rt::temp!(t_1, basic_string<i8>);
            Assert(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        let action_count = vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified_ && count > action_count {
            // If there is at least one WillOnce() and no WillRepeatedly(),
            // we warn the user when the WillOnce() clauses ran out.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            ExpectationBase::DescribeLocationTo(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
                                                    c"Actions ran out in ".as_ptr(),
                                                ),
                                                ExpectationBase::source_text(this as *const ExpectationBase),
                                            ),
                                            c"...\n".as_ptr(),
                                        ),
                                        c"Called ".as_ptr(),
                                    ),
                                    count,
                                ),
                                c" times, but only ".as_ptr(),
                            ),
                            action_count,
                        ),
                        c" WillOnce()".as_ptr(),
                    ),
                    if action_count == 1 { c" is".as_ptr() } else { c"s are".as_ptr() },
                ),
                c" specified - ".as_ptr(),
            );
            FunctionMocker::internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_8d10c(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                stringstream::str__const(t_2.p(), ss);
                Log(kWarning, t_2.live(), 1);
            }
        }
        if count <= action_count {
            *vector_const_void_ptr::op_index_const(
                &raw const (*this).base.untyped_actions_,
                count.wrapping_sub(1) as usize,
            ) as *const Action<__Cr_function_fn_d0930>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn internal_GetActionForArguments_FunctionMocker_fn_ptr_tuple_ref_ostream_ptr_ost_3c682(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const __Cr_tuple_ae173,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<__Cr_function_fn_d0930> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let expectation_description = ExpectationBase::GetDescription(this as *const ExpectationBase);
        if ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
            op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
            if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                        expectation_description,
                    ),
                    c"\" ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_8d10c(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<__Cr_function_fn_d0930>>();
        }
        ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
        ExpectationBase::RetireAllPreRequisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation_ && ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            ExpectationBase::Retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
        if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                    expectation_description,
                ),
                c"\" ".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::internal_GetCurrentAction_FunctionMocker_fn_ptr_tuple_ref_const_bf172(this, mocker, args)
    }
}

impl internal_TypedExpectation_fn_a107c {
    #[inline]
    pub unsafe fn ctor_tuple_Matcher_GCConfig_ref(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<GCConfig>>,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_4e4ed.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = __Cr_tuple_39ed7::<Matcher<GCConfig>>::new_tuple_Matcher_GCConfig_ref(m);
        A_tuple_GCConfig_ref(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_6883a(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_4bc52(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_4e4ed.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut testing_Action_fn_dd7b1;
            if !p_1.is_null() {
                testing_Action_fn_dd7b1::testing_dtor_721ce(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        testing_Action_fn_dd7b1::testing_dtor_721ce(&raw mut (*this).repeated_action_);
        Matcher_tuple_GCConfig_ref::testing_dtor_30331(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<GCConfig>>::__Cr_dtor_4a34e(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_815d1(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase_tuple_GCConfig_ref::internal_DescribeTo_ostream_ptr_const_dc25b(
                &raw const (*this).extra_matcher_.base,
                os,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_f77dd(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }

    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_GCConfig_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<GCConfig>,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches(this, args) {
            if !TupleMatches::<GCConfig>(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_0c42(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase_tuple_GCConfig_ref::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase_tuple_GCConfig_ref::internal_DescribeTo_ostream_ptr_const_dc25b(
                    &raw const (*this).extra_matcher_.base,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }
}

impl internal_TypedExpectation_fn_93854 {
    #[inline]
    pub unsafe fn ctor_tuple_Matcher_f64_ref(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<f64>>,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_6f6d8.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = __Cr_tuple_39ed7::<Matcher<f64>>::new_tuple_Matcher_f64_ref(m);
        A_tuple_f64_ref(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_b3f1c(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_ef1bc(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_6f6d8.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut testing_Action_fn_c55fc;
            if !p_1.is_null() {
                testing_Action_fn_c55fc::testing_dtor_8cacc(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        testing_Action_fn_c55fc::testing_dtor_8cacc(&raw mut (*this).repeated_action_);
        Matcher_tuple_f64_ref::testing_dtor_304d1(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<f64>>::__Cr_dtor_b3f80(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_4a5ad(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase_tuple_f64_ref::internal_DescribeTo_ostream_ptr_const_29c8a(
                &raw const (*this).extra_matcher_.base,
                os,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_f7b56(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }

    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_f64_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<f64>,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches(this, args) {
            if !TupleMatches::<f64>(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_tuple_Matcher_f64_tuple_f64(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase_tuple_f64_ref::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase_tuple_f64_ref::internal_DescribeTo_ostream_ptr_const_29c8a(
                    &raw const (*this).extra_matcher_.base,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }
}

impl internal_TypedExpectation_fn_288ca {
    #[inline]
    pub unsafe fn ctor_tuple_fe2e_ref(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple_fe2e,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_70229.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = tuple_fe2e::new_tuple_fe2e_ref(m);
        A_cd09(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_f842c(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_77301(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_70229.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut Action<__Cr_function_fn_83133>;
            if !p_1.is_null() {
                Action::<__Cr_function_fn_83133>::testing_dtor_b4b24(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        Action::<__Cr_function_fn_83133>::testing_dtor_b4b24(&raw mut (*this).repeated_action_);
        Matcher::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::testing_dtor_3e10f(
            &raw mut (*this).extra_matcher_,
        );
        tuple_fe2e::__Cr_dtor_f72dc(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_5faac(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::internal_DescribeTo_ostream_ptr_const_bcc0f(&raw const (*this).extra_matcher_.base, os);
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_a10ae(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }

    #[inline]
    pub unsafe fn Matches_tuple_unique_ptr_Task_e724_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_e724,
    ) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        TupleMatches_2769(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }

    #[inline]
    pub unsafe fn ShouldHandleArguments_tuple_unique_ptr_Task_e724_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_e724,
    ) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no WillRepeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase)
            && Self::Matches_tuple_unique_ptr_Task_e724_ref(this, args)
    }

    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_unique_ptr_Task_e724_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_e724,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches_tuple_unique_ptr_Task_e724_ref(this, args) {
            if !TupleMatches_2769(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_a85c(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::internal_DescribeTo_ostream_ptr_const_bcc0f(&raw const (*this).extra_matcher_.base, os);
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn GetCurrentAction_tuple_unique_ptr_Task_e724_ref(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const tuple_unique_ptr_Task_e724,
    ) -> *const Action<__Cr_function_fn_83133> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        {
            rt::temp!(t_1, basic_string<i8>);
            Assert(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        let action_count = vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified_ && count > action_count {
            // If there is at least one WillOnce() and no WillRepeatedly(),
            // we warn the user when the WillOnce() clauses ran out.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            ExpectationBase::DescribeLocationTo(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
                                                    c"Actions ran out in ".as_ptr(),
                                                ),
                                                ExpectationBase::source_text(this as *const ExpectationBase),
                                            ),
                                            c"...\n".as_ptr(),
                                        ),
                                        c"Called ".as_ptr(),
                                    ),
                                    count,
                                ),
                                c" times, but only ".as_ptr(),
                            ),
                            action_count,
                        ),
                        c" WillOnce()".as_ptr(),
                    ),
                    if action_count == 1 { c" is".as_ptr() } else { c"s are".as_ptr() },
                ),
                c" specified - ".as_ptr(),
            );
            FunctionMocker::DescribeDefaultActionTo_tuple_unique_ptr_Task_e724_ref(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                stringstream::str__const(t_2.p(), ss);
                Log(kWarning, t_2.live(), 1);
            }
        }
        if count <= action_count {
            *vector_const_void_ptr::op_index_const(
                &raw const (*this).base.untyped_actions_,
                count.wrapping_sub(1) as usize,
            ) as *const Action<__Cr_function_fn_83133>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn GetActionForArguments_tuple_unique_ptr_Task_e724_ref(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const tuple_unique_ptr_Task_e724,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<__Cr_function_fn_83133> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let expectation_description = ExpectationBase::GetDescription(this as *const ExpectationBase);
        if ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
            op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
            if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                        expectation_description,
                    ),
                    c"\" ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::DescribeDefaultActionTo_tuple_unique_ptr_Task_e724_ref(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<__Cr_function_fn_83133>>();
        }
        ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
        ExpectationBase::RetireAllPreRequisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation_ && ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            ExpectationBase::Retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
        if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                    expectation_description,
                ),
                c"\" ".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::GetCurrentAction_tuple_unique_ptr_Task_e724_ref(this, mocker, args)
    }
}

impl internal_TypedExpectation_fn_94e9d {
    #[inline]
    pub unsafe fn ctor_tuple_Matcher_usize_ref(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<usize>>,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_bdc54.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = __Cr_tuple_39ed7::<Matcher<usize>>::new_tuple_Matcher_usize_ref(m);
        A_tuple_usize_ref(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_d5804(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_14e7e(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_bdc54.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut testing_Action_fn_b56b2;
            if !p_1.is_null() {
                testing_Action_fn_b56b2::testing_dtor_c52b2(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        testing_Action_fn_b56b2::testing_dtor_c52b2(&raw mut (*this).repeated_action_);
        Matcher_tuple_usize_ref::testing_dtor_4dbf1(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<usize>>::__Cr_dtor_759e4(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_93253(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase_tuple_usize_ref::internal_DescribeTo_ostream_ptr_const_18a97(
                &raw const (*this).extra_matcher_.base,
                os,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_9834f(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }

    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_usize_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<usize>,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches(this, args) {
            if !TupleMatches::<usize>(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_tuple_Matcher_usize_tuple_usize(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase_tuple_usize_ref::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase_tuple_usize_ref::internal_DescribeTo_ostream_ptr_const_18a97(
                    &raw const (*this).extra_matcher_.base,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }
}

impl internal_TypedExpectation_fn_466db {
    #[inline]
    pub unsafe fn internal_ctor_FunctionMocker_fn_ptr_i8_ptr_i32_string_ref_tup_01c2f(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<*mut Node>>,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_2554f.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = __Cr_tuple_39ed7::<Matcher<*mut Node>>::new_tuple_Matcher_Node_ptr_ref(m);
        A_tuple_Node_ptr_ref(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_5079e(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_01898(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_2554f.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut testing_Action_fn_558c8;
            if !p_1.is_null() {
                testing_Action_fn_558c8::testing_dtor_93b01(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        testing_Action_fn_558c8::testing_dtor_93b01(&raw mut (*this).repeated_action_);
        Matcher_tuple_Node_ptr_ref::testing_dtor_861ee(&raw mut (*this).extra_matcher_);
        __Cr_tuple_39ed7::<Matcher<*mut Node>>::__Cr_dtor_79d53(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_209cc(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase_tuple_Node_ptr_ref::internal_DescribeTo_ostream_ptr_const_b16c7(
                &raw const (*this).extra_matcher_.base,
                os,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_f5a17(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl internal_TypedExpectation_fn_d81f1 {
    #[inline]
    pub unsafe fn ctor_tuple_Matcher_Node_ptr_829d_ref(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple_Matcher_Node_ptr_829d,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_17224.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = tuple_Matcher_Node_ptr_829d::new_tuple_Matcher_Node_ptr_829d_ref(m);
        A_tuple_Node_ptr_Node_ptr_ref(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_f0abe(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_83566(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_17224.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut Action<__Cr_function_fn_e17d7>;
            if !p_1.is_null() {
                Action::<__Cr_function_fn_e17d7>::testing_dtor_586c5(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        Action::<__Cr_function_fn_e17d7>::testing_dtor_586c5(&raw mut (*this).repeated_action_);
        Matcher::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::testing_dtor_2fe73(
            &raw mut (*this).extra_matcher_,
        );
        tuple_Matcher_Node_ptr_829d::__Cr_dtor_1a170(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_4fad1(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::internal_DescribeTo_ostream_ptr_const_7d3e3(&raw const (*this).extra_matcher_.base, os);
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_1c03b(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }

    #[inline]
    pub unsafe fn Matches_tuple_Node_ptr_Node_ptr_ref(this: *const Self, args: *const tuple_Node_ptr_Node_ptr) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        TupleMatches_1cef(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }

    #[inline]
    pub unsafe fn ShouldHandleArguments_tuple_Node_ptr_Node_ptr_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr,
    ) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no WillRepeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase)
            && Self::Matches_tuple_Node_ptr_Node_ptr_ref(this, args)
    }

    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_Node_ptr_Node_ptr_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches_tuple_Node_ptr_Node_ptr_ref(this, args) {
            if !TupleMatches_1cef(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_26b6(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::internal_DescribeTo_ostream_ptr_const_7d3e3(&raw const (*this).extra_matcher_.base, os);
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn GetCurrentAction_tuple_Node_ptr_Node_ptr_ref(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const tuple_Node_ptr_Node_ptr,
    ) -> *const Action<__Cr_function_fn_e17d7> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        {
            rt::temp!(t_1, basic_string<i8>);
            Assert(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        let action_count = vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified_ && count > action_count {
            // If there is at least one WillOnce() and no WillRepeatedly(),
            // we warn the user when the WillOnce() clauses ran out.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            ExpectationBase::DescribeLocationTo(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
                                                    c"Actions ran out in ".as_ptr(),
                                                ),
                                                ExpectationBase::source_text(this as *const ExpectationBase),
                                            ),
                                            c"...\n".as_ptr(),
                                        ),
                                        c"Called ".as_ptr(),
                                    ),
                                    count,
                                ),
                                c" times, but only ".as_ptr(),
                            ),
                            action_count,
                        ),
                        c" WillOnce()".as_ptr(),
                    ),
                    if action_count == 1 { c" is".as_ptr() } else { c"s are".as_ptr() },
                ),
                c" specified - ".as_ptr(),
            );
            FunctionMocker::DescribeDefaultActionTo_tuple_Node_ptr_Node_ptr_ref(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                stringstream::str__const(t_2.p(), ss);
                Log(kWarning, t_2.live(), 1);
            }
        }
        if count <= action_count {
            *vector_const_void_ptr::op_index_const(
                &raw const (*this).base.untyped_actions_,
                count.wrapping_sub(1) as usize,
            ) as *const Action<__Cr_function_fn_e17d7>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn GetActionForArguments_tuple_Node_ptr_Node_ptr_ref(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const tuple_Node_ptr_Node_ptr,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<__Cr_function_fn_e17d7> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let expectation_description = ExpectationBase::GetDescription(this as *const ExpectationBase);
        if ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
            op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
            if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                        expectation_description,
                    ),
                    c"\" ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::DescribeDefaultActionTo_tuple_Node_ptr_Node_ptr_ref(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<__Cr_function_fn_e17d7>>();
        }
        ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
        ExpectationBase::RetireAllPreRequisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation_ && ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            ExpectationBase::Retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
        if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                    expectation_description,
                ),
                c"\" ".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::GetCurrentAction_tuple_Node_ptr_Node_ptr_ref(this, mocker, args)
    }
}

impl internal_TypedExpectation_fn_2d598 {
    #[inline]
    pub unsafe fn ctor_tuple_Matcher_Node_ptr_c7d4_ref(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple_Matcher_Node_ptr_c7d4,
    ) {
        ExpectationBase::ctor(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_1eeae.0.0.slots as *const rt::Table;
        (*this).owner_ = owner;
        (*this).matchers_ = tuple_Matcher_Node_ptr_c7d4::new_tuple_Matcher_Node_ptr_c7d4_ref(m);
        A_8414(&raw mut (*this).extra_matcher_);
        DoDefaultAction::internal_to_Action_fn_fn_const_1263_c3039(&raw mut (*this).repeated_action_, DoDefault());
    }

    #[inline]
    pub unsafe fn internal_dtor_496bd(this: *mut Self) {
        (*this).base.vptr = &raw const internal_TypedExpectation_fn_VTABLE_1eeae.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(
            &raw mut (*this).base.untyped_actions_,
        ));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut (*this).base.untyped_actions_)) {
            let p_1 = *it.op_deref() as *mut Action<__Cr_function_fn_28431>;
            if !p_1.is_null() {
                Action::<__Cr_function_fn_28431>::testing_dtor_ebf3d(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        Action::<__Cr_function_fn_28431>::testing_dtor_ebf3d(&raw mut (*this).repeated_action_);
        Matcher::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::testing_dtor_69564(&raw mut (*this).extra_matcher_);
        tuple_Matcher_Node_ptr_c7d4::__Cr_dtor_74c20(&raw mut (*this).matchers_);
        ExpectationBase::dtor(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn internal_MaybeDescribeExtraMatcherTo_ostream_ptr_92e09(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified_ {
            op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::internal_DescribeTo_ostream_ptr_const_13f85(
                &raw const (*this).extra_matcher_.base,
                os,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn internal_GetHandle_b93fe(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::GetHandleOf(
            ret,
            (*this).owner_ as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }

    #[inline]
    pub unsafe fn Matches_tuple_Node_ptr_458a_ref(this: *const Self, args: *const tuple_Node_ptr_458a) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        TupleMatches_4746(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }

    #[inline]
    pub unsafe fn ShouldHandleArguments_tuple_Node_ptr_458a_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_458a,
    ) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no WillRepeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase)
            && Self::Matches_tuple_Node_ptr_458a_ref(this, args)
    }

    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_Node_ptr_458a_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_458a,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches_tuple_Node_ptr_458a_ref(this, args) {
            if !TupleMatches_4746(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_7da7(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::internal_DescribeTo_ostream_ptr_const_13f85(&raw const (*this).extra_matcher_.base, os);
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn GetCurrentAction_tuple_Node_ptr_458a_ref(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const tuple_Node_ptr_458a,
    ) -> *const Action<__Cr_function_fn_28431> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        {
            rt::temp!(t_1, basic_string<i8>);
            Assert(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        let action_count = vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified_ && count > action_count {
            // If there is at least one WillOnce() and no WillRepeatedly(),
            // we warn the user when the WillOnce() clauses ran out.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            ExpectationBase::DescribeLocationTo(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
                                                    c"Actions ran out in ".as_ptr(),
                                                ),
                                                ExpectationBase::source_text(this as *const ExpectationBase),
                                            ),
                                            c"...\n".as_ptr(),
                                        ),
                                        c"Called ".as_ptr(),
                                    ),
                                    count,
                                ),
                                c" times, but only ".as_ptr(),
                            ),
                            action_count,
                        ),
                        c" WillOnce()".as_ptr(),
                    ),
                    if action_count == 1 { c" is".as_ptr() } else { c"s are".as_ptr() },
                ),
                c" specified - ".as_ptr(),
            );
            FunctionMocker::DescribeDefaultActionTo_tuple_Node_ptr_458a_ref(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                stringstream::str__const(t_2.p(), ss);
                Log(kWarning, t_2.live(), 1);
            }
        }
        if count <= action_count {
            *vector_const_void_ptr::op_index_const(
                &raw const (*this).base.untyped_actions_,
                count.wrapping_sub(1) as usize,
            ) as *const Action<__Cr_function_fn_28431>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn GetActionForArguments_tuple_Node_ptr_458a_ref(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const tuple_Node_ptr_458a,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<__Cr_function_fn_28431> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let expectation_description = ExpectationBase::GetDescription(this as *const ExpectationBase);
        if ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
            op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
            if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                        expectation_description,
                    ),
                    c"\" ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::DescribeDefaultActionTo_tuple_Node_ptr_458a_ref(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<__Cr_function_fn_28431>>();
        }
        ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
        ExpectationBase::RetireAllPreRequisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation_ && ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            ExpectationBase::Retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
        if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                    expectation_description,
                ),
                c"\" ".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::GetCurrentAction_tuple_Node_ptr_458a_ref(this, mocker, args)
    }
}

impl TypedExpectation_ActionAdaptor<__Cr_function_7c2b3<usize>> {
    #[inline]
    pub unsafe fn internal_call_const_df51f(self) -> usize {
        OnceAction::<__Cr_function_7c2b3<usize>>::testing_Call_ce438(self.once_action.op_deref())
    }
}

impl TypedExpectation_ActionAdaptor<__Cr_function_fn_3eedd> {
    #[inline]
    pub unsafe fn call_Isolate_ptr_ref_u32_ref_const(
        self,
        args: *mut Isolate,
        args_2: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        OnceAction::<__Cr_function_fn_3eedd>::Call_Isolate_ptr_u32(self.once_action.op_deref(), args, args_2)
    }
}

impl TypedExpectation_ActionAdaptor<__Cr_function_fn_d0930> {
    #[inline]
    pub unsafe fn internal_call_const_4a500(self) {
        OnceAction::<__Cr_function_fn_d0930>::testing_Call_ed3f1(self.once_action.op_deref());
    }
}

impl internal_TypedExpectation_fn_2de1a {
    #[inline]
    pub unsafe fn Matches_tuple_122e_ref(this: *const Self, args: *const tuple_122e) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        TupleMatches_04b0(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_122e, tuple_122e>::Matches(&raw const (*this).extra_matcher_.base, args)
    }

    #[inline]
    pub unsafe fn ShouldHandleArguments_tuple_122e_ref(this: *const Self, args: *const tuple_122e) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no WillRepeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase)
            && Self::Matches_tuple_122e_ref(this, args)
    }

    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_122e_ref(this: *const Self, args: *const tuple_122e, os: *mut ostream) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches_tuple_122e_ref(this, args) {
            if !TupleMatches_04b0(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_4b92(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase::<*const tuple_122e, tuple_122e>::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const tuple_122e, tuple_122e>::internal_DescribeTo_ostream_ptr_const_704a1(
                    &raw const (*this).extra_matcher_.base,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn GetCurrentAction_tuple_122e_ref(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const tuple_122e,
    ) -> *const Action<__Cr_function_fn_d6036> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        {
            rt::temp!(t_1, basic_string<i8>);
            Assert(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        let action_count = vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified_ && count > action_count {
            // If there is at least one WillOnce() and no WillRepeatedly(),
            // we warn the user when the WillOnce() clauses ran out.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            ExpectationBase::DescribeLocationTo(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
                                                    c"Actions ran out in ".as_ptr(),
                                                ),
                                                ExpectationBase::source_text(this as *const ExpectationBase),
                                            ),
                                            c"...\n".as_ptr(),
                                        ),
                                        c"Called ".as_ptr(),
                                    ),
                                    count,
                                ),
                                c" times, but only ".as_ptr(),
                            ),
                            action_count,
                        ),
                        c" WillOnce()".as_ptr(),
                    ),
                    if action_count == 1 { c" is".as_ptr() } else { c"s are".as_ptr() },
                ),
                c" specified - ".as_ptr(),
            );
            FunctionMocker::DescribeDefaultActionTo_tuple_122e_ref(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                stringstream::str__const(t_2.p(), ss);
                Log(kWarning, t_2.live(), 1);
            }
        }
        if count <= action_count {
            *vector_const_void_ptr::op_index_const(
                &raw const (*this).base.untyped_actions_,
                count.wrapping_sub(1) as usize,
            ) as *const Action<__Cr_function_fn_d6036>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn GetActionForArguments_tuple_122e_ref(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const tuple_122e,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<__Cr_function_fn_d6036> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let expectation_description = ExpectationBase::GetDescription(this as *const ExpectationBase);
        if ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
            op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
            if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                        expectation_description,
                    ),
                    c"\" ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::DescribeDefaultActionTo_tuple_122e_ref(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<__Cr_function_fn_d6036>>();
        }
        ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
        ExpectationBase::RetireAllPreRequisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation_ && ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            ExpectationBase::Retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
        if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                    expectation_description,
                ),
                c"\" ".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::GetCurrentAction_tuple_122e_ref(this, mocker, args)
    }
}

impl internal_TypedExpectation_fn_3916f {
    #[inline]
    pub unsafe fn Matches_tuple_unique_ptr_Task_cb6d_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_cb6d,
    ) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        TupleMatches_03ee(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }

    #[inline]
    pub unsafe fn ShouldHandleArguments_tuple_unique_ptr_Task_cb6d_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_cb6d,
    ) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no WillRepeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase)
            && Self::Matches_tuple_unique_ptr_Task_cb6d_ref(this, args)
    }

    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_unique_ptr_Task_cb6d_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_cb6d,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches_tuple_unique_ptr_Task_cb6d_ref(this, args) {
            if !TupleMatches_03ee(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_7b27(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase::<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d>::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d>::internal_DescribeTo_ostream_ptr_const_41ce7(&raw const (*this).extra_matcher_.base, os);
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn GetCurrentAction_tuple_unique_ptr_Task_cb6d_ref(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const tuple_unique_ptr_Task_cb6d,
    ) -> *const Action<__Cr_function_fn_5b4b3> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        {
            rt::temp!(t_1, basic_string<i8>);
            Assert(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        let action_count = vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified_ && count > action_count {
            // If there is at least one WillOnce() and no WillRepeatedly(),
            // we warn the user when the WillOnce() clauses ran out.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            ExpectationBase::DescribeLocationTo(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
                                                    c"Actions ran out in ".as_ptr(),
                                                ),
                                                ExpectationBase::source_text(this as *const ExpectationBase),
                                            ),
                                            c"...\n".as_ptr(),
                                        ),
                                        c"Called ".as_ptr(),
                                    ),
                                    count,
                                ),
                                c" times, but only ".as_ptr(),
                            ),
                            action_count,
                        ),
                        c" WillOnce()".as_ptr(),
                    ),
                    if action_count == 1 { c" is".as_ptr() } else { c"s are".as_ptr() },
                ),
                c" specified - ".as_ptr(),
            );
            FunctionMocker::DescribeDefaultActionTo_tuple_unique_ptr_Task_cb6d_ref(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                stringstream::str__const(t_2.p(), ss);
                Log(kWarning, t_2.live(), 1);
            }
        }
        if count <= action_count {
            *vector_const_void_ptr::op_index_const(
                &raw const (*this).base.untyped_actions_,
                count.wrapping_sub(1) as usize,
            ) as *const Action<__Cr_function_fn_5b4b3>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn GetActionForArguments_tuple_unique_ptr_Task_cb6d_ref(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const tuple_unique_ptr_Task_cb6d,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<__Cr_function_fn_5b4b3> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let expectation_description = ExpectationBase::GetDescription(this as *const ExpectationBase);
        if ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
            op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
            if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                        expectation_description,
                    ),
                    c"\" ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::DescribeDefaultActionTo_tuple_unique_ptr_Task_cb6d_ref(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<__Cr_function_fn_5b4b3>>();
        }
        ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
        ExpectationBase::RetireAllPreRequisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation_ && ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            ExpectationBase::Retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
        if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                    expectation_description,
                ),
                c"\" ".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::GetCurrentAction_tuple_unique_ptr_Task_cb6d_ref(this, mocker, args)
    }
}

impl internal_TypedExpectation_fn_4099d {
    #[inline]
    pub unsafe fn Matches_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr_u32,
    ) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        TupleMatches_b311(&raw const (*this).matchers_, args)
            && MatcherBase::<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }

    #[inline]
    pub unsafe fn ShouldHandleArguments_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr_u32,
    ) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no WillRepeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase)
            && Self::Matches_tuple_Node_ptr_Node_ptr_u32_ref(this, args)
    }

    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr_u32,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches_tuple_Node_ptr_Node_ptr_u32_ref(this, args) {
            if !TupleMatches_b311(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_d8f4(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase::<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32>::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32>::internal_DescribeTo_ostream_ptr_const_6b409(&raw const (*this).extra_matcher_.base, os);
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn GetCurrentAction_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const tuple_Node_ptr_Node_ptr_u32,
    ) -> *const Action<__Cr_function_fn_8b189> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        {
            rt::temp!(t_1, basic_string<i8>);
            Assert(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        let action_count = vector_const_void_ptr::size(&raw const (*this).base.untyped_actions_) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified_ && count > action_count {
            // If there is at least one WillOnce() and no WillRepeatedly(),
            // we warn the user when the WillOnce() clauses ran out.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            ExpectationBase::DescribeLocationTo(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
                                                    c"Actions ran out in ".as_ptr(),
                                                ),
                                                ExpectationBase::source_text(this as *const ExpectationBase),
                                            ),
                                            c"...\n".as_ptr(),
                                        ),
                                        c"Called ".as_ptr(),
                                    ),
                                    count,
                                ),
                                c" times, but only ".as_ptr(),
                            ),
                            action_count,
                        ),
                        c" WillOnce()".as_ptr(),
                    ),
                    if action_count == 1 { c" is".as_ptr() } else { c"s are".as_ptr() },
                ),
                c" specified - ".as_ptr(),
            );
            FunctionMocker::DescribeDefaultActionTo_tuple_Node_ptr_Node_ptr_u32_ref(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                stringstream::str__const(t_2.p(), ss);
                Log(kWarning, t_2.live(), 1);
            }
        }
        if count <= action_count {
            *vector_const_void_ptr::op_index_const(
                &raw const (*this).base.untyped_actions_,
                count.wrapping_sub(1) as usize,
            ) as *const Action<__Cr_function_fn_8b189>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn GetActionForArguments_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const tuple_Node_ptr_Node_ptr_u32,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<__Cr_function_fn_8b189> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let expectation_description = ExpectationBase::GetDescription(this as *const ExpectationBase);
        if ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
            op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
            if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                        expectation_description,
                    ),
                    c"\" ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::DescribeDefaultActionTo_tuple_Node_ptr_Node_ptr_u32_ref(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<__Cr_function_fn_8b189>>();
        }
        ExpectationBase::IncrementCallCount(this as *mut ExpectationBase);
        ExpectationBase::RetireAllPreRequisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation_ && ExpectationBase::IsSaturated(this as *const ExpectationBase) {
            ExpectationBase::Retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        op_shl_char_traits_i8_i8_ptr(what, c"Mock function ".as_ptr());
        if !<basic_string<i8>>::__Cr_empty_const_672c8(expectation_description) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(what, c"\"".as_ptr()),
                    expectation_description,
                ),
                c"\" ".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::GetCurrentAction_tuple_Node_ptr_Node_ptr_u32_ref(this, mocker, args)
    }
}

impl internal_TypedExpectation_fn_ee398 {
    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_FunctionRef_fn_ref(
        this: *const Self,
        args: *const tuple_FunctionRef_fn,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches(this, args) {
            if !TupleMatches::<FunctionRef<unsafe fn(usize) -> bool>>(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_9674(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase::<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn>::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn>::internal_DescribeTo_ostream_ptr_const_0b8e0220cfe2199f(&raw const (*this).extra_matcher_.base, os);
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }
}

impl internal_TypedExpectation_fn_feda6 {
    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_EmbedderStackState_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<i32>,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches(this, args) {
            if !TupleMatches::<EmbedderStackState>(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_3821(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase_tuple_EmbedderStackState_ref::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase_tuple_EmbedderStackState_ref::internal_DescribeTo_ostream_ptr_const_54e6d(
                    &raw const (*this).extra_matcher_.base,
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringMatchResultListener::str_(t_1.p(), listener);
                    PrintIfNotEmpty(t_1.live(), os);
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::local!(unsatisfied_prereqs, ExpectationSet);
            ExpectationSet::ctor(unsatisfied_prereqs);
            let _unsatisfied_prereqs = rt::guard(unsatisfied_prereqs);
            ExpectationBase::FindUnsatisfiedPrerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while __Cr_op_ne_T_T_76893::<Expectation, __Cr___tree_node_c55ed<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::DescribeLocationTo(
                    (*Expectation::expectation_base(
                        __tree_const_iterator_Expectation_9f63::__Cr_op_arrow_const_8eb23(&raw const it),
                    ))
                    .op_arrow(),
                    os,
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"pre-requisite #".as_ptr()), i),
                    c"\n".as_ptr(),
                );
                i = i.wrapping_add(1);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
            op_shl_char_traits_i8_i8_ptr(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            op_shl_char_traits_i8_i8_ptr(os, c"The call matches the expectation.\n".as_ptr());
        }
    }
}

/// class MockSpec
impl rt::Destroy for internal_MockSpec_fn_75dfe {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_MockSpec_fn_75dfe) { internal_MockSpec_fn_75dfe::internal_dtor_6a2ad(this) }
}

impl rt::Destroy for MockSpec<tuple_b8cb> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<tuple_b8cb>) { MockSpec::<tuple_b8cb>::internal_dtor_1202f(this) }
}

impl MockSpec<tuple_b8cb> {
    #[inline]
    pub unsafe fn internal_dtor_1202f(this: *mut Self) { tuple_b8cb::__Cr_dtor_51975(&raw mut (*this).matchers_); }

    /// Constructs a MockSpec object, given the function mocker object
    /// that the spec is associated with.
    #[inline]
    pub unsafe fn new_tuple_b8cb_ref(function_mocker: *mut FunctionMocker, matchers: *const tuple_b8cb) -> Self {
        Self { function_mocker_: function_mocker, matchers_: tuple_b8cb::new_tuple_b8cb_ref(matchers) }
    }

    /// Adds a new default action spec to the function mocker and returns
    /// the newly created spec. .WillByDefault() must be called on the returned
    /// object.
    #[inline]
    pub unsafe fn internal_InternalDefaultActionSetAt_i8_ptr_i32_i8_ptr_i8_ptr_5fe11(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_OnCallSpec_fn_b8747 {
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::ctor_0(
                                                t_5.p(),
                                                c"ON_CALL(".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_5.live()
                                        },
                                        obj,
                                    );
                                    t_4.live()
                                },
                                c", ".as_ptr(),
                            );
                            t_3.live()
                        },
                        call,
                    );
                    t_2.live()
                },
                c") invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_1.live());
        }
        FunctionMocker::AddNewOnCallSpec((*this).function_mocker_, file, line, &raw const (*this).matchers_)
    }

    /// Adds a new expectation spec to the function mocker and returns
    /// the newly created spec.
    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_f1a67(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_40b6e {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::AddNewExpectation_tuple_b8cb_ref(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }
}

impl rt::Destroy for MockSpec<tuple_0804> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<tuple_0804>) { MockSpec::<tuple_0804>::internal_dtor_11ea1(this) }
}

impl MockSpec<tuple_0804> {
    #[inline]
    pub unsafe fn internal_dtor_11ea1(this: *mut Self) { tuple_0804::__Cr_dtor_07c65(&raw mut (*this).matchers_); }

    #[inline]
    pub unsafe fn new_tuple_0804_ref(function_mocker: *mut FunctionMocker, matchers: *const tuple_0804) -> Self {
        Self { function_mocker_: function_mocker, matchers_: tuple_0804::new_tuple_0804_ref(matchers) }
    }

    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_13d7b(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_bd0b6 {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::AddNewExpectation_tuple_0804_ref(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }
}

impl rt::Destroy for MockSpec<tuple_Matcher_Isolate_ptr_Matcher_u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<tuple_Matcher_Isolate_ptr_Matcher_u32>) {
        MockSpec::<tuple_Matcher_Isolate_ptr_Matcher_u32>::internal_dtor_87560(this)
    }
}

impl MockSpec<tuple_Matcher_Isolate_ptr_Matcher_u32> {
    #[inline]
    pub unsafe fn internal_dtor_87560(this: *mut Self) {
        tuple_Matcher_Isolate_ptr_Matcher_u32::__Cr_dtor_8f14e(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn new_tuple_Matcher_Isolate_ptr_Matcher_u32_ref(
        function_mocker: *mut FunctionMocker,
        matchers: *const tuple_Matcher_Isolate_ptr_Matcher_u32,
    ) -> Self {
        Self {
            function_mocker_: function_mocker,
            matchers_: tuple_Matcher_Isolate_ptr_Matcher_u32::new_tuple_Matcher_Isolate_ptr_Matcher_u32_ref(matchers),
        }
    }

    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_8079c(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_51e9f {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::AddNewExpectation_tuple_Matcher_Isolate_ptr_Matcher_u32_ref(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }
}

impl rt::Destroy for internal_MockSpec_fn_af0de {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_MockSpec_fn_af0de) { internal_MockSpec_fn_af0de::internal_dtor_e3085(this) }
}

impl rt::Destroy for internal_MockSpec_fn_a2b42 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_MockSpec_fn_a2b42) { internal_MockSpec_fn_a2b42::internal_dtor_8368e(this) }
}

impl internal_MockSpec_fn_a2b42 {
    #[inline]
    pub unsafe fn internal_dtor_8368e(this: *mut Self) {
        __Cr_tuple_39ed7::<Matcher<GCConfig>>::__Cr_dtor_4a34e(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn new_tuple_Matcher_GCConfig_ref(
        function_mocker: *mut FunctionMocker,
        matchers: *const __Cr_tuple_39ed7<Matcher<GCConfig>>,
    ) -> Self {
        Self {
            function_mocker_: function_mocker,
            matchers_: __Cr_tuple_39ed7::<Matcher<GCConfig>>::new_tuple_Matcher_GCConfig_ref(matchers),
        }
    }

    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_8c6a6(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_a107c {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::AddNewExpectation_tuple_Matcher_GCConfig_ref(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }
}

impl rt::Destroy for internal_MockSpec_fn_a9d77 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_MockSpec_fn_a9d77) { internal_MockSpec_fn_a9d77::internal_dtor_31fac(this) }
}

impl internal_MockSpec_fn_a9d77 {
    #[inline]
    pub unsafe fn internal_dtor_31fac(this: *mut Self) {
        __Cr_tuple_39ed7::<Matcher<f64>>::__Cr_dtor_b3f80(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn new_tuple_Matcher_f64_ref(
        function_mocker: *mut FunctionMocker,
        matchers: *const __Cr_tuple_39ed7<Matcher<f64>>,
    ) -> Self {
        Self {
            function_mocker_: function_mocker,
            matchers_: __Cr_tuple_39ed7::<Matcher<f64>>::new_tuple_Matcher_f64_ref(matchers),
        }
    }

    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_83f6c(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_93854 {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::AddNewExpectation_tuple_Matcher_f64_ref(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }
}

impl rt::Destroy for MockSpec<tuple_fe2e> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<tuple_fe2e>) { MockSpec::<tuple_fe2e>::internal_dtor_2e532(this) }
}

impl MockSpec<tuple_fe2e> {
    #[inline]
    pub unsafe fn internal_dtor_2e532(this: *mut Self) { tuple_fe2e::__Cr_dtor_f72dc(&raw mut (*this).matchers_); }

    #[inline]
    pub unsafe fn new_tuple_fe2e_ref(function_mocker: *mut FunctionMocker, matchers: *const tuple_fe2e) -> Self {
        Self { function_mocker_: function_mocker, matchers_: tuple_fe2e::new_tuple_fe2e_ref(matchers) }
    }

    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_df0b1(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_288ca {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::AddNewExpectation_tuple_fe2e_ref(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }
}

impl rt::Destroy for internal_MockSpec_fn_079f7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_MockSpec_fn_079f7) { internal_MockSpec_fn_079f7::internal_dtor_3365b(this) }
}

impl internal_MockSpec_fn_079f7 {
    #[inline]
    pub unsafe fn internal_dtor_3365b(this: *mut Self) {
        __Cr_tuple_39ed7::<Matcher<usize>>::__Cr_dtor_759e4(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn new_tuple_Matcher_usize_ref(
        function_mocker: *mut FunctionMocker,
        matchers: *const __Cr_tuple_39ed7<Matcher<usize>>,
    ) -> Self {
        Self {
            function_mocker_: function_mocker,
            matchers_: __Cr_tuple_39ed7::<Matcher<usize>>::new_tuple_Matcher_usize_ref(matchers),
        }
    }

    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_971bc(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_94e9d {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::AddNewExpectation_tuple_Matcher_usize_ref(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }
}

impl rt::Destroy for MockSpec<tuple_Matcher_Node_ptr_829d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<tuple_Matcher_Node_ptr_829d>) {
        MockSpec::<tuple_Matcher_Node_ptr_829d>::internal_dtor_480d0(this)
    }
}

impl MockSpec<tuple_Matcher_Node_ptr_829d> {
    #[inline]
    pub unsafe fn internal_dtor_480d0(this: *mut Self) {
        tuple_Matcher_Node_ptr_829d::__Cr_dtor_1a170(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn new_tuple_Matcher_Node_ptr_829d_ref(
        function_mocker: *mut FunctionMocker,
        matchers: *const tuple_Matcher_Node_ptr_829d,
    ) -> Self {
        Self {
            function_mocker_: function_mocker,
            matchers_: tuple_Matcher_Node_ptr_829d::new_tuple_Matcher_Node_ptr_829d_ref(matchers),
        }
    }

    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_a18a4(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_d81f1 {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::AddNewExpectation_tuple_Matcher_Node_ptr_829d_ref(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }
}

impl rt::Destroy for MockSpec<tuple_Matcher_Node_ptr_c7d4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<tuple_Matcher_Node_ptr_c7d4>) {
        MockSpec::<tuple_Matcher_Node_ptr_c7d4>::internal_dtor_a2886(this)
    }
}

impl MockSpec<tuple_Matcher_Node_ptr_c7d4> {
    #[inline]
    pub unsafe fn internal_dtor_a2886(this: *mut Self) {
        tuple_Matcher_Node_ptr_c7d4::__Cr_dtor_74c20(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn new_tuple_Matcher_Node_ptr_c7d4_ref(
        function_mocker: *mut FunctionMocker,
        matchers: *const tuple_Matcher_Node_ptr_c7d4,
    ) -> Self {
        Self {
            function_mocker_: function_mocker,
            matchers_: tuple_Matcher_Node_ptr_c7d4::new_tuple_Matcher_Node_ptr_c7d4_ref(matchers),
        }
    }

    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_4cb73(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_2d598 {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::AddNewExpectation_tuple_Matcher_Node_ptr_c7d4_ref(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }
}

impl internal_MockSpec_fn_75dfe {
    #[inline]
    pub unsafe fn internal_InternalDefaultActionSetAt_i8_ptr_i32_i8_ptr_i8_ptr_11cd5(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_OnCallSpec_fn_75868 {
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::ctor_0(
                                                t_5.p(),
                                                c"ON_CALL(".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_5.live()
                                        },
                                        obj,
                                    );
                                    t_4.live()
                                },
                                c", ".as_ptr(),
                            );
                            t_3.live()
                        },
                        call,
                    );
                    t_2.live()
                },
                c") invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_1.live());
        }
        FunctionMocker::AddNewOnCallSpec_tuple_Matcher_Isolate_ptr_ref(
            (*this).function_mocker_,
            file,
            line,
            &raw const (*this).matchers_,
        )
    }

    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_340c6(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_0a38c {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::internal_AddNewExpectation_i8_ptr_i32_string_ref_tuple_Matcher_Isolate_ptr_f50ec(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }

    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_3d0b2(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_e88a1 {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::internal_AddNewExpectation_i8_ptr_i32_string_ref_tuple_Matcher_Isolate_ptr_1d2c7(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }
}

impl MockSpec<__Cr_tuple_ae173> {
    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_253be(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_4ad7a {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::internal_AddNewExpectation_i8_ptr_i32_string_ref_tuple_ref_9adc1(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }

    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_f1f5f {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::internal_AddNewExpectation_i8_ptr_i32_string_ref_tuple_ref_5b6d0(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }
}

impl internal_MockSpec_fn_af0de {
    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_f3770(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_e2b09 {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::internal_AddNewExpectation_i8_ptr_i32_string_ref_tuple_Matcher_Node_ptr_re_12b20(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }

    #[inline]
    pub unsafe fn internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_97a2a(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut internal_TypedExpectation_fn_466db {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                },
                                obj,
                            );
                            t_3.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                call,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut source_text,
                t_1.live(),
                c")".as_ptr(),
            );
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t_5, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_5.p(),
                &raw const source_text,
                c" invoked".as_ptr(),
            );
            LogWithLocation(kInfo, file, line, t_5.live());
        }
        FunctionMocker::internal_AddNewExpectation_i8_ptr_i32_string_ref_tuple_Matcher_Node_ptr_re_57f3a(
            (*this).function_mocker_,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers_,
        )
    }
}

/// Prints the held value as an action's result to os.
pub unsafe fn PrintAsActionResult_bool(result: *const bool, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use UniversalPrint().
    internal_UniversalPrinter_13655::Print_bool_ref(*result, os);
}

pub unsafe fn PrintAsActionResult_const_i8_ptr(result: *const *const i8, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use UniversalPrint().
    internal_UniversalPrinter_13655::internal_Print_i8_ptr_ref_ostream_ptr_4e2dd(*result, os);
}

pub unsafe fn PrintAsActionResult_optional_EmbedderStackState(
    result: *const __Cr_optional_15d95<i32>,
    os: *mut ostream,
) {
    op_shl_char_traits_i8_i8_ptr(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use UniversalPrint().
    internal_UniversalPrinter_b752d::<__Cr_optional_15d95<i32>>::Print(result, os);
}

pub unsafe fn PrintAsActionResult_optional_i32(result: *const __Cr_optional_15d95<i32>, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use UniversalPrint().
    internal_UniversalPrinter_b752d::<__Cr_optional_15d95<i32>>::Print_optional_i32_ref(result, os);
}

pub unsafe fn PrintAsActionResult_usize(result: *const usize, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use UniversalPrint().
    internal_UniversalPrinter_13655::internal_Print_usize_ref_ostream_ptr_67c53(*result, os);
}

/// class FunctionMocker
pub static internal_FunctionMocker_fn_VTABLE_3379b: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_0cef8, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_0cef8(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_51ccc, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_d3808, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_64538, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_d2eef } },
));

pub static internal_FunctionMocker_fn_VTABLE_38435: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_1b13e, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_1b13e(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_31ff7, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_7fc95, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_bf030, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_9e101 } },
));

pub static internal_FunctionMocker_fn_VTABLE_48a22: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_83ab0, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_83ab0(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_a6118, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_2bc9f, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_eed67, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_7dfc0 } },
));

pub static internal_FunctionMocker_fn_VTABLE_41ac1: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_33904, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_33904(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_079ce, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_f0a38, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_6c01a, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_2b21d } },
));

pub static internal_FunctionMocker_fn_VTABLE_54e97: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_f451f, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_f451f(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_06e3f, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_069eb, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_3b83f, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_42d71 } },
));

pub static internal_FunctionMocker_fn_VTABLE_5629f: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_9b99a, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_9b99a(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_8daa4, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_41115, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_c801e, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_79ffa } },
));

pub static internal_FunctionMocker_fn_VTABLE_903ca: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_a5885, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_a5885(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_a11cc, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_3d0e8, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_2ba83, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_60dfb } },
));

pub static internal_FunctionMocker_fn_VTABLE_ba50d: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_90270, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_90270(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_ec0d5, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_84521, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_7b9e1, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_ddb50 } },
));

pub static internal_FunctionMocker_fn_VTABLE_0387c: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_319cc, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_319cc(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_0b6b6, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_873ae, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_80165, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_61098 } },
));

pub static internal_FunctionMocker_fn_VTABLE_69542: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_7f17c, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_7f17c(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_e8eb3, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_5d79f, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_3b1cf, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_b77cd } },
));

pub static internal_FunctionMocker_fn_VTABLE_9b4d1: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_82c52, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_82c52(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_7e54e, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_8ff08, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_99c30, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_1f98f } },
));

pub static internal_FunctionMocker_fn_VTABLE_922c2: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_d488c, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_d488c(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_d930d, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_2e414, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_7ec66, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_a648f } },
));

pub static internal_FunctionMocker_fn_VTABLE_ab6aa: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_22441, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_22441(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_d792f, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_18251, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_60763, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_9e761 } },
));

pub static internal_FunctionMocker_fn_VTABLE_d464a: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_a3f41, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_a3f41(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_66c2a, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_e3844, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_87211, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_cbe75 } },
));

pub static internal_FunctionMocker_fn_VTABLE_136ce: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_89d3c, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_89d3c(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_cf41e, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_e4e50, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_5e1f7, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_2ed72 } },
));

pub static internal_FunctionMocker_fn_VTABLE_10cd2: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_b8c7b, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_b8c7b(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_32c0f, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_d162a, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_0940c, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_32a22 } },
));

pub static internal_FunctionMocker_fn_VTABLE_48da2: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_21d6e, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_21d6e(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_39d74, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_e092e, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_72f68, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_ed679 } },
));

pub static internal_FunctionMocker_fn_VTABLE_330a5: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_0b0f0, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_0b0f0(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_607c6, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_22fd9, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_e56ac, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_948d0 } },
));

pub static internal_FunctionMocker_fn_VTABLE_63f04: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_afe30, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_afe30(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_eb06f, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_cd02c, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_05c70, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_ef33d } },
));

pub static internal_FunctionMocker_fn_VTABLE_2e3c6: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_a13a8, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_a13a8(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_c9f6e, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_98222, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_9ee73, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_686bd } },
));

pub static internal_FunctionMocker_fn_VTABLE_8f2af: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_e6bab, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_e6bab(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_2151a, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_be3da, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_6956d, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_27aaf } },
));

pub static internal_FunctionMocker_fn_VTABLE_35a55: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_5baf3, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_5baf3(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_d8ed6, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_4d923, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_cc052, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_b4547 } },
));

pub static internal_FunctionMocker_fn_VTABLE_33168: rt::Const<(rt::VTable<FunctionMocker_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FunctionMocker_vtable { destroy: FunctionMocker::internal_dtor_6b56a, delete: |p0| unsafe {
        FunctionMocker::internal_dtor_6b56a(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, ClearDefaultActionsLocked: FunctionMocker::internal_ClearDefaultActionsLocked_c4212, UntypedDescribeUninterestingCall: FunctionMocker::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_7d8c6, UntypedFindMatchingExpectation: FunctionMocker::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_11ef7, UntypedPrintArgs: FunctionMocker::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_b498c } },
));

impl FunctionMocker {
    #[inline]
    pub unsafe fn internal_ctor_20544(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_3379b.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_c5235(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_38435.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_250c6(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_48a22.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_f2f00(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_41ac1.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_2b5c1(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_54e97.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_e2052(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_5629f.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_2cd09(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_903ca.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_cab8b(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_ba50d.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_c34b7(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_0387c.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_50f04(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_69542.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_1f4ff(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_9b4d1.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_70130(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_922c2.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_85b0d(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_ab6aa.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_224dc(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_d464a.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_b2126(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_136ce.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_e25b4(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_10cd2.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_c9996(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_48da2.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_d16fa(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_330a5.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_4c322(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_63f04.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_2c061(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_2e3c6.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_d3696(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_8f2af.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_2a6bc(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_35a55.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_ctor_740b4(this: *mut Self) {
        UntypedFunctionMockerBase::ctor(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const internal_FunctionMocker_fn_VTABLE_33168.0.0.slots as *const rt::Table;
    }

    /// The destructor verifies that all expectations on this mock
    /// function have been satisfied.  If not, it will report Google Test
    /// non-fatal failures for the violations.
    #[inline]
    pub unsafe fn internal_dtor_0cef8(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_51ccc(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_1b13e(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_31ff7(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_83ab0(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_a6118(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_33904(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_079ce(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_f451f(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_06e3f(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_9b99a(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_8daa4(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_a5885(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_a11cc(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_90270(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_ec0d5(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_319cc(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_0b6b6(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_7f17c(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_e8eb3(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_82c52(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_7e54e(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_d488c(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_d930d(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_22441(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_d792f(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_a3f41(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_66c2a(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_89d3c(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_cf41e(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_b8c7b(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_32c0f(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_21d6e(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_39d74(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_0b0f0(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_607c6(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_afe30(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_eb06f(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_a13a8(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_c9f6e(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_e6bab(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_2151a(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_5baf3(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_d8ed6(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn internal_dtor_6b56a(this: *mut Self) {
        {
            rt::local!(l, GTestMutexLock);
            GTestMutexLock::ctor(l, g_gmock_mutex.p());
            let _l = rt::guard(l);
            UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(this as *mut UntypedFunctionMockerBase);
            Mock::UnregisterLocked(this as *mut UntypedFunctionMockerBase);
            Self::internal_ClearDefaultActionsLocked_c4212(this);
        }
        UntypedFunctionMockerBase::dtor(this as *mut UntypedFunctionMockerBase);
    }

    /// Returns the ON_CALL spec that matches this mock function with the
    /// given arguments; returns NULL if no matching ON_CALL is found.
    /// L = *
    #[inline]
    pub unsafe fn FindOnCallSpec_tuple_Isolate_ptr_Local_Object_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_Local_Object,
    ) -> *const internal_OnCallSpec_fn_b8747 {
        let mut it = vector_const_void_ptr::rbegin_const(&raw const (*this).base.untyped_on_call_specs_);
        while __Cr_op_ne_T_T_222_92fb3::<*const rt::c_void>(
            it,
            vector_const_void_ptr::rend_const(&raw const (*this).base.untyped_on_call_specs_),
        ) {
            let spec_ = *it.__Cr_op_deref_const_74643() as *const internal_OnCallSpec_fn_b8747;
            if internal_OnCallSpec_fn_b8747::Matches_tuple_Isolate_ptr_Local_Object_ref(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null::<internal_OnCallSpec_fn_b8747>()
    }

    #[inline]
    pub unsafe fn FindOnCallSpec_tuple_Isolate_ptr_8b82_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_8b82,
    ) -> *const internal_OnCallSpec_fn_973a4 {
        let mut it = vector_const_void_ptr::rbegin_const(&raw const (*this).base.untyped_on_call_specs_);
        while __Cr_op_ne_T_T_222_92fb3::<*const rt::c_void>(
            it,
            vector_const_void_ptr::rend_const(&raw const (*this).base.untyped_on_call_specs_),
        ) {
            let spec_ = *it.__Cr_op_deref_const_74643() as *const internal_OnCallSpec_fn_973a4;
            if internal_OnCallSpec_fn_973a4::Matches_tuple_Isolate_ptr_8b82_ref(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null::<internal_OnCallSpec_fn_973a4>()
    }

    #[inline]
    pub unsafe fn FindOnCallSpec_tuple_Isolate_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_u32,
    ) -> *const internal_OnCallSpec_fn_e6235 {
        let mut it = vector_const_void_ptr::rbegin_const(&raw const (*this).base.untyped_on_call_specs_);
        while __Cr_op_ne_T_T_222_92fb3::<*const rt::c_void>(
            it,
            vector_const_void_ptr::rend_const(&raw const (*this).base.untyped_on_call_specs_),
        ) {
            let spec_ = *it.__Cr_op_deref_const_74643() as *const internal_OnCallSpec_fn_e6235;
            if internal_OnCallSpec_fn_e6235::Matches_tuple_Isolate_ptr_u32_ref(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null::<internal_OnCallSpec_fn_e6235>()
    }

    #[inline]
    pub unsafe fn FindOnCallSpec_tuple_122e_ref(
        this: *const Self,
        args: *const tuple_122e,
    ) -> *const internal_OnCallSpec_fn_ef10f {
        let mut it = vector_const_void_ptr::rbegin_const(&raw const (*this).base.untyped_on_call_specs_);
        while __Cr_op_ne_T_T_222_92fb3::<*const rt::c_void>(
            it,
            vector_const_void_ptr::rend_const(&raw const (*this).base.untyped_on_call_specs_),
        ) {
            let spec_ = *it.__Cr_op_deref_const_74643() as *const internal_OnCallSpec_fn_ef10f;
            if internal_OnCallSpec_fn_ef10f::Matches_tuple_122e_ref(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null::<internal_OnCallSpec_fn_ef10f>()
    }

    #[inline]
    pub unsafe fn FindOnCallSpec_tuple_unique_ptr_Task_e724_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_e724,
    ) -> *const internal_OnCallSpec_fn_8da9f {
        let mut it = vector_const_void_ptr::rbegin_const(&raw const (*this).base.untyped_on_call_specs_);
        while __Cr_op_ne_T_T_222_92fb3::<*const rt::c_void>(
            it,
            vector_const_void_ptr::rend_const(&raw const (*this).base.untyped_on_call_specs_),
        ) {
            let spec_ = *it.__Cr_op_deref_const_74643() as *const internal_OnCallSpec_fn_8da9f;
            if internal_OnCallSpec_fn_8da9f::Matches_tuple_unique_ptr_Task_e724_ref(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null::<internal_OnCallSpec_fn_8da9f>()
    }

    #[inline]
    pub unsafe fn FindOnCallSpec_tuple_unique_ptr_Task_cb6d_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_cb6d,
    ) -> *const internal_OnCallSpec_fn_a8351 {
        let mut it = vector_const_void_ptr::rbegin_const(&raw const (*this).base.untyped_on_call_specs_);
        while __Cr_op_ne_T_T_222_92fb3::<*const rt::c_void>(
            it,
            vector_const_void_ptr::rend_const(&raw const (*this).base.untyped_on_call_specs_),
        ) {
            let spec_ = *it.__Cr_op_deref_const_74643() as *const internal_OnCallSpec_fn_a8351;
            if internal_OnCallSpec_fn_a8351::Matches_tuple_unique_ptr_Task_cb6d_ref(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null::<internal_OnCallSpec_fn_a8351>()
    }

    #[inline]
    pub unsafe fn FindOnCallSpec_tuple_Node_ptr_Node_ptr_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr,
    ) -> *const internal_OnCallSpec_fn_52142 {
        let mut it = vector_const_void_ptr::rbegin_const(&raw const (*this).base.untyped_on_call_specs_);
        while __Cr_op_ne_T_T_222_92fb3::<*const rt::c_void>(
            it,
            vector_const_void_ptr::rend_const(&raw const (*this).base.untyped_on_call_specs_),
        ) {
            let spec_ = *it.__Cr_op_deref_const_74643() as *const internal_OnCallSpec_fn_52142;
            if internal_OnCallSpec_fn_52142::Matches_tuple_Node_ptr_Node_ptr_ref(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null::<internal_OnCallSpec_fn_52142>()
    }

    #[inline]
    pub unsafe fn FindOnCallSpec_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr_u32,
    ) -> *const internal_OnCallSpec_fn_f3915 {
        let mut it = vector_const_void_ptr::rbegin_const(&raw const (*this).base.untyped_on_call_specs_);
        while __Cr_op_ne_T_T_222_92fb3::<*const rt::c_void>(
            it,
            vector_const_void_ptr::rend_const(&raw const (*this).base.untyped_on_call_specs_),
        ) {
            let spec_ = *it.__Cr_op_deref_const_74643() as *const internal_OnCallSpec_fn_f3915;
            if internal_OnCallSpec_fn_f3915::Matches_tuple_Node_ptr_Node_ptr_u32_ref(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null::<internal_OnCallSpec_fn_f3915>()
    }

    #[inline]
    pub unsafe fn FindOnCallSpec_tuple_Node_ptr_458a_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_458a,
    ) -> *const internal_OnCallSpec_fn_ae9c5 {
        let mut it = vector_const_void_ptr::rbegin_const(&raw const (*this).base.untyped_on_call_specs_);
        while __Cr_op_ne_T_T_222_92fb3::<*const rt::c_void>(
            it,
            vector_const_void_ptr::rend_const(&raw const (*this).base.untyped_on_call_specs_),
        ) {
            let spec_ = *it.__Cr_op_deref_const_74643() as *const internal_OnCallSpec_fn_ae9c5;
            if internal_OnCallSpec_fn_ae9c5::Matches_tuple_Node_ptr_458a_ref(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null::<internal_OnCallSpec_fn_ae9c5>()
    }

    /// Performs the default action of this mock function on the given
    /// arguments and returns the result. Asserts (or throws if
    /// exceptions are enabled) with a helpful call description if there
    /// is no valid return value. This method doesn't depend on the
    /// mutable state of this object, and thus can be called concurrently
    /// without locking.
    /// L = *
    #[inline]
    pub unsafe fn internal_PerformDefaultAction_tuple_Isolate_ptr_ref_string_ref_const_d401a(
        this: *const Self,
        args: *mut __Cr_tuple_39ed7<*mut Isolate>,
        call_description: *const basic_string<i8>,
    ) -> bool {
        let spec_ = Self::FindOnCallSpec::<*mut Isolate, __Cr_function_8eaa9<*mut Isolate>>(this, args);
        if !spec_.is_null() {
            return Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_Perform_T_const_f4fc7(
                internal_OnCallSpec_fn_75868::GetAction(spec_),
                *args,
            );
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue::<bool>::testing_Exists_ee432(), rt::EMPTY.as_ptr(), -1, &raw const message);
        DefaultValue::<bool>::testing_Get_3f89e()
    }

    #[inline]
    pub unsafe fn PerformDefaultAction_tuple_FunctionRef_fn_ref(
        this: *const Self,
        args: *mut tuple_FunctionRef_fn,
        call_description: *const basic_string<i8>,
    ) -> bool {
        let spec_ = Self::FindOnCallSpec::<FunctionRef<unsafe fn(usize) -> bool>, __Cr_function_fn_0dc22>(this, args);
        if !spec_.is_null() {
            return Action::<__Cr_function_fn_0dc22>::Perform_tuple_FunctionRef_fn(
                internal_OnCallSpec_fn_c77c6::GetAction(spec_),
                *args,
            );
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue::<bool>::testing_Exists_ee432(), rt::EMPTY.as_ptr(), -1, &raw const message);
        DefaultValue::<bool>::testing_Get_3f89e()
    }

    #[inline]
    pub unsafe fn internal_PerformDefaultAction_tuple_ref_string_ref_const_8f1ed(
        this: *const Self,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
    ) -> *const i8 {
        let spec_ = Self::FindOnCallSpec_tuple_ref::<Action<__Cr_function_7c2b3<*const i8>>>(this, args);
        if !spec_.is_null() {
            return Action::<__Cr_function_7c2b3<*const i8>>::testing_Perform_tuple_const_ac4af(
                internal_OnCallSpec_fn_f1aeb::GetAction(spec_),
                *args,
            );
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue::<*const i8>::testing_Exists_f6f1c(), rt::EMPTY.as_ptr(), -1, &raw const message);
        DefaultValue::<*const i8>::testing_Get_fc099()
    }

    #[inline]
    pub unsafe fn internal_PerformDefaultAction_tuple_ref_string_ref_const_066ae(
        this: *const Self,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
    ) -> __Cr_optional_15d95<i32> {
        let spec_ = Self::FindOnCallSpec_tuple_ref::<testing_Action_fn_ac04e>(this, args);
        if !spec_.is_null() {
            return testing_Action_fn_ac04e::testing_Perform_tuple_const_ac4af(
                internal_OnCallSpec_fn_8a91a::GetAction(spec_),
                *args,
            );
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(
            DefaultValue::<__Cr_optional_15d95<i32>>::testing_Exists_2189a(),
            rt::EMPTY.as_ptr(),
            -1,
            &raw const message,
        );
        DefaultValue::<__Cr_optional_15d95<i32>>::testing_Get_3caa4()
    }

    #[inline]
    pub unsafe fn internal_PerformDefaultAction_tuple_ref_string_ref_const_9092f(
        this: *const Self,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
    ) -> __Cr_optional_15d95<i32> {
        let spec_ = Self::FindOnCallSpec_tuple_ref::<testing_Action_fn_1387d>(this, args);
        if !spec_.is_null() {
            return testing_Action_fn_1387d::Perform(internal_OnCallSpec_fn_68677::GetAction(spec_), *args);
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(
            DefaultValue::<__Cr_optional_15d95<i32>>::testing_Exists_f7ebe(),
            rt::EMPTY.as_ptr(),
            -1,
            &raw const message,
        );
        DefaultValue::<__Cr_optional_15d95<i32>>::testing_Get_86b70()
    }

    #[inline]
    pub unsafe fn internal_PerformDefaultAction_tuple_ref_string_ref_const_da25f(
        this: *const Self,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
    ) -> usize {
        let spec_ = Self::FindOnCallSpec_tuple_ref::<Action<__Cr_function_7c2b3<usize>>>(this, args);
        if !spec_.is_null() {
            return Action::<__Cr_function_7c2b3<usize>>::testing_Perform_tuple_const_ac4af(
                internal_OnCallSpec_fn_ee30a::GetAction(spec_),
                *args,
            );
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue::<usize>::testing_Exists_8fe5d(), rt::EMPTY.as_ptr(), -1, &raw const message);
        DefaultValue::<usize>::testing_Get_998dc()
    }

    #[inline]
    pub unsafe fn PerformDefaultAction_tuple_Isolate_ptr_Local_Object_ref(
        this: *const Self,
        args: *mut tuple_Isolate_ptr_Local_Object,
        call_description: *const basic_string<i8>,
    ) -> Maybe<bool> {
        let spec_ = Self::FindOnCallSpec_tuple_Isolate_ptr_Local_Object_ref(this, args);
        if !spec_.is_null() {
            return Action::<__Cr_function_fn_ccfbc>::Perform_tuple_Isolate_ptr_Local_Object(
                internal_OnCallSpec_fn_b8747::GetAction(spec_),
                *args,
            );
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue::<Maybe<bool>>::testing_Exists_dc580(), rt::EMPTY.as_ptr(), -1, &raw const message);
        DefaultValue::<Maybe<bool>>::testing_Get_2722a()
    }

    #[inline]
    pub unsafe fn PerformDefaultAction_tuple_Isolate_ptr_8b82_ref(
        this: *const Self,
        args: *mut tuple_Isolate_ptr_8b82,
        call_description: *const basic_string<i8>,
    ) -> Maybe<u32> {
        let spec_ = Self::FindOnCallSpec_tuple_Isolate_ptr_8b82_ref(this, args);
        if !spec_.is_null() {
            return Action::<__Cr_function_fn_1027a>::Perform_tuple_Isolate_ptr_8b82(
                internal_OnCallSpec_fn_973a4::GetAction(spec_),
                *args,
            );
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue::<Maybe<u32>>::testing_Exists_44946(), rt::EMPTY.as_ptr(), -1, &raw const message);
        DefaultValue::<Maybe<u32>>::testing_Get_d27b3()
    }

    #[inline]
    pub unsafe fn internal_PerformDefaultAction_tuple_Isolate_ptr_ref_string_ref_const_1b0a2(
        this: *const Self,
        args: *mut __Cr_tuple_39ed7<*mut Isolate>,
        call_description: *const basic_string<i8>,
    ) -> MaybeLocal<Object> {
        let spec_ = Self::FindOnCallSpec::<*mut Isolate, __Cr_function_fn_96194>(this, args);
        if !spec_.is_null() {
            return Action::<__Cr_function_fn_96194>::testing_Perform_T_const_f4fc7(
                internal_OnCallSpec_fn_80b09::GetAction(spec_),
                *args,
            );
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue::<MaybeLocal<Object>>::testing_Exists_71216(), rt::EMPTY.as_ptr(), -1, &raw const message);
        DefaultValue::<MaybeLocal<Object>>::testing_Get_c87ea()
    }

    #[inline]
    pub unsafe fn PerformDefaultAction_tuple_Isolate_ptr_u32_ref(
        this: *const Self,
        args: *mut tuple_Isolate_ptr_u32,
        call_description: *const basic_string<i8>,
    ) -> MaybeLocal<SharedArrayBuffer> {
        let spec_ = Self::FindOnCallSpec_tuple_Isolate_ptr_u32_ref(this, args);
        if !spec_.is_null() {
            return Action::<__Cr_function_fn_3eedd>::Perform_tuple_Isolate_ptr_u32(
                internal_OnCallSpec_fn_e6235::GetAction(spec_),
                *args,
            );
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(
            DefaultValue::<MaybeLocal<SharedArrayBuffer>>::testing_Exists_79a80(),
            rt::EMPTY.as_ptr(),
            -1,
            &raw const message,
        );
        DefaultValue::<MaybeLocal<SharedArrayBuffer>>::testing_Get_02dfe()
    }

    #[inline]
    pub unsafe fn PerformDefaultAction_tuple_Node_ptr_ref(
        this: *const Self,
        args: *mut __Cr_tuple_39ed7<*mut Node>,
        call_description: *const basic_string<i8>,
    ) -> Reduction {
        let spec_ = Self::FindOnCallSpec::<*mut Node, __Cr_function_8eaa9<*mut Node, Reduction>>(this, args);
        if !spec_.is_null() {
            return testing_Action_fn_800e0::testing_Perform_T_const_f4fc7(
                internal_OnCallSpec_fn_3a1ff::GetAction(spec_),
                *args,
            );
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue::<Reduction>::testing_Exists_deaaa(), rt::EMPTY.as_ptr(), -1, &raw const message);
        DefaultValue::<Reduction>::testing_Get_0d64b()
    }

    #[inline]
    pub unsafe fn internal_PerformDefaultAction_tuple_ref_string_ref_const_67226(
        this: *const Self,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_ref::<Action<__Cr_function_fn_d0930>>(this, args);
        if !spec_.is_null() {
            Action::<__Cr_function_fn_d0930>::testing_Perform_tuple_const_579f5(
                internal_OnCallSpec_fn_171b6::GetAction(spec_),
                *args,
            );
            return;
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue_void::Exists(), rt::EMPTY.as_ptr(), -1, &raw const message);
    }

    #[inline]
    pub unsafe fn PerformDefaultAction_tuple_GCConfig_ref(
        this: *const Self,
        args: *mut __Cr_tuple_39ed7<GCConfig>,
        call_description: *const basic_string<i8>,
    ) {
        let spec_ =
            Self::FindOnCallSpec::<GCConfig, __Cr_function_703b7<*const __policy_storage, *mut GCConfig>>(this, args);
        if !spec_.is_null() {
            testing_Action_fn_dd7b1::Perform_tuple_GCConfig(internal_OnCallSpec_fn_fd7a1::GetAction(spec_), *args);
            return;
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue_void::Exists(), rt::EMPTY.as_ptr(), -1, &raw const message);
    }

    #[inline]
    pub unsafe fn PerformDefaultAction_tuple_122e_ref(
        this: *const Self,
        args: *mut tuple_122e,
        call_description: *const basic_string<i8>,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_122e_ref(this, args);
        if !spec_.is_null() {
            Action::<__Cr_function_fn_d6036>::Perform_tuple_122e(
                internal_OnCallSpec_fn_ef10f::GetAction(spec_),
                tuple_122e::new_tuple_122e_ref(args),
            );
            return;
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue_void::Exists(), rt::EMPTY.as_ptr(), -1, &raw const message);
    }

    #[inline]
    pub unsafe fn PerformDefaultAction_tuple_unique_ptr_Task_e724_ref(
        this: *const Self,
        args: *mut tuple_unique_ptr_Task_e724,
        call_description: *const basic_string<i8>,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_unique_ptr_Task_e724_ref(this, args);
        if !spec_.is_null() {
            Action::<__Cr_function_fn_83133>::Perform_tuple_unique_ptr_Task_e724(
                internal_OnCallSpec_fn_8da9f::GetAction(spec_),
                tuple_unique_ptr_Task_e724::new_tuple_unique_ptr_Task_e724_ref(args),
            );
            return;
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue_void::Exists(), rt::EMPTY.as_ptr(), -1, &raw const message);
    }

    #[inline]
    pub unsafe fn PerformDefaultAction_tuple_unique_ptr_Task_cb6d_ref(
        this: *const Self,
        args: *mut tuple_unique_ptr_Task_cb6d,
        call_description: *const basic_string<i8>,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_unique_ptr_Task_cb6d_ref(this, args);
        if !spec_.is_null() {
            Action::<__Cr_function_fn_5b4b3>::Perform_tuple_unique_ptr_Task_cb6d(
                internal_OnCallSpec_fn_a8351::GetAction(spec_),
                tuple_unique_ptr_Task_cb6d::new_tuple_unique_ptr_Task_cb6d_ref(args),
            );
            return;
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue_void::Exists(), rt::EMPTY.as_ptr(), -1, &raw const message);
    }

    #[inline]
    pub unsafe fn PerformDefaultAction_tuple_Node_ptr_Node_ptr_ref(
        this: *const Self,
        args: *mut tuple_Node_ptr_Node_ptr,
        call_description: *const basic_string<i8>,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_Node_ptr_Node_ptr_ref(this, args);
        if !spec_.is_null() {
            Action::<__Cr_function_fn_e17d7>::Perform_tuple_Node_ptr_Node_ptr(
                internal_OnCallSpec_fn_52142::GetAction(spec_),
                *args,
            );
            return;
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue_void::Exists(), rt::EMPTY.as_ptr(), -1, &raw const message);
    }

    #[inline]
    pub unsafe fn PerformDefaultAction_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *const Self,
        args: *mut tuple_Node_ptr_Node_ptr_u32,
        call_description: *const basic_string<i8>,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_Node_ptr_Node_ptr_u32_ref(this, args);
        if !spec_.is_null() {
            Action::<__Cr_function_fn_8b189>::Perform_tuple_Node_ptr_Node_ptr_u32(
                internal_OnCallSpec_fn_f3915::GetAction(spec_),
                *args,
            );
            return;
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue_void::Exists(), rt::EMPTY.as_ptr(), -1, &raw const message);
    }

    #[inline]
    pub unsafe fn PerformDefaultAction_tuple_Node_ptr_458a_ref(
        this: *const Self,
        args: *mut tuple_Node_ptr_458a,
        call_description: *const basic_string<i8>,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_Node_ptr_458a_ref(this, args);
        if !spec_.is_null() {
            Action::<__Cr_function_fn_28431>::Perform_tuple_Node_ptr_458a(
                internal_OnCallSpec_fn_ae9c5::GetAction(spec_),
                *args,
            );
            return;
        }
        let mut message = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        Assert(DefaultValue_void::Exists(), rt::EMPTY.as_ptr(), -1, &raw const message);
    }

    /// Implements UntypedFunctionMockerBase::ClearDefaultActionsLocked():
    /// clears the ON_CALL()s set on this mock function.
    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_51ccc(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_75868;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_75868::internal_dtor_c1c7f(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_31ff7(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_c77c6;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_c77c6::internal_dtor_0eec3(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_a6118(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_f1aeb;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_f1aeb::internal_dtor_2426f(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_079ce(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_8a91a;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_8a91a::internal_dtor_81640(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_06e3f(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_68677;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_68677::internal_dtor_b9861(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_8daa4(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_ee30a;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_ee30a::internal_dtor_08c1b(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_a11cc(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_b8747;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_b8747::internal_dtor_f476a(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_ec0d5(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_973a4;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_973a4::internal_dtor_fa4ea(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_0b6b6(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_80b09;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_80b09::internal_dtor_68d73(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_e8eb3(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_e6235;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_e6235::internal_dtor_29fb2(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_7e54e(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_3a1ff;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_3a1ff::internal_dtor_3bdb6(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_d930d(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_171b6;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_171b6::internal_dtor_c9dbc(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_d792f(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_f178b;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_f178b::internal_dtor_c45d8(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_66c2a(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_fd7a1;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_fd7a1::internal_dtor_dfc69(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_cf41e(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_8ce2f;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_8ce2f::internal_dtor_4a3ab(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_32c0f(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_ef10f;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_ef10f::internal_dtor_f3950(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_39d74(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_8da9f;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_8da9f::internal_dtor_62056(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_607c6(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_a8351;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_a8351::internal_dtor_8afcb(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_eb06f(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_88a5d;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_88a5d::internal_dtor_d042d(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_c9f6e(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_73fad;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_73fad::internal_dtor_d2a28(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_2151a(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_52142;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_52142::internal_dtor_d2c9c(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_d8ed6(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_f3915;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_f3915::internal_dtor_7a258(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    #[inline]
    pub unsafe fn internal_ClearDefaultActionsLocked_c4212(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        let mut specs_to_delete = vector_const_void_ptr::new();
        let _specs_to_delete = rt::guard(&raw mut specs_to_delete);
        vector_const_void_ptr::swap(&raw mut (*this).base.untyped_on_call_specs_, &raw mut specs_to_delete);
        MutexBase::unlock(g_gmock_mutex.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::new_T_56(vector_const_void_ptr::begin(&raw mut specs_to_delete));
        while !op_eq_194::<*const rt::c_void>(it, vector_const_void_ptr::end(&raw mut specs_to_delete)) {
            let p_1 = *it.op_deref() as *mut internal_OnCallSpec_fn_ae9c5;
            if !p_1.is_null() {
                internal_OnCallSpec_fn_ae9c5::internal_dtor_743b1(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::__Cr_op_inc_9f5ff(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(g_gmock_mutex.p());
    }

    /// Returns the result of invoking this mock function with the given
    /// arguments.  This function can be safely called from multiple
    /// threads concurrently.
    #[inline]
    pub unsafe fn internal_Invoke_Isolate_ptr_fbe39(this: *mut Self, args: *mut Isolate) -> bool {
        Self::internal_InvokeWith_tuple_Isolate_ptr_ref_0e992(
            this,
            &mut __Cr_tuple_39ed7::<*mut Isolate>::__Cr_new_T_617_7c417(args),
        )
    }

    #[inline]
    pub unsafe fn Invoke_FunctionRef_fn(this: *mut Self, args: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        Self::InvokeWith_tuple_FunctionRef_fn_ref(this, &mut tuple_FunctionRef_fn::__Cr_new_T_617_7c417(args))
    }

    #[inline]
    pub unsafe fn internal_Invoke_b2dee(this: *mut Self) -> *const i8 {
        Self::internal_InvokeWith_tuple_ref_13d16(this, &mut rt::zeroed!(__Cr_tuple_ae173))
    }

    #[inline]
    pub unsafe fn internal_Invoke_7add3(this: *mut Self) -> __Cr_optional_15d95<i32> {
        Self::internal_InvokeWith_tuple_ref_1eea5(this, &mut rt::zeroed!(__Cr_tuple_ae173))
    }

    #[inline]
    pub unsafe fn internal_Invoke_916b1(this: *mut Self) -> __Cr_optional_15d95<i32> {
        Self::internal_InvokeWith_tuple_ref_47472(this, &mut rt::zeroed!(__Cr_tuple_ae173))
    }

    #[inline]
    pub unsafe fn internal_Invoke_97de2(this: *mut Self) -> usize {
        Self::internal_InvokeWith_tuple_ref_93a3f(this, &mut rt::zeroed!(__Cr_tuple_ae173))
    }

    #[inline]
    pub unsafe fn Invoke_Isolate_ptr_Local_Object(
        this: *mut Self,
        args: *mut Isolate,
        args_2: Local<Object>,
    ) -> Maybe<bool> {
        Self::InvokeWith_tuple_Isolate_ptr_Local_Object_ref(
            this,
            &mut tuple_Isolate_ptr_Local_Object::new_Isolate_ptr_Local_Object_0(args, args_2),
        )
    }

    #[inline]
    pub unsafe fn Invoke_Isolate_ptr_Local_SharedArrayBuffer(
        this: *mut Self,
        args: *mut Isolate,
        args_2: Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        Self::InvokeWith_tuple_Isolate_ptr_8b82_ref(
            this,
            &mut tuple_Isolate_ptr_8b82::new_Isolate_ptr_33db(args, args_2),
        )
    }

    #[inline]
    pub unsafe fn internal_Invoke_Isolate_ptr_dbb55(this: *mut Self, args: *mut Isolate) -> MaybeLocal<Object> {
        Self::internal_InvokeWith_tuple_Isolate_ptr_ref_b287d(
            this,
            &mut __Cr_tuple_39ed7::<*mut Isolate>::__Cr_new_T_617_7c417(args),
        )
    }

    #[inline]
    pub unsafe fn Invoke_Isolate_ptr_u32(
        this: *mut Self,
        args: *mut Isolate,
        args_2: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        Self::InvokeWith_tuple_Isolate_ptr_u32_ref(
            this,
            &mut tuple_Isolate_ptr_u32::new_Isolate_ptr_u32_0(args, args_2),
        )
    }

    #[inline]
    pub unsafe fn internal_Invoke_Node_ptr_76704(this: *mut Self, args: *mut Node) -> Reduction {
        Self::internal_InvokeWith_tuple_Node_ptr_ref_b1e03(
            this,
            &mut __Cr_tuple_39ed7::<*mut Node>::__Cr_new_T_617_7c417(args),
        )
    }

    #[inline]
    pub unsafe fn internal_Invoke_cc88f(this: *mut Self) {
        Self::internal_InvokeWith_tuple_ref_80e0e(this, &mut rt::zeroed!(__Cr_tuple_ae173));
    }

    #[inline]
    pub unsafe fn Invoke_EmbedderStackState(this: *mut Self, args: EmbedderStackState) {
        Self::InvokeWith_tuple_EmbedderStackState_ref(this, &mut __Cr_tuple_39ed7::<i32>::__Cr_new_T_617_7c417(args));
    }

    #[inline]
    pub unsafe fn Invoke_GCConfig(this: *mut Self, args: GCConfig) {
        Self::InvokeWith_tuple_GCConfig_ref(this, &mut __Cr_tuple_39ed7::<GCConfig>::__Cr_new_T_617_7c417(args));
    }

    #[inline]
    pub unsafe fn Invoke_f64(this: *mut Self, args: f64) {
        Self::InvokeWith_tuple_f64_ref(this, &mut __Cr_tuple_39ed7::<f64>::__Cr_new_T_617_7c417(args));
    }

    #[inline]
    pub unsafe fn Invoke_unique_ptr_IdleTask(
        this: *mut Self,
        mut args: unique_ptr_IdleTask,
        args_2: *const SourceLocation,
    ) {
        let _args = rt::guard(&raw mut args);
        Self::InvokeWith_tuple_122e_ref(this, &mut rt::scoped(tuple_122e::new_e72e(&raw mut args, args_2)).0);
    }

    #[inline]
    pub unsafe fn Invoke_unique_ptr_Task_SourceLocation_ref(
        this: *mut Self,
        mut args: __Cr_unique_ptr_Task_abff1,
        args_2: *const SourceLocation,
    ) {
        let _args = rt::guard(&raw mut args);
        Self::InvokeWith_tuple_unique_ptr_Task_e724_ref(
            this,
            &mut rt::scoped(tuple_unique_ptr_Task_e724::new_unique_ptr_Task_13ce(&raw mut args, args_2)).0,
        );
    }

    #[inline]
    pub unsafe fn Invoke_unique_ptr_Task_f64_SourceLocation_ref(
        this: *mut Self,
        mut args: __Cr_unique_ptr_Task_abff1,
        mut args_2: f64,
        args_3: *const SourceLocation,
    ) {
        let _args = rt::guard(&raw mut args);
        Self::InvokeWith_tuple_unique_ptr_Task_cb6d_ref(
            this,
            &mut rt::scoped(tuple_unique_ptr_Task_cb6d::new_unique_ptr_Task_92d2(
                &raw mut args,
                &raw mut args_2,
                args_3,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn Invoke_usize(this: *mut Self, args: usize) {
        Self::InvokeWith_tuple_usize_ref(this, &mut __Cr_tuple_39ed7::<usize>::__Cr_new_T_617_7c417(args));
    }

    #[inline]
    pub unsafe fn internal_Invoke_Node_ptr_5fde6(this: *mut Self, args: *mut Node) {
        Self::internal_InvokeWith_tuple_Node_ptr_ref_39281(
            this,
            &mut __Cr_tuple_39ed7::<*mut Node>::__Cr_new_T_617_7c417(args),
        );
    }

    #[inline]
    pub unsafe fn Invoke_Node_ptr_Node_ptr(this: *mut Self, args: *mut Node, args_2: *mut Node) {
        Self::InvokeWith_tuple_Node_ptr_Node_ptr_ref(
            this,
            &mut tuple_Node_ptr_Node_ptr::new_Node_ptr_ref(args, args_2),
        );
    }

    #[inline]
    pub unsafe fn Invoke_Node_ptr_Node_ptr_u32(this: *mut Self, args: *mut Node, args_2: *mut Node, args_3: u32) {
        Self::InvokeWith_tuple_Node_ptr_Node_ptr_u32_ref(
            this,
            &mut tuple_Node_ptr_Node_ptr_u32::new_Node_ptr_Node_ptr_u32_0(args, args_2, args_3),
        );
    }

    #[inline]
    pub unsafe fn Invoke_Node_ptr_Node_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        args: *mut Node,
        args_2: *mut Node,
        args_3: *mut Node,
        args_4: *mut Node,
    ) {
        Self::InvokeWith_tuple_Node_ptr_458a_ref(
            this,
            &mut tuple_Node_ptr_458a::new_Node_ptr_d032(args, args_2, args_3, args_4),
        );
    }

    #[inline]
    pub unsafe fn With_Matcher_Isolate_ptr_Matcher_Local_Object(
        ret: *mut MockSpec<tuple_b8cb>,
        this: *mut Self,
        m: *mut Matcher<*mut Isolate>,
        m_2: *mut Matcher<Local<Object>>,
    ) {
        *ret = {
            rt::temp!(t_1, tuple_b8cb);
            make_tuple_a29b(t_1.p(), m, m_2);
            MockSpec::<tuple_b8cb>::new_tuple_b8cb_ref(this, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn With_Matcher_Isolate_ptr_Matcher_Local_SharedArrayBu(
        ret: *mut MockSpec<tuple_0804>,
        this: *mut Self,
        m: *mut Matcher<*mut Isolate>,
        m_2: *mut Matcher<Local<SharedArrayBuffer>>,
    ) {
        *ret = {
            rt::temp!(t_1, tuple_0804);
            make_tuple_f8b0(t_1.p(), m, m_2);
            MockSpec::<tuple_0804>::new_tuple_0804_ref(this, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn With_Matcher_Isolate_ptr_Matcher_u32(
        ret: *mut MockSpec<tuple_Matcher_Isolate_ptr_Matcher_u32>,
        this: *mut Self,
        m: *mut Matcher<*mut Isolate>,
        m_2: *mut Matcher<u32>,
    ) {
        *ret = {
            rt::temp!(t_1, tuple_Matcher_Isolate_ptr_Matcher_u32);
            make_tuple_Matcher_Isolate_ptr_Matcher_u32(t_1.p(), m, m_2);
            MockSpec::<tuple_Matcher_Isolate_ptr_Matcher_u32>::new_tuple_Matcher_Isolate_ptr_Matcher_u32_ref(
                this,
                t_1.live(),
            )
        };
    }

    #[inline]
    pub unsafe fn With_Matcher_GCConfig(
        ret: *mut internal_MockSpec_fn_a2b42,
        this: *mut Self,
        m: *mut Matcher<GCConfig>,
    ) {
        *ret = {
            rt::temp!(t_1, __Cr_tuple_39ed7<Matcher<GCConfig>>);
            make_tuple_Matcher_GCConfig(t_1.p(), m);
            internal_MockSpec_fn_a2b42::new_tuple_Matcher_GCConfig_ref(this, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn With_Matcher_f64(ret: *mut internal_MockSpec_fn_a9d77, this: *mut Self, m: *mut Matcher<f64>) {
        *ret = {
            rt::temp!(t_1, __Cr_tuple_39ed7<Matcher<f64>>);
            make_tuple_Matcher_f64(t_1.p(), m);
            internal_MockSpec_fn_a9d77::new_tuple_Matcher_f64_ref(this, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn With_Matcher_unique_ptr_Task(
        ret: *mut MockSpec<tuple_fe2e>,
        this: *mut Self,
        m: *mut Matcher<__Cr_unique_ptr_Task_abff1>,
        m_2: *mut Matcher<*const SourceLocation, SourceLocation>,
    ) {
        *ret = {
            rt::temp!(t_1, tuple_fe2e);
            make_tuple_e74e(t_1.p(), m, m_2);
            MockSpec::<tuple_fe2e>::new_tuple_fe2e_ref(this, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn With_Matcher_usize(ret: *mut internal_MockSpec_fn_079f7, this: *mut Self, m: *mut Matcher<usize>) {
        *ret = {
            rt::temp!(t_1, __Cr_tuple_39ed7<Matcher<usize>>);
            make_tuple_Matcher_usize(t_1.p(), m);
            internal_MockSpec_fn_079f7::new_tuple_Matcher_usize_ref(this, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn With_Matcher_Node_ptr_Matcher_Node_ptr(
        ret: *mut MockSpec<tuple_Matcher_Node_ptr_829d>,
        this: *mut Self,
        m: *mut Matcher<*mut Node>,
        m_2: *mut Matcher<*mut Node>,
    ) {
        *ret = {
            rt::temp!(t_1, tuple_Matcher_Node_ptr_829d);
            make_tuple_Matcher_Node_ptr_41fb(t_1.p(), m, m_2);
            MockSpec::<tuple_Matcher_Node_ptr_829d>::new_tuple_Matcher_Node_ptr_829d_ref(this, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn With_Matcher_Node_ptr_Matcher_Node_ptr_Matcher_Node_(
        ret: *mut MockSpec<tuple_Matcher_Node_ptr_c7d4>,
        this: *mut Self,
        m: *mut Matcher<*mut Node>,
        m_2: *mut Matcher<*mut Node>,
        m_3: *mut Matcher<*mut Node>,
        m_4: *mut Matcher<*mut Node>,
    ) {
        *ret = {
            rt::temp!(t_1, tuple_Matcher_Node_ptr_c7d4);
            make_tuple_Matcher_Node_ptr_5dd3(t_1.p(), m, m_2, m_3, m_4);
            MockSpec::<tuple_Matcher_Node_ptr_c7d4>::new_tuple_Matcher_Node_ptr_c7d4_ref(this, t_1.live())
        };
    }

    /// Adds and returns a default action spec for this mock function.
    #[inline]
    pub unsafe fn AddNewOnCallSpec_tuple_Matcher_Isolate_ptr_ref(
        this: *mut Self,
        file: *const i8,
        line: i32,
        m: *const __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
    ) -> *mut internal_OnCallSpec_fn_75868 {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let on_call_spec =
            rt::operator_new(size_of::<internal_OnCallSpec_fn_75868>()) as *mut internal_OnCallSpec_fn_75868;
        internal_OnCallSpec_fn_75868::ctor_tuple_Matcher_Isolate_ptr_ref(on_call_spec, file, line, m);
        vector_const_void_ptr::__Cr_push_back_T_780bf(
            &raw mut (*this).base.untyped_on_call_specs_,
            on_call_spec as *const rt::c_void,
        );
        on_call_spec
    }

    #[inline]
    pub unsafe fn AddNewOnCallSpec(
        this: *mut Self,
        file: *const i8,
        line: i32,
        m: *const tuple_b8cb,
    ) -> *mut internal_OnCallSpec_fn_b8747 {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let on_call_spec =
            rt::operator_new(size_of::<internal_OnCallSpec_fn_b8747>()) as *mut internal_OnCallSpec_fn_b8747;
        internal_OnCallSpec_fn_b8747::ctor(on_call_spec, file, line, m);
        vector_const_void_ptr::__Cr_push_back_T_780bf(
            &raw mut (*this).base.untyped_on_call_specs_,
            on_call_spec as *const rt::c_void,
        );
        on_call_spec
    }

    /// Adds and returns an expectation spec for this mock function.
    #[inline]
    pub unsafe fn internal_AddNewExpectation_i8_ptr_i32_string_ref_tuple_Matcher_Isolate_ptr_f50ec(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
    ) -> *mut internal_TypedExpectation_fn_0a38c {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_0a38c>())
            as *mut internal_TypedExpectation_fn_0a38c;
        internal_TypedExpectation_fn_0a38c::internal_ctor_FunctionMocker_fn_ptr_i8_ptr_i32_string_ref_tup_21703(
            expectation,
            this,
            file,
            line,
            source_text,
            m,
        );
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_ea49a(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn internal_AddNewExpectation_i8_ptr_i32_string_ref_tuple_ref_9adc1(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_ae173,
    ) -> *mut internal_TypedExpectation_fn_4ad7a {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_4ad7a>())
            as *mut internal_TypedExpectation_fn_4ad7a;
        internal_TypedExpectation_fn_4ad7a::internal_ctor_FunctionMocker_fn_ptr_i8_ptr_i32_string_ref_tup_c02d4(
            expectation,
            this,
            file,
            line,
            source_text,
            m,
        );
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_6bbcf(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn AddNewExpectation_tuple_b8cb_ref(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const tuple_b8cb,
    ) -> *mut internal_TypedExpectation_fn_40b6e {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_40b6e>())
            as *mut internal_TypedExpectation_fn_40b6e;
        internal_TypedExpectation_fn_40b6e::ctor_tuple_b8cb_ref(expectation, this, file, line, source_text, m);
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_0f369(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn AddNewExpectation_tuple_0804_ref(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const tuple_0804,
    ) -> *mut internal_TypedExpectation_fn_bd0b6 {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_bd0b6>())
            as *mut internal_TypedExpectation_fn_bd0b6;
        internal_TypedExpectation_fn_bd0b6::ctor_tuple_0804_ref(expectation, this, file, line, source_text, m);
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_d4a18(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn internal_AddNewExpectation_i8_ptr_i32_string_ref_tuple_Matcher_Isolate_ptr_1d2c7(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
    ) -> *mut internal_TypedExpectation_fn_e88a1 {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_e88a1>())
            as *mut internal_TypedExpectation_fn_e88a1;
        internal_TypedExpectation_fn_e88a1::internal_ctor_FunctionMocker_fn_ptr_i8_ptr_i32_string_ref_tup_96836(
            expectation,
            this,
            file,
            line,
            source_text,
            m,
        );
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_2a618(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn AddNewExpectation_tuple_Matcher_Isolate_ptr_Matcher_u32_ref(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const tuple_Matcher_Isolate_ptr_Matcher_u32,
    ) -> *mut internal_TypedExpectation_fn_51e9f {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_51e9f>())
            as *mut internal_TypedExpectation_fn_51e9f;
        internal_TypedExpectation_fn_51e9f::ctor_tuple_Matcher_Isolate_ptr_Matcher_u32_ref(
            expectation,
            this,
            file,
            line,
            source_text,
            m,
        );
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_b57d7(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn internal_AddNewExpectation_i8_ptr_i32_string_ref_tuple_Matcher_Node_ptr_re_12b20(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<*mut Node>>,
    ) -> *mut internal_TypedExpectation_fn_e2b09 {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_e2b09>())
            as *mut internal_TypedExpectation_fn_e2b09;
        internal_TypedExpectation_fn_e2b09::internal_ctor_FunctionMocker_fn_ptr_i8_ptr_i32_string_ref_tup_85544(
            expectation,
            this,
            file,
            line,
            source_text,
            m,
        );
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_3f902(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn internal_AddNewExpectation_i8_ptr_i32_string_ref_tuple_ref_5b6d0(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_ae173,
    ) -> *mut internal_TypedExpectation_fn_f1f5f {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_f1f5f>())
            as *mut internal_TypedExpectation_fn_f1f5f;
        internal_TypedExpectation_fn_f1f5f::internal_ctor_FunctionMocker_fn_ptr_i8_ptr_i32_string_ref_tup_be490(
            expectation,
            this,
            file,
            line,
            source_text,
            m,
        );
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_9d9b2(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn AddNewExpectation_tuple_Matcher_GCConfig_ref(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<GCConfig>>,
    ) -> *mut internal_TypedExpectation_fn_a107c {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_a107c>())
            as *mut internal_TypedExpectation_fn_a107c;
        internal_TypedExpectation_fn_a107c::ctor_tuple_Matcher_GCConfig_ref(
            expectation,
            this,
            file,
            line,
            source_text,
            m,
        );
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_20e5b(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn AddNewExpectation_tuple_Matcher_f64_ref(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<f64>>,
    ) -> *mut internal_TypedExpectation_fn_93854 {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_93854>())
            as *mut internal_TypedExpectation_fn_93854;
        internal_TypedExpectation_fn_93854::ctor_tuple_Matcher_f64_ref(expectation, this, file, line, source_text, m);
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_1388c(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn AddNewExpectation_tuple_fe2e_ref(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const tuple_fe2e,
    ) -> *mut internal_TypedExpectation_fn_288ca {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_288ca>())
            as *mut internal_TypedExpectation_fn_288ca;
        internal_TypedExpectation_fn_288ca::ctor_tuple_fe2e_ref(expectation, this, file, line, source_text, m);
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_7df42(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn AddNewExpectation_tuple_Matcher_usize_ref(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<usize>>,
    ) -> *mut internal_TypedExpectation_fn_94e9d {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_94e9d>())
            as *mut internal_TypedExpectation_fn_94e9d;
        internal_TypedExpectation_fn_94e9d::ctor_tuple_Matcher_usize_ref(expectation, this, file, line, source_text, m);
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_1da2f(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn internal_AddNewExpectation_i8_ptr_i32_string_ref_tuple_Matcher_Node_ptr_re_57f3a(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const __Cr_tuple_39ed7<Matcher<*mut Node>>,
    ) -> *mut internal_TypedExpectation_fn_466db {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_466db>())
            as *mut internal_TypedExpectation_fn_466db;
        internal_TypedExpectation_fn_466db::internal_ctor_FunctionMocker_fn_ptr_i8_ptr_i32_string_ref_tup_01c2f(
            expectation,
            this,
            file,
            line,
            source_text,
            m,
        );
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_82c17(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn AddNewExpectation_tuple_Matcher_Node_ptr_829d_ref(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const tuple_Matcher_Node_ptr_829d,
    ) -> *mut internal_TypedExpectation_fn_d81f1 {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_d81f1>())
            as *mut internal_TypedExpectation_fn_d81f1;
        internal_TypedExpectation_fn_d81f1::ctor_tuple_Matcher_Node_ptr_829d_ref(
            expectation,
            this,
            file,
            line,
            source_text,
            m,
        );
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_d5b7f(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    #[inline]
    pub unsafe fn AddNewExpectation_tuple_Matcher_Node_ptr_c7d4_ref(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const basic_string<i8>,
        m: *const tuple_Matcher_Node_ptr_c7d4,
    ) -> *mut internal_TypedExpectation_fn_2d598 {
        Mock::RegisterUseByOnCallOrExpectCall(
            UntypedFunctionMockerBase::MockObject(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<internal_TypedExpectation_fn_2d598>())
            as *mut internal_TypedExpectation_fn_2d598;
        internal_TypedExpectation_fn_2d598::ctor_tuple_Matcher_Node_ptr_c7d4_ref(
            expectation,
            this,
            file,
            line,
            source_text,
            m,
        );
        let mut untyped_expectation =
            <shared_ptr<ExpectationBase>>::__Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_d54b2(
                expectation,
            );
        let _untyped_expectation = rt::guard(&raw mut untyped_expectation);
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        vector_shared_ptr_ExpectationBase::__Cr_push_back_T_83bbd(
            &raw mut (*this).base.untyped_expectations_,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::internal_get_const_e4aa4(g_gmock_implicit_sequence.p());
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t_2, Expectation);
                Expectation::ctor_shared_ptr_ExpectationBase_ref(t_2.p(), &raw const untyped_expectation);
                Sequence::AddExpectation(implicit_sequence, t_2.live());
            }
        }
        expectation
    }

    // Some utilities needed for implementing UntypedInvokeWith().

    /// Describes what default action will be performed for the given
    /// arguments.
    /// L = *
    #[inline]
    pub unsafe fn DescribeDefaultActionTo_tuple_Isolate_ptr_Local_Object_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_Local_Object,
        os: *mut ostream,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_Isolate_ptr_Local_Object_ref(this, args);
        if spec_.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"returning default value.\n".as_ptr());
        } else {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(os, c"taking default action specified at:\n".as_ptr()),
                        {
                            FormatFileLocation(t_1.p(), (*spec_).base.file(), (*spec_).base.line());
                            t_1.live()
                        },
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn DescribeDefaultActionTo_tuple_Isolate_ptr_8b82_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_8b82,
        os: *mut ostream,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_Isolate_ptr_8b82_ref(this, args);
        if spec_.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"returning default value.\n".as_ptr());
        } else {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(os, c"taking default action specified at:\n".as_ptr()),
                        {
                            FormatFileLocation(t_1.p(), (*spec_).base.file(), (*spec_).base.line());
                            t_1.live()
                        },
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn DescribeDefaultActionTo_tuple_Isolate_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_u32,
        os: *mut ostream,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_Isolate_ptr_u32_ref(this, args);
        if spec_.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"returning default value.\n".as_ptr());
        } else {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(os, c"taking default action specified at:\n".as_ptr()),
                        {
                            FormatFileLocation(t_1.p(), (*spec_).base.file(), (*spec_).base.line());
                            t_1.live()
                        },
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_8d10c(
        this: *const Self,
        args: *const __Cr_tuple_ae173,
        os: *mut ostream,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_ref::<Action<__Cr_function_fn_d0930>>(this, args);
        if spec_.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"returning directly.\n".as_ptr());
        } else {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(os, c"taking default action specified at:\n".as_ptr()),
                        {
                            FormatFileLocation(t_1.p(), (*spec_).base.file(), (*spec_).base.line());
                            t_1.live()
                        },
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn DescribeDefaultActionTo_tuple_122e_ref(this: *const Self, args: *const tuple_122e, os: *mut ostream) {
        let spec_ = Self::FindOnCallSpec_tuple_122e_ref(this, args);
        if spec_.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"returning directly.\n".as_ptr());
        } else {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(os, c"taking default action specified at:\n".as_ptr()),
                        {
                            FormatFileLocation(t_1.p(), (*spec_).base.file(), (*spec_).base.line());
                            t_1.live()
                        },
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn DescribeDefaultActionTo_tuple_unique_ptr_Task_e724_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_e724,
        os: *mut ostream,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_unique_ptr_Task_e724_ref(this, args);
        if spec_.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"returning directly.\n".as_ptr());
        } else {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(os, c"taking default action specified at:\n".as_ptr()),
                        {
                            FormatFileLocation(t_1.p(), (*spec_).base.file(), (*spec_).base.line());
                            t_1.live()
                        },
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn DescribeDefaultActionTo_tuple_unique_ptr_Task_cb6d_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_cb6d,
        os: *mut ostream,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_unique_ptr_Task_cb6d_ref(this, args);
        if spec_.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"returning directly.\n".as_ptr());
        } else {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(os, c"taking default action specified at:\n".as_ptr()),
                        {
                            FormatFileLocation(t_1.p(), (*spec_).base.file(), (*spec_).base.line());
                            t_1.live()
                        },
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn DescribeDefaultActionTo_tuple_Node_ptr_Node_ptr_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr,
        os: *mut ostream,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_Node_ptr_Node_ptr_ref(this, args);
        if spec_.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"returning directly.\n".as_ptr());
        } else {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(os, c"taking default action specified at:\n".as_ptr()),
                        {
                            FormatFileLocation(t_1.p(), (*spec_).base.file(), (*spec_).base.line());
                            t_1.live()
                        },
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn DescribeDefaultActionTo_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr_u32,
        os: *mut ostream,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_Node_ptr_Node_ptr_u32_ref(this, args);
        if spec_.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"returning directly.\n".as_ptr());
        } else {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(os, c"taking default action specified at:\n".as_ptr()),
                        {
                            FormatFileLocation(t_1.p(), (*spec_).base.file(), (*spec_).base.line());
                            t_1.live()
                        },
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn DescribeDefaultActionTo_tuple_Node_ptr_458a_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_458a,
        os: *mut ostream,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_Node_ptr_458a_ref(this, args);
        if spec_.is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c"returning directly.\n".as_ptr());
        } else {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(os, c"taking default action specified at:\n".as_ptr()),
                        {
                            FormatFileLocation(t_1.p(), (*spec_).base.file(), (*spec_).base.line());
                            t_1.live()
                        },
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
    }

    /// Writes a message that the call is uninteresting (i.e. neither
    /// explicitly expected nor explicitly unexpected) to the given
    /// ostream.
    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_d3808(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<*mut Isolate>;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_30155::<*mut Isolate, Isolate, bool>(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        internal_UniversalPrint_T_ostream_ptr_1190_78cab::<Isolate>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_7fc95(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_FunctionRef_fn;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_30155::<
            FunctionRef<unsafe fn(usize) -> bool>,
            FunctionRef<unsafe fn(usize) -> bool>,
            bool,
        >(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        internal_UniversalPrint_T_ostream_ptr_1190_27115::<FunctionRef<unsafe fn(usize) -> bool>>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_2bc9f(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_ae173;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_f3f8b::<
            Action<__Cr_function_7c2b3<*const i8>>,
        >(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_tuple(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_f0a38(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_ae173;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_f3f8b::<testing_Action_fn_ac04e>(
            this, args, os,
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_tuple(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_069eb(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_ae173;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_f3f8b::<testing_Action_fn_1387d>(
            this, args, os,
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_tuple(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_41115(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_ae173;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_f3f8b::<Action<__Cr_function_7c2b3<usize>>>(
            this, args, os,
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_tuple(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_3d0e8(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_Isolate_ptr_Local_Object;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_Isolate_ptr_Local_Object_ref(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_tuple_Isolate_ptr_Local_Object(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_84521(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_Isolate_ptr_8b82;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_Isolate_ptr_8b82_ref(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_ad59(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_873ae(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<*mut Isolate>;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_30155::<*mut Isolate, Isolate, MaybeLocal<Object>>(
            this, args, os,
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        internal_UniversalPrint_T_ostream_ptr_1190_78cab::<Isolate>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_5d79f(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_Isolate_ptr_u32;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_Isolate_ptr_u32_ref(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_tuple_Isolate_ptr_u32(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_8ff08(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<*mut Node>;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_30155::<*mut Node, Node, Reduction>(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        internal_UniversalPrint_T_ostream_ptr_1190_78cab::<Node>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_2e414(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_ae173;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_8d10c(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_tuple(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_18251(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<i32>;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73::<EmbedderStackState, EmbedderStackState>(
            this, args, os,
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        internal_UniversalPrint_T_ostream_ptr_1190_27115::<EmbedderStackState>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_e3844(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<GCConfig>;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73::<GCConfig, *mut GCConfig>(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        internal_UniversalPrint_T_ostream_ptr_1190_27115::<GCConfig>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_e4e50(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<f64>;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73::<f64, f64>(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_tuple_f64(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_d162a(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_122e;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_122e_ref(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_82ca(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_e092e(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_unique_ptr_Task_e724;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_unique_ptr_Task_e724_ref(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_4dd3(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_22fd9(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_unique_ptr_Task_cb6d;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_unique_ptr_Task_cb6d_ref(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_c872(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_cd02c(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<usize>;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73::<usize, usize>(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_tuple_usize(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_98222(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<*mut Node>;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73::<*mut Node, *mut Node>(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        internal_UniversalPrint_T_ostream_ptr_1190_78cab::<Node>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_be3da(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_Node_ptr_Node_ptr;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_Node_ptr_Node_ptr_ref(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_tuple_Node_ptr_Node_ptr(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_4d923(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_Node_ptr_Node_ptr_u32;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_Node_ptr_Node_ptr_u32_ref(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_tuple_Node_ptr_Node_ptr_u32(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_7d8c6(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_Node_ptr_458a;
        op_shl_char_traits_i8_i8_ptr(os, c"Uninteresting mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_Node_ptr_458a_ref(this, args, os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        UniversalPrint_61c5(args, os);
    }

    /// Returns the expectation that matches the given function arguments
    /// (or NULL is there's no match); when a match is found,
    /// untyped_action is set to point to the action that should be
    /// performed (or NULL if the action is "do default"), and
    /// is_excessive is modified to indicate whether the call exceeds the
    /// expected number.
    ///
    /// Critical section: We must find the matching expectation and the
    /// corresponding action that needs to be taken in an ATOMIC
    /// transaction.  Otherwise another thread may call this mock
    /// method in the middle and mess up the state.
    ///
    /// However, performing the action has to be left out of the critical
    /// section.  The reason is that we have no control on what the
    /// action does (it can invoke an arbitrary user function or even a
    /// mock function) and excessive locking could cause a dead lock.
    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_64538(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_39ed7<*mut Isolate>;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked::<*mut Isolate, __Cr_function_8eaa9<*mut Isolate>>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_Isolate_ptr_ref::<bool>(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_0a38c::internal_GetActionForArguments_FunctionMocker_fn_ptr_T_ostream_ptr_ostream_ptr_43759(exp, this, args, what, why);
        if !action.is_null() && Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_IsDoDefault_const_5e369(action) {
            action = std::ptr::null::<Action<__Cr_function_8eaa9<*mut Isolate>>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_bf030(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_FunctionRef_fn;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked::<FunctionRef<unsafe fn(usize) -> bool>, __Cr_function_fn_0dc22>(
            this, args,
        );
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_FunctionRef_fn_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_ee398::internal_GetActionForArguments_FunctionMocker_fn_ptr_T_ostream_ptr_ostream_ptr_43759(exp, this, args, what, why);
        if !action.is_null() && Action::<__Cr_function_fn_0dc22>::testing_IsDoDefault_const_5e369(action) {
            action = std::ptr::null::<Action<__Cr_function_fn_0dc22>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_eed67(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_ae173;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_ref::<Action<__Cr_function_7c2b3<*const i8>>>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::internal_FormatUnexpectedCallMessageLocked_tuple_ref_ostream_ptr_ostream_ptr_const_f12fb::<
                Action<__Cr_function_7c2b3<*const i8>>,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_73b12::internal_GetActionForArguments_FunctionMocker_fn_ptr_tuple_ref_ostream_ptr_ost_978cf(exp, this, args, what, why);
        if !action.is_null() && Action::<__Cr_function_7c2b3<*const i8>>::testing_IsDoDefault_const_a6875(action) {
            action = std::ptr::null::<Action<__Cr_function_7c2b3<*const i8>>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_6c01a(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_ae173;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_ref::<testing_Action_fn_ac04e>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::internal_FormatUnexpectedCallMessageLocked_tuple_ref_ostream_ptr_ostream_ptr_const_f12fb::<
                testing_Action_fn_ac04e,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_f9d31::internal_GetActionForArguments_FunctionMocker_fn_ptr_tuple_ref_ostream_ptr_ost_978cf(exp, this, args, what, why);
        if !action.is_null() && testing_Action_fn_ac04e::testing_IsDoDefault_const_a6875(action) {
            action = std::ptr::null::<testing_Action_fn_ac04e>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_3b83f(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_ae173;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_ref::<testing_Action_fn_1387d>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::internal_FormatUnexpectedCallMessageLocked_tuple_ref_ostream_ptr_ostream_ptr_const_f12fb::<
                testing_Action_fn_1387d,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_ee164::internal_GetActionForArguments_FunctionMocker_fn_ptr_tuple_ref_ostream_ptr_ost_978cf(exp, this, args, what, why);
        if !action.is_null() && testing_Action_fn_1387d::IsDoDefault(action) {
            action = std::ptr::null::<testing_Action_fn_1387d>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_c801e(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_ae173;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_ref::<Action<__Cr_function_7c2b3<usize>>>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::internal_FormatUnexpectedCallMessageLocked_tuple_ref_ostream_ptr_ostream_ptr_const_f12fb::<
                Action<__Cr_function_7c2b3<usize>>,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_4ad7a::internal_GetActionForArguments_FunctionMocker_fn_ptr_tuple_ref_ostream_ptr_ost_978cf(exp, this, args, what, why);
        if !action.is_null() && Action::<__Cr_function_7c2b3<usize>>::testing_IsDoDefault_const_a6875(action) {
            action = std::ptr::null::<Action<__Cr_function_7c2b3<usize>>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_2ba83(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_Isolate_ptr_Local_Object;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_Isolate_ptr_Local_Object_ref(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_Isolate_ptr_Local_Object_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_40b6e::GetActionForArguments_tuple_Isolate_ptr_Local_Object_ref(
            exp, this, args, what, why,
        );
        if !action.is_null() && Action::<__Cr_function_fn_ccfbc>::testing_IsDoDefault_const_0754d(action) {
            action = std::ptr::null::<Action<__Cr_function_fn_ccfbc>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_7b9e1(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_Isolate_ptr_8b82;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_Isolate_ptr_8b82_ref(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_Isolate_ptr_8b82_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_bd0b6::GetActionForArguments_tuple_Isolate_ptr_8b82_ref(
            exp, this, args, what, why,
        );
        if !action.is_null() && Action::<__Cr_function_fn_1027a>::testing_IsDoDefault_const_0754d(action) {
            action = std::ptr::null::<Action<__Cr_function_fn_1027a>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_80165(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_39ed7<*mut Isolate>;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked::<*mut Isolate, __Cr_function_fn_96194>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_Isolate_ptr_ref::<MaybeLocal<Object>>(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_e88a1::internal_GetActionForArguments_FunctionMocker_fn_ptr_T_ostream_ptr_ostream_ptr_43759(exp, this, args, what, why);
        if !action.is_null() && Action::<__Cr_function_fn_96194>::testing_IsDoDefault_const_5e369(action) {
            action = std::ptr::null::<Action<__Cr_function_fn_96194>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_3b1cf(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_Isolate_ptr_u32;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_Isolate_ptr_u32_ref(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_Isolate_ptr_u32_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_51e9f::GetActionForArguments_tuple_Isolate_ptr_u32_ref(
            exp, this, args, what, why,
        );
        if !action.is_null() && Action::<__Cr_function_fn_3eedd>::testing_IsDoDefault_const_0754d(action) {
            action = std::ptr::null::<Action<__Cr_function_fn_3eedd>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_99c30(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_39ed7<*mut Node>;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp =
            Self::FindMatchingExpectationLocked::<*mut Node, __Cr_function_8eaa9<*mut Node, Reduction>>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::internal_FormatUnexpectedCallMessageLocked_tuple_Node_ptr_ref_ostream_ptr_ostream_ptr_cons_55a72(
                this, args, what, why,
            );
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_e2b09::internal_GetActionForArguments_FunctionMocker_fn_ptr_T_ostream_ptr_ostream_ptr_43759(exp, this, args, what, why);
        if !action.is_null() && testing_Action_fn_800e0::testing_IsDoDefault_const_5e369(action) {
            action = std::ptr::null::<testing_Action_fn_800e0>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_7ec66(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_ae173;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_ref::<Action<__Cr_function_fn_d0930>>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::internal_FormatUnexpectedCallMessageLocked_tuple_ref_ostream_ptr_ostream_ptr_const_cf9bf(
                this, args, what, why,
            );
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_f1f5f::internal_GetActionForArguments_FunctionMocker_fn_ptr_tuple_ref_ostream_ptr_ost_3c682(exp, this, args, what, why);
        if !action.is_null() && Action::<__Cr_function_fn_d0930>::testing_IsDoDefault_const_ad179(action) {
            action = std::ptr::null::<Action<__Cr_function_fn_d0930>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_60763(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_39ed7<i32>;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked::<
            EmbedderStackState,
            __Cr_function_703b7<*const __policy_storage, i32>,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_EmbedderStackState_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_feda6::internal_GetActionForArguments_FunctionMocker_fn_ptr_T_ostream_ptr_ostream_ptr_d7b1b(exp, this, args, what, why);
        if !action.is_null() && testing_Action_fn_724bb::testing_IsDoDefault_const_7db75(action) {
            action = std::ptr::null::<testing_Action_fn_724bb>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_87211(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_39ed7<GCConfig>;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked::<
            GCConfig,
            __Cr_function_703b7<*const __policy_storage, *mut GCConfig>,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_GCConfig_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_a107c::internal_GetActionForArguments_FunctionMocker_fn_ptr_T_ostream_ptr_ostream_ptr_d7b1b(exp, this, args, what, why);
        if !action.is_null() && testing_Action_fn_dd7b1::testing_IsDoDefault_const_7db75(action) {
            action = std::ptr::null::<testing_Action_fn_dd7b1>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_5e1f7(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_39ed7<f64>;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp =
            Self::FindMatchingExpectationLocked::<f64, __Cr_function_703b7<*const __policy_storage, f64>>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_f64_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_93854::internal_GetActionForArguments_FunctionMocker_fn_ptr_T_ostream_ptr_ostream_ptr_d7b1b(exp, this, args, what, why);
        if !action.is_null() && testing_Action_fn_c55fc::testing_IsDoDefault_const_7db75(action) {
            action = std::ptr::null::<testing_Action_fn_c55fc>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_0940c(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_122e;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_122e_ref(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_122e_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action =
            internal_TypedExpectation_fn_2de1a::GetActionForArguments_tuple_122e_ref(exp, this, args, what, why);
        if !action.is_null() && Action::<__Cr_function_fn_d6036>::testing_IsDoDefault_const_e3491(action) {
            action = std::ptr::null::<Action<__Cr_function_fn_d6036>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_72f68(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_unique_ptr_Task_e724;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_unique_ptr_Task_e724_ref(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_unique_ptr_Task_e724_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_288ca::GetActionForArguments_tuple_unique_ptr_Task_e724_ref(
            exp, this, args, what, why,
        );
        if !action.is_null() && Action::<__Cr_function_fn_83133>::testing_IsDoDefault_const_e3491(action) {
            action = std::ptr::null::<Action<__Cr_function_fn_83133>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_e56ac(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_unique_ptr_Task_cb6d;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_unique_ptr_Task_cb6d_ref(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_unique_ptr_Task_cb6d_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_3916f::GetActionForArguments_tuple_unique_ptr_Task_cb6d_ref(
            exp, this, args, what, why,
        );
        if !action.is_null() && Action::<__Cr_function_fn_5b4b3>::testing_IsDoDefault_const_07f3b(action) {
            action = std::ptr::null::<Action<__Cr_function_fn_5b4b3>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_05c70(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_39ed7<usize>;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked::<usize, __Cr_function_703b7<*const __policy_storage, usize>>(
            this, args,
        );
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_usize_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_94e9d::internal_GetActionForArguments_FunctionMocker_fn_ptr_T_ostream_ptr_ostream_ptr_d7b1b(exp, this, args, what, why);
        if !action.is_null() && testing_Action_fn_b56b2::testing_IsDoDefault_const_7db75(action) {
            action = std::ptr::null::<testing_Action_fn_b56b2>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_9ee73(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const __Cr_tuple_39ed7<*mut Node>;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked::<
            *mut Node,
            __Cr_function_703b7<*const __policy_storage, *mut Node>,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::internal_FormatUnexpectedCallMessageLocked_tuple_Node_ptr_ref_ostream_ptr_ostream_ptr_cons_1e0ab(
                this, args, what, why,
            );
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_466db::internal_GetActionForArguments_FunctionMocker_fn_ptr_T_ostream_ptr_ostream_ptr_d7b1b(exp, this, args, what, why);
        if !action.is_null() && testing_Action_fn_558c8::testing_IsDoDefault_const_7db75(action) {
            action = std::ptr::null::<testing_Action_fn_558c8>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_6956d(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_Node_ptr_Node_ptr;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_Node_ptr_Node_ptr_ref(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_Node_ptr_Node_ptr_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_d81f1::GetActionForArguments_tuple_Node_ptr_Node_ptr_ref(
            exp, this, args, what, why,
        );
        if !action.is_null() && Action::<__Cr_function_fn_e17d7>::testing_IsDoDefault_const_e3491(action) {
            action = std::ptr::null::<Action<__Cr_function_fn_e17d7>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_cc052(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_Node_ptr_Node_ptr_u32;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_Node_ptr_Node_ptr_u32_ref(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_Node_ptr_Node_ptr_u32_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_4099d::GetActionForArguments_tuple_Node_ptr_Node_ptr_u32_ref(
            exp, this, args, what, why,
        );
        if !action.is_null() && Action::<__Cr_function_fn_8b189>::testing_IsDoDefault_const_07f3b(action) {
            action = std::ptr::null::<Action<__Cr_function_fn_8b189>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_11ef7(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_Node_ptr_458a;
        rt::local!(l, GTestMutexLock);
        GTestMutexLock::ctor(l, g_gmock_mutex.p());
        let _l = rt::guard(l);
        let exp = Self::FindMatchingExpectationLocked_tuple_Node_ptr_458a_ref(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::FormatUnexpectedCallMessageLocked_tuple_Node_ptr_458a_ref(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::IsSaturated(exp as *const ExpectationBase);
        let mut action = internal_TypedExpectation_fn_2d598::GetActionForArguments_tuple_Node_ptr_458a_ref(
            exp, this, args, what, why,
        );
        if !action.is_null() && Action::<__Cr_function_fn_28431>::testing_IsDoDefault_const_ea459(action) {
            action = std::ptr::null::<Action<__Cr_function_fn_28431>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    /// Prints the given function arguments to the ostream.
    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_d2eef(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<*mut Isolate>;
        internal_UniversalPrint_T_ostream_ptr_1190_78cab::<Isolate>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_9e101(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_FunctionRef_fn;
        internal_UniversalPrint_T_ostream_ptr_1190_27115::<FunctionRef<unsafe fn(usize) -> bool>>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_7dfc0(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_ae173;
        UniversalPrint_tuple(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_2b21d(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_ae173;
        UniversalPrint_tuple(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_42d71(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_ae173;
        UniversalPrint_tuple(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_79ffa(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_ae173;
        UniversalPrint_tuple(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_60dfb(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_Isolate_ptr_Local_Object;
        UniversalPrint_tuple_Isolate_ptr_Local_Object(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_ddb50(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_Isolate_ptr_8b82;
        UniversalPrint_ad59(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_61098(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<*mut Isolate>;
        internal_UniversalPrint_T_ostream_ptr_1190_78cab::<Isolate>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_b77cd(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_Isolate_ptr_u32;
        UniversalPrint_tuple_Isolate_ptr_u32(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_1f98f(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<*mut Node>;
        internal_UniversalPrint_T_ostream_ptr_1190_78cab::<Node>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_a648f(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_ae173;
        UniversalPrint_tuple(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_9e761(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<i32>;
        internal_UniversalPrint_T_ostream_ptr_1190_27115::<EmbedderStackState>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_cbe75(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<GCConfig>;
        internal_UniversalPrint_T_ostream_ptr_1190_27115::<GCConfig>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_2ed72(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<f64>;
        UniversalPrint_tuple_f64(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_32a22(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_122e;
        UniversalPrint_82ca(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_ed679(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_unique_ptr_Task_e724;
        UniversalPrint_4dd3(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_948d0(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_unique_ptr_Task_cb6d;
        UniversalPrint_c872(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_ef33d(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<usize>;
        UniversalPrint_tuple_usize(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_686bd(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const __Cr_tuple_39ed7<*mut Node>;
        internal_UniversalPrint_T_ostream_ptr_1190_78cab::<Node>(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_27aaf(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_Node_ptr_Node_ptr;
        UniversalPrint_tuple_Node_ptr_Node_ptr(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_b4547(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_Node_ptr_Node_ptr_u32;
        UniversalPrint_tuple_Node_ptr_Node_ptr_u32(args, os);
    }

    #[inline]
    pub unsafe fn internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_b498c(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_Node_ptr_458a;
        UniversalPrint_61c5(args, os);
    }

    /// Returns the expectation that matches the arguments, or NULL if no
    /// expectation matches them.
    #[inline]
    pub unsafe fn FindMatchingExpectationLocked_tuple_Isolate_ptr_Local_Object_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_Local_Object,
    ) -> *mut internal_TypedExpectation_fn_40b6e {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        let mut it = vector_shared_ptr_ExpectationBase::rbegin_const(&raw const (*this).base.untyped_expectations_);
        while __Cr_op_ne_T_T_222_92fb3::<shared_ptr<ExpectationBase>>(
            it,
            vector_shared_ptr_ExpectationBase::rend_const(&raw const (*this).base.untyped_expectations_),
        ) {
            let exp = (*it.__Cr_op_arrow_const_e95fd()).get() as *mut internal_TypedExpectation_fn_40b6e;
            if internal_TypedExpectation_fn_40b6e::ShouldHandleArguments_tuple_Isolate_ptr_Local_Object_ref(exp, args) {
                return exp;
            }
            reverse_iterator_6255::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null_mut::<internal_TypedExpectation_fn_40b6e>()
    }

    #[inline]
    pub unsafe fn FindMatchingExpectationLocked_tuple_Isolate_ptr_8b82_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_8b82,
    ) -> *mut internal_TypedExpectation_fn_bd0b6 {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        let mut it = vector_shared_ptr_ExpectationBase::rbegin_const(&raw const (*this).base.untyped_expectations_);
        while __Cr_op_ne_T_T_222_92fb3::<shared_ptr<ExpectationBase>>(
            it,
            vector_shared_ptr_ExpectationBase::rend_const(&raw const (*this).base.untyped_expectations_),
        ) {
            let exp = (*it.__Cr_op_arrow_const_e95fd()).get() as *mut internal_TypedExpectation_fn_bd0b6;
            if internal_TypedExpectation_fn_bd0b6::ShouldHandleArguments_tuple_Isolate_ptr_8b82_ref(exp, args) {
                return exp;
            }
            reverse_iterator_6255::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null_mut::<internal_TypedExpectation_fn_bd0b6>()
    }

    #[inline]
    pub unsafe fn FindMatchingExpectationLocked_tuple_Isolate_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_u32,
    ) -> *mut internal_TypedExpectation_fn_51e9f {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        let mut it = vector_shared_ptr_ExpectationBase::rbegin_const(&raw const (*this).base.untyped_expectations_);
        while __Cr_op_ne_T_T_222_92fb3::<shared_ptr<ExpectationBase>>(
            it,
            vector_shared_ptr_ExpectationBase::rend_const(&raw const (*this).base.untyped_expectations_),
        ) {
            let exp = (*it.__Cr_op_arrow_const_e95fd()).get() as *mut internal_TypedExpectation_fn_51e9f;
            if internal_TypedExpectation_fn_51e9f::ShouldHandleArguments_tuple_Isolate_ptr_u32_ref(exp, args) {
                return exp;
            }
            reverse_iterator_6255::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null_mut::<internal_TypedExpectation_fn_51e9f>()
    }

    #[inline]
    pub unsafe fn FindMatchingExpectationLocked_tuple_122e_ref(
        this: *const Self,
        args: *const tuple_122e,
    ) -> *mut internal_TypedExpectation_fn_2de1a {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        let mut it = vector_shared_ptr_ExpectationBase::rbegin_const(&raw const (*this).base.untyped_expectations_);
        while __Cr_op_ne_T_T_222_92fb3::<shared_ptr<ExpectationBase>>(
            it,
            vector_shared_ptr_ExpectationBase::rend_const(&raw const (*this).base.untyped_expectations_),
        ) {
            let exp = (*it.__Cr_op_arrow_const_e95fd()).get() as *mut internal_TypedExpectation_fn_2de1a;
            if internal_TypedExpectation_fn_2de1a::ShouldHandleArguments_tuple_122e_ref(exp, args) {
                return exp;
            }
            reverse_iterator_6255::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null_mut::<internal_TypedExpectation_fn_2de1a>()
    }

    #[inline]
    pub unsafe fn FindMatchingExpectationLocked_tuple_unique_ptr_Task_e724_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_e724,
    ) -> *mut internal_TypedExpectation_fn_288ca {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        let mut it = vector_shared_ptr_ExpectationBase::rbegin_const(&raw const (*this).base.untyped_expectations_);
        while __Cr_op_ne_T_T_222_92fb3::<shared_ptr<ExpectationBase>>(
            it,
            vector_shared_ptr_ExpectationBase::rend_const(&raw const (*this).base.untyped_expectations_),
        ) {
            let exp = (*it.__Cr_op_arrow_const_e95fd()).get() as *mut internal_TypedExpectation_fn_288ca;
            if internal_TypedExpectation_fn_288ca::ShouldHandleArguments_tuple_unique_ptr_Task_e724_ref(exp, args) {
                return exp;
            }
            reverse_iterator_6255::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null_mut::<internal_TypedExpectation_fn_288ca>()
    }

    #[inline]
    pub unsafe fn FindMatchingExpectationLocked_tuple_unique_ptr_Task_cb6d_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_cb6d,
    ) -> *mut internal_TypedExpectation_fn_3916f {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        let mut it = vector_shared_ptr_ExpectationBase::rbegin_const(&raw const (*this).base.untyped_expectations_);
        while __Cr_op_ne_T_T_222_92fb3::<shared_ptr<ExpectationBase>>(
            it,
            vector_shared_ptr_ExpectationBase::rend_const(&raw const (*this).base.untyped_expectations_),
        ) {
            let exp = (*it.__Cr_op_arrow_const_e95fd()).get() as *mut internal_TypedExpectation_fn_3916f;
            if internal_TypedExpectation_fn_3916f::ShouldHandleArguments_tuple_unique_ptr_Task_cb6d_ref(exp, args) {
                return exp;
            }
            reverse_iterator_6255::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null_mut::<internal_TypedExpectation_fn_3916f>()
    }

    #[inline]
    pub unsafe fn FindMatchingExpectationLocked_tuple_Node_ptr_Node_ptr_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr,
    ) -> *mut internal_TypedExpectation_fn_d81f1 {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        let mut it = vector_shared_ptr_ExpectationBase::rbegin_const(&raw const (*this).base.untyped_expectations_);
        while __Cr_op_ne_T_T_222_92fb3::<shared_ptr<ExpectationBase>>(
            it,
            vector_shared_ptr_ExpectationBase::rend_const(&raw const (*this).base.untyped_expectations_),
        ) {
            let exp = (*it.__Cr_op_arrow_const_e95fd()).get() as *mut internal_TypedExpectation_fn_d81f1;
            if internal_TypedExpectation_fn_d81f1::ShouldHandleArguments_tuple_Node_ptr_Node_ptr_ref(exp, args) {
                return exp;
            }
            reverse_iterator_6255::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null_mut::<internal_TypedExpectation_fn_d81f1>()
    }

    #[inline]
    pub unsafe fn FindMatchingExpectationLocked_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr_u32,
    ) -> *mut internal_TypedExpectation_fn_4099d {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        let mut it = vector_shared_ptr_ExpectationBase::rbegin_const(&raw const (*this).base.untyped_expectations_);
        while __Cr_op_ne_T_T_222_92fb3::<shared_ptr<ExpectationBase>>(
            it,
            vector_shared_ptr_ExpectationBase::rend_const(&raw const (*this).base.untyped_expectations_),
        ) {
            let exp = (*it.__Cr_op_arrow_const_e95fd()).get() as *mut internal_TypedExpectation_fn_4099d;
            if internal_TypedExpectation_fn_4099d::ShouldHandleArguments_tuple_Node_ptr_Node_ptr_u32_ref(exp, args) {
                return exp;
            }
            reverse_iterator_6255::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null_mut::<internal_TypedExpectation_fn_4099d>()
    }

    #[inline]
    pub unsafe fn FindMatchingExpectationLocked_tuple_Node_ptr_458a_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_458a,
    ) -> *mut internal_TypedExpectation_fn_2d598 {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        let mut it = vector_shared_ptr_ExpectationBase::rbegin_const(&raw const (*this).base.untyped_expectations_);
        while __Cr_op_ne_T_T_222_92fb3::<shared_ptr<ExpectationBase>>(
            it,
            vector_shared_ptr_ExpectationBase::rend_const(&raw const (*this).base.untyped_expectations_),
        ) {
            let exp = (*it.__Cr_op_arrow_const_e95fd()).get() as *mut internal_TypedExpectation_fn_2d598;
            if internal_TypedExpectation_fn_2d598::ShouldHandleArguments_tuple_Node_ptr_458a_ref(exp, args) {
                return exp;
            }
            reverse_iterator_6255::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null_mut::<internal_TypedExpectation_fn_2d598>()
    }

    /// Returns a message that the arguments don't match any expectation.
    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_FunctionRef_fn_ref(
        this: *const Self,
        args: *const tuple_FunctionRef_fn,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_30155::<
            FunctionRef<unsafe fn(usize) -> bool>,
            FunctionRef<unsafe fn(usize) -> bool>,
            bool,
        >(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_FunctionRef_fn_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_Isolate_ptr_Local_Object_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_Local_Object,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_Isolate_ptr_Local_Object_ref(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_Isolate_ptr_Local_Object_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_Isolate_ptr_8b82_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_8b82,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_Isolate_ptr_8b82_ref(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_Isolate_ptr_8b82_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_Isolate_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_u32,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_Isolate_ptr_u32_ref(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_Isolate_ptr_u32_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn internal_FormatUnexpectedCallMessageLocked_tuple_Node_ptr_ref_ostream_ptr_ostream_ptr_cons_55a72(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<*mut Node>,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_30155::<*mut Node, Node, Reduction>(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_Node_ptr_ref::<__Cr_function_8eaa9<*mut Node, Reduction>>(
            this, args, why,
        );
    }

    #[inline]
    pub unsafe fn internal_FormatUnexpectedCallMessageLocked_tuple_ref_ostream_ptr_ostream_ptr_const_cf9bf(
        this: *const Self,
        args: *const __Cr_tuple_ae173,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_8d10c(this, args, os);
        Self::PrintTriedExpectationsLocked::<Action<__Cr_function_fn_d0930>>(this, args, why);
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_EmbedderStackState_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<i32>,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73::<EmbedderStackState, EmbedderStackState>(
            this, args, os,
        );
        Self::PrintTriedExpectationsLocked_tuple_EmbedderStackState_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_GCConfig_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<GCConfig>,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73::<GCConfig, *mut GCConfig>(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_GCConfig_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_f64_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<f64>,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73::<f64, f64>(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_f64_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_122e_ref(
        this: *const Self,
        args: *const tuple_122e,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_122e_ref(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_122e_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_unique_ptr_Task_e724_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_e724,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_unique_ptr_Task_e724_ref(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_unique_ptr_Task_e724_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_unique_ptr_Task_cb6d_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_cb6d,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_unique_ptr_Task_cb6d_ref(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_unique_ptr_Task_cb6d_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_usize_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<usize>,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73::<usize, usize>(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_usize_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn internal_FormatUnexpectedCallMessageLocked_tuple_Node_ptr_ref_ostream_ptr_ostream_ptr_cons_1e0ab(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<*mut Node>,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73::<*mut Node, *mut Node>(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_Node_ptr_ref::<__Cr_function_703b7<*const __policy_storage, *mut Node>>(
            this, args, why,
        );
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_Node_ptr_Node_ptr_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_Node_ptr_Node_ptr_ref(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_Node_ptr_Node_ptr_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr_u32,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_Node_ptr_Node_ptr_u32_ref(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_Node_ptr_Node_ptr_u32_ref(this, args, why);
    }

    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_Node_ptr_458a_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_458a,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::DescribeDefaultActionTo_tuple_Node_ptr_458a_ref(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_Node_ptr_458a_ref(this, args, why);
    }

    /// Prints a list of expectations that have been tried against the
    /// current mock function call.
    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_FunctionRef_fn_ref(
        this: *const Self,
        args: *const tuple_FunctionRef_fn,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_ee398;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_ee398::ExplainMatchResultTo_tuple_FunctionRef_fn_ref(expectation, args, why);
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_Isolate_ptr_Local_Object_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_Local_Object,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_40b6e;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_40b6e::ExplainMatchResultTo_tuple_Isolate_ptr_Local_Object_ref(
                expectation,
                args,
                why,
            );
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_Isolate_ptr_8b82_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_8b82,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_bd0b6;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_bd0b6::ExplainMatchResultTo_tuple_Isolate_ptr_8b82_ref(expectation, args, why);
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_Isolate_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Isolate_ptr_u32,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_51e9f;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_51e9f::ExplainMatchResultTo_tuple_Isolate_ptr_u32_ref(expectation, args, why);
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_EmbedderStackState_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<i32>,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_feda6;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_feda6::ExplainMatchResultTo_tuple_EmbedderStackState_ref(
                expectation,
                args,
                why,
            );
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_GCConfig_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<GCConfig>,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_a107c;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_a107c::ExplainMatchResultTo_tuple_GCConfig_ref(expectation, args, why);
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_f64_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<f64>,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_93854;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_93854::ExplainMatchResultTo_tuple_f64_ref(expectation, args, why);
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_122e_ref(
        this: *const Self,
        args: *const tuple_122e,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_2de1a;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_2de1a::ExplainMatchResultTo_tuple_122e_ref(expectation, args, why);
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_unique_ptr_Task_e724_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_e724,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_288ca;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_288ca::ExplainMatchResultTo_tuple_unique_ptr_Task_e724_ref(
                expectation,
                args,
                why,
            );
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_unique_ptr_Task_cb6d_ref(
        this: *const Self,
        args: *const tuple_unique_ptr_Task_cb6d,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_3916f;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_3916f::ExplainMatchResultTo_tuple_unique_ptr_Task_cb6d_ref(
                expectation,
                args,
                why,
            );
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_usize_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<usize>,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_94e9d;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_94e9d::ExplainMatchResultTo_tuple_usize_ref(expectation, args, why);
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_Node_ptr_Node_ptr_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_d81f1;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_d81f1::ExplainMatchResultTo_tuple_Node_ptr_Node_ptr_ref(
                expectation,
                args,
                why,
            );
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_Node_ptr_u32,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_4099d;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_4099d::ExplainMatchResultTo_tuple_Node_ptr_Node_ptr_u32_ref(
                expectation,
                args,
                why,
            );
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_Node_ptr_458a_ref(
        this: *const Self,
        args: *const tuple_Node_ptr_458a,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let count = vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(why, c"Google Mock tried the following ".as_ptr()),
                        count,
                    ),
                    c" ".as_ptr(),
                ),
                if count == 1 {
                    c"expectation, but it didn't match".as_ptr()
                } else {
                    c"expectations, but none matched".as_ptr()
                },
            ),
            c":\n".as_ptr(),
        );
        for i in 0..count {
            let expectation =
                (*vector_shared_ptr_ExpectationBase::op_index_const(&raw const (*this).base.untyped_expectations_, i))
                    .get() as *mut internal_TypedExpectation_fn_2d598;
            op_shl_char_traits_i8_i8_ptr(why, c"\n".as_ptr());
            ExpectationBase::DescribeLocationTo(expectation as *const ExpectationBase, why);
            if count > 1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(why, c"tried expectation #".as_ptr()), i),
                    c": ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            internal_TypedExpectation_fn_2d598::ExplainMatchResultTo_tuple_Node_ptr_458a_ref(expectation, args, why);
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    /// Performs the given action (or the default if it's null) with the given
    /// arguments and returns the action's result.
    /// L = *
    #[inline]
    pub unsafe fn internal_PerformAction_void_ptr_tuple_Isolate_ptr_ref_string_ref_const_e38f2(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<*mut Isolate>,
        call_description: *const basic_string<i8>,
    ) -> bool {
        if untyped_action.is_null() {
            return Self::internal_PerformDefaultAction_tuple_Isolate_ptr_ref_string_ref_const_d401a(
                this,
                args,
                call_description,
            );
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_new_Action_fn_ref_5c27f(
            untyped_action as *const Action<__Cr_function_8eaa9<*mut Isolate>>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_Perform_T_const_f4fc7(&raw const action, *args)
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_FunctionRef_fn_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_FunctionRef_fn,
        call_description: *const basic_string<i8>,
    ) -> bool {
        if untyped_action.is_null() {
            return Self::PerformDefaultAction_tuple_FunctionRef_fn_ref(this, args, call_description);
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_fn_0dc22>::testing_new_Action_fn_ref_473df(
            untyped_action as *const Action<__Cr_function_fn_0dc22>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_fn_0dc22>::Perform_tuple_FunctionRef_fn(&raw const action, *args)
    }

    #[inline]
    pub unsafe fn internal_PerformAction_void_ptr_tuple_ref_string_ref_const_22499(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
    ) -> *const i8 {
        if untyped_action.is_null() {
            return Self::internal_PerformDefaultAction_tuple_ref_string_ref_const_8f1ed(this, args, call_description);
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_7c2b3<*const i8>>::testing_new_Action_fn_ref_3067e(
            untyped_action as *const Action<__Cr_function_7c2b3<*const i8>>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_7c2b3<*const i8>>::testing_Perform_tuple_const_ac4af(&raw const action, *args)
    }

    #[inline]
    pub unsafe fn internal_PerformAction_void_ptr_tuple_ref_string_ref_const_8a157(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
    ) -> __Cr_optional_15d95<i32> {
        if untyped_action.is_null() {
            return Self::internal_PerformDefaultAction_tuple_ref_string_ref_const_066ae(this, args, call_description);
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action =
            testing_Action_fn_ac04e::testing_new_Action_fn_ref_5694e(untyped_action as *const testing_Action_fn_ac04e);
        let _action = rt::guard(&raw mut action);
        testing_Action_fn_ac04e::testing_Perform_tuple_const_ac4af(&raw const action, *args)
    }

    #[inline]
    pub unsafe fn internal_PerformAction_void_ptr_tuple_ref_string_ref_const_42332(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
    ) -> __Cr_optional_15d95<i32> {
        if untyped_action.is_null() {
            return Self::internal_PerformDefaultAction_tuple_ref_string_ref_const_9092f(this, args, call_description);
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = testing_Action_fn_1387d::new(untyped_action as *const testing_Action_fn_1387d);
        let _action = rt::guard(&raw mut action);
        testing_Action_fn_1387d::Perform(&raw const action, *args)
    }

    #[inline]
    pub unsafe fn internal_PerformAction_void_ptr_tuple_ref_string_ref_const_c78e0(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
    ) -> usize {
        if untyped_action.is_null() {
            return Self::internal_PerformDefaultAction_tuple_ref_string_ref_const_da25f(this, args, call_description);
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_7c2b3<usize>>::testing_new_Action_fn_ref_e7b2e(
            untyped_action as *const Action<__Cr_function_7c2b3<usize>>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_7c2b3<usize>>::testing_Perform_tuple_const_ac4af(&raw const action, *args)
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_Isolate_ptr_Local_Object_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_Isolate_ptr_Local_Object,
        call_description: *const basic_string<i8>,
    ) -> Maybe<bool> {
        if untyped_action.is_null() {
            return Self::PerformDefaultAction_tuple_Isolate_ptr_Local_Object_ref(this, args, call_description);
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_fn_ccfbc>::testing_new_Action_fn_ref_b3b04(
            untyped_action as *const Action<__Cr_function_fn_ccfbc>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_fn_ccfbc>::Perform_tuple_Isolate_ptr_Local_Object(&raw const action, *args)
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_Isolate_ptr_8b82_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_Isolate_ptr_8b82,
        call_description: *const basic_string<i8>,
    ) -> Maybe<u32> {
        if untyped_action.is_null() {
            return Self::PerformDefaultAction_tuple_Isolate_ptr_8b82_ref(this, args, call_description);
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_fn_1027a>::testing_new_Action_fn_ref_636bf(
            untyped_action as *const Action<__Cr_function_fn_1027a>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_fn_1027a>::Perform_tuple_Isolate_ptr_8b82(&raw const action, *args)
    }

    #[inline]
    pub unsafe fn internal_PerformAction_void_ptr_tuple_Isolate_ptr_ref_string_ref_const_aa6cc(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<*mut Isolate>,
        call_description: *const basic_string<i8>,
    ) -> MaybeLocal<Object> {
        if untyped_action.is_null() {
            return Self::internal_PerformDefaultAction_tuple_Isolate_ptr_ref_string_ref_const_1b0a2(
                this,
                args,
                call_description,
            );
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_fn_96194>::testing_new_Action_fn_ref_7520d(
            untyped_action as *const Action<__Cr_function_fn_96194>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_fn_96194>::testing_Perform_T_const_f4fc7(&raw const action, *args)
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_Isolate_ptr_u32_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_Isolate_ptr_u32,
        call_description: *const basic_string<i8>,
    ) -> MaybeLocal<SharedArrayBuffer> {
        if untyped_action.is_null() {
            return Self::PerformDefaultAction_tuple_Isolate_ptr_u32_ref(this, args, call_description);
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_fn_3eedd>::testing_new_Action_fn_ref_9811c(
            untyped_action as *const Action<__Cr_function_fn_3eedd>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_fn_3eedd>::Perform_tuple_Isolate_ptr_u32(&raw const action, *args)
    }

    #[inline]
    pub unsafe fn internal_PerformAction_void_ptr_tuple_Node_ptr_ref_string_ref_const_b3d44(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<*mut Node>,
        call_description: *const basic_string<i8>,
    ) -> Reduction {
        if untyped_action.is_null() {
            return Self::PerformDefaultAction_tuple_Node_ptr_ref(this, args, call_description);
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action =
            testing_Action_fn_800e0::testing_new_Action_fn_ref_3c18b(untyped_action as *const testing_Action_fn_800e0);
        let _action = rt::guard(&raw mut action);
        testing_Action_fn_800e0::testing_Perform_T_const_f4fc7(&raw const action, *args)
    }

    #[inline]
    pub unsafe fn internal_PerformAction_void_ptr_tuple_ref_string_ref_const_51739(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
    ) {
        if untyped_action.is_null() {
            Self::internal_PerformDefaultAction_tuple_ref_string_ref_const_67226(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_fn_d0930>::testing_new_Action_fn_ref_ffa87(
            untyped_action as *const Action<__Cr_function_fn_d0930>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_fn_d0930>::testing_Perform_tuple_const_579f5(&raw const action, *args);
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_EmbedderStackState_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<i32>,
        call_description: *const basic_string<i8>,
    ) {
        if untyped_action.is_null() {
            Self::PerformDefaultAction::<EmbedderStackState>(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action =
            testing_Action_fn_724bb::testing_new_Action_fn_ref_baabb(untyped_action as *const testing_Action_fn_724bb);
        let _action = rt::guard(&raw mut action);
        testing_Action_fn_724bb::testing_Perform_T_const_decc3(&raw const action, *args);
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_GCConfig_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<GCConfig>,
        call_description: *const basic_string<i8>,
    ) {
        if untyped_action.is_null() {
            Self::PerformDefaultAction_tuple_GCConfig_ref(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action =
            testing_Action_fn_dd7b1::testing_new_Action_fn_ref_72256(untyped_action as *const testing_Action_fn_dd7b1);
        let _action = rt::guard(&raw mut action);
        testing_Action_fn_dd7b1::Perform_tuple_GCConfig(&raw const action, *args);
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_f64_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<f64>,
        call_description: *const basic_string<i8>,
    ) {
        if untyped_action.is_null() {
            Self::PerformDefaultAction::<f64>(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action =
            testing_Action_fn_c55fc::testing_new_Action_fn_ref_eccc2(untyped_action as *const testing_Action_fn_c55fc);
        let _action = rt::guard(&raw mut action);
        testing_Action_fn_c55fc::testing_Perform_T_const_decc3(&raw const action, *args);
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_122e_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_122e,
        call_description: *const basic_string<i8>,
    ) {
        if untyped_action.is_null() {
            Self::PerformDefaultAction_tuple_122e_ref(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_fn_d6036>::testing_new_Action_fn_ref_917af(
            untyped_action as *const Action<__Cr_function_fn_d6036>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_fn_d6036>::Perform_tuple_122e(&raw const action, tuple_122e::new_tuple_122e_ref(args));
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_unique_ptr_Task_e724_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_unique_ptr_Task_e724,
        call_description: *const basic_string<i8>,
    ) {
        if untyped_action.is_null() {
            Self::PerformDefaultAction_tuple_unique_ptr_Task_e724_ref(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_fn_83133>::testing_new_Action_fn_ref_58b33(
            untyped_action as *const Action<__Cr_function_fn_83133>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_fn_83133>::Perform_tuple_unique_ptr_Task_e724(
            &raw const action,
            tuple_unique_ptr_Task_e724::new_tuple_unique_ptr_Task_e724_ref(args),
        );
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_unique_ptr_Task_cb6d_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_unique_ptr_Task_cb6d,
        call_description: *const basic_string<i8>,
    ) {
        if untyped_action.is_null() {
            Self::PerformDefaultAction_tuple_unique_ptr_Task_cb6d_ref(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_fn_5b4b3>::testing_new_Action_fn_ref_da550(
            untyped_action as *const Action<__Cr_function_fn_5b4b3>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_fn_5b4b3>::Perform_tuple_unique_ptr_Task_cb6d(
            &raw const action,
            tuple_unique_ptr_Task_cb6d::new_tuple_unique_ptr_Task_cb6d_ref(args),
        );
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_usize_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<usize>,
        call_description: *const basic_string<i8>,
    ) {
        if untyped_action.is_null() {
            Self::PerformDefaultAction::<usize>(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action =
            testing_Action_fn_b56b2::testing_new_Action_fn_ref_edc9a(untyped_action as *const testing_Action_fn_b56b2);
        let _action = rt::guard(&raw mut action);
        testing_Action_fn_b56b2::testing_Perform_T_const_decc3(&raw const action, *args);
    }

    #[inline]
    pub unsafe fn internal_PerformAction_void_ptr_tuple_Node_ptr_ref_string_ref_const_86115(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<*mut Node>,
        call_description: *const basic_string<i8>,
    ) {
        if untyped_action.is_null() {
            Self::PerformDefaultAction::<*mut Node>(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action =
            testing_Action_fn_558c8::testing_new_Action_fn_ref_3bcf8(untyped_action as *const testing_Action_fn_558c8);
        let _action = rt::guard(&raw mut action);
        testing_Action_fn_558c8::testing_Perform_T_const_decc3(&raw const action, *args);
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_Node_ptr_Node_ptr_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_Node_ptr_Node_ptr,
        call_description: *const basic_string<i8>,
    ) {
        if untyped_action.is_null() {
            Self::PerformDefaultAction_tuple_Node_ptr_Node_ptr_ref(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_fn_e17d7>::testing_new_Action_fn_ref_463e8(
            untyped_action as *const Action<__Cr_function_fn_e17d7>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_fn_e17d7>::Perform_tuple_Node_ptr_Node_ptr(&raw const action, *args);
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_Node_ptr_Node_ptr_u32,
        call_description: *const basic_string<i8>,
    ) {
        if untyped_action.is_null() {
            Self::PerformDefaultAction_tuple_Node_ptr_Node_ptr_u32_ref(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_fn_8b189>::testing_new_Action_fn_ref_60108(
            untyped_action as *const Action<__Cr_function_fn_8b189>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_fn_8b189>::Perform_tuple_Node_ptr_Node_ptr_u32(&raw const action, *args);
    }

    #[inline]
    pub unsafe fn PerformAction_tuple_Node_ptr_458a_ref(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_Node_ptr_458a,
        call_description: *const basic_string<i8>,
    ) {
        if untyped_action.is_null() {
            Self::PerformDefaultAction_tuple_Node_ptr_458a_ref(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        let mut action = Action::<__Cr_function_fn_28431>::testing_new_Action_fn_ref_ead00(
            untyped_action as *const Action<__Cr_function_fn_28431>,
        );
        let _action = rt::guard(&raw mut action);
        Action::<__Cr_function_fn_28431>::Perform_tuple_Node_ptr_458a(&raw const action, *args);
    }

    /// Perform the supplied action, printing the result to os.
    #[inline]
    pub unsafe fn PerformActionAndPrintResult_bool_0(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<*mut Isolate>,
        call_description: *const basic_string<i8>,
        os: *mut ostream,
    ) -> bool {
        let result = Self::internal_PerformAction_void_ptr_tuple_Isolate_ptr_ref_string_ref_const_e38f2(
            this,
            untyped_action,
            args,
            call_description,
        );
        PrintAsActionResult_bool(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_bool_0_tuple_FunctionRef_fn_ref(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_FunctionRef_fn,
        call_description: *const basic_string<i8>,
        os: *mut ostream,
    ) -> bool {
        let result = Self::PerformAction_tuple_FunctionRef_fn_ref(this, untyped_action, args, call_description);
        PrintAsActionResult_bool(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_const_i8_ptr_0(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
        os: *mut ostream,
    ) -> *const i8 {
        let result = Self::internal_PerformAction_void_ptr_tuple_ref_string_ref_const_22499(
            this,
            untyped_action,
            args,
            call_description,
        );
        PrintAsActionResult_const_i8_ptr(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_optional_EmbedderStackState_0(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
        os: *mut ostream,
    ) -> __Cr_optional_15d95<i32> {
        let result = Self::internal_PerformAction_void_ptr_tuple_ref_string_ref_const_8a157(
            this,
            untyped_action,
            args,
            call_description,
        );
        PrintAsActionResult_optional_EmbedderStackState(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_optional_i32_0(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
        os: *mut ostream,
    ) -> __Cr_optional_15d95<i32> {
        let result = Self::internal_PerformAction_void_ptr_tuple_ref_string_ref_const_42332(
            this,
            untyped_action,
            args,
            call_description,
        );
        PrintAsActionResult_optional_i32(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_usize_0(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
        os: *mut ostream,
    ) -> usize {
        let result = Self::internal_PerformAction_void_ptr_tuple_ref_string_ref_const_c78e0(
            this,
            untyped_action,
            args,
            call_description,
        );
        PrintAsActionResult_usize(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_Maybe_bool_0(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_Isolate_ptr_Local_Object,
        call_description: *const basic_string<i8>,
        os: *mut ostream,
    ) -> Maybe<bool> {
        let result =
            Self::PerformAction_tuple_Isolate_ptr_Local_Object_ref(this, untyped_action, args, call_description);
        PrintAsActionResult::<Maybe<bool>>(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_Maybe_u32_0(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_Isolate_ptr_8b82,
        call_description: *const basic_string<i8>,
        os: *mut ostream,
    ) -> Maybe<u32> {
        let result = Self::PerformAction_tuple_Isolate_ptr_8b82_ref(this, untyped_action, args, call_description);
        PrintAsActionResult::<Maybe<u32>>(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_MaybeLocal_Object_0(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<*mut Isolate>,
        call_description: *const basic_string<i8>,
        os: *mut ostream,
    ) -> MaybeLocal<Object> {
        let result = Self::internal_PerformAction_void_ptr_tuple_Isolate_ptr_ref_string_ref_const_aa6cc(
            this,
            untyped_action,
            args,
            call_description,
        );
        PrintAsActionResult::<MaybeLocal<Object>>(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_MaybeLocal_SharedArrayBuffer_0(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_Isolate_ptr_u32,
        call_description: *const basic_string<i8>,
        os: *mut ostream,
    ) -> MaybeLocal<SharedArrayBuffer> {
        let result = Self::PerformAction_tuple_Isolate_ptr_u32_ref(this, untyped_action, args, call_description);
        PrintAsActionResult::<MaybeLocal<SharedArrayBuffer>>(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_Reduction_0(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<*mut Node>,
        call_description: *const basic_string<i8>,
        os: *mut ostream,
    ) -> Reduction {
        let result = Self::internal_PerformAction_void_ptr_tuple_Node_ptr_ref_string_ref_const_b3d44(
            this,
            untyped_action,
            args,
            call_description,
        );
        PrintAsActionResult::<Reduction>(&raw const result, os);
        result
    }

    /// An overload for when it's not possible to print the result. In this case we
    /// simply perform the action.
    #[inline]
    pub unsafe fn PerformActionAndPrintResult_void_0(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_ae173,
        call_description: *const basic_string<i8>,
        p4: *mut ostream,
    ) {
        Self::internal_PerformAction_void_ptr_tuple_ref_string_ref_const_51739(
            this,
            untyped_action,
            args,
            call_description,
        );
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_void_0_tuple_EmbedderStackState_ref(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<i32>,
        call_description: *const basic_string<i8>,
        p4: *mut ostream,
    ) {
        Self::PerformAction_tuple_EmbedderStackState_ref(this, untyped_action, args, call_description);
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_void_0_tuple_GCConfig_ref(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<GCConfig>,
        call_description: *const basic_string<i8>,
        p4: *mut ostream,
    ) {
        Self::PerformAction_tuple_GCConfig_ref(this, untyped_action, args, call_description);
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_void_0_tuple_f64_ref(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<f64>,
        call_description: *const basic_string<i8>,
        p4: *mut ostream,
    ) {
        Self::PerformAction_tuple_f64_ref(this, untyped_action, args, call_description);
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_void_0_tuple_122e_ref(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_122e,
        call_description: *const basic_string<i8>,
        p4: *mut ostream,
    ) {
        Self::PerformAction_tuple_122e_ref(this, untyped_action, args, call_description);
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_void_0_tuple_unique_ptr_Task_e724_ref(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_unique_ptr_Task_e724,
        call_description: *const basic_string<i8>,
        p4: *mut ostream,
    ) {
        Self::PerformAction_tuple_unique_ptr_Task_e724_ref(this, untyped_action, args, call_description);
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_void_0_tuple_unique_ptr_Task_cb6d_ref(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_unique_ptr_Task_cb6d,
        call_description: *const basic_string<i8>,
        p4: *mut ostream,
    ) {
        Self::PerformAction_tuple_unique_ptr_Task_cb6d_ref(this, untyped_action, args, call_description);
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_void_0_tuple_usize_ref(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<usize>,
        call_description: *const basic_string<i8>,
        p4: *mut ostream,
    ) {
        Self::PerformAction_tuple_usize_ref(this, untyped_action, args, call_description);
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_void_0_tuple_Node_ptr_ref(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut __Cr_tuple_39ed7<*mut Node>,
        call_description: *const basic_string<i8>,
        p4: *mut ostream,
    ) {
        Self::internal_PerformAction_void_ptr_tuple_Node_ptr_ref_string_ref_const_86115(
            this,
            untyped_action,
            args,
            call_description,
        );
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_void_0_tuple_Node_ptr_Node_ptr_ref(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_Node_ptr_Node_ptr,
        call_description: *const basic_string<i8>,
        p4: *mut ostream,
    ) {
        Self::PerformAction_tuple_Node_ptr_Node_ptr_ref(this, untyped_action, args, call_description);
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_void_0_tuple_Node_ptr_Node_ptr_u32_ref(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_Node_ptr_Node_ptr_u32,
        call_description: *const basic_string<i8>,
        p4: *mut ostream,
    ) {
        Self::PerformAction_tuple_Node_ptr_Node_ptr_u32_ref(this, untyped_action, args, call_description);
    }

    #[inline]
    pub unsafe fn PerformActionAndPrintResult_void_0_tuple_Node_ptr_458a_ref(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_Node_ptr_458a,
        call_description: *const basic_string<i8>,
        p4: *mut ostream,
    ) {
        Self::PerformAction_tuple_Node_ptr_458a_ref(this, untyped_action, args, call_description);
    }

    /// Returns the result of invoking this mock function with the given
    /// arguments. This function can be safely called from multiple
    /// threads concurrently.
    /// Calculates the result of invoking this mock function with the given
    /// arguments, prints it, and returns it.
    pub unsafe fn internal_InvokeWith_tuple_Isolate_ptr_ref_0e992(
        this: *mut Self,
        args: *mut __Cr_tuple_39ed7<*mut Isolate>,
    ) -> bool {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::internal_PerformDefaultAction_tuple_Isolate_ptr_ref_string_ref_const_d401a(
                        this,
                        args,
                        t_1.live(),
                    )
                };
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_d3808(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_bool_0(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_64538(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t_4, basic_string<i8>);
                Self::internal_PerformAction_void_ptr_tuple_Isolate_ptr_ref_string_ref_const_e38f2(
                    this,
                    untyped_action,
                    args,
                    {
                        <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                )
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_d2eef(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_bool_0(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn InvokeWith_tuple_FunctionRef_fn_ref(this: *mut Self, args: *mut tuple_FunctionRef_fn) -> bool {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction_tuple_FunctionRef_fn_ref(this, args, t_1.live())
                };
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_7fc95(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_bool_0_tuple_FunctionRef_fn_ref(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_bf030(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_FunctionRef_fn_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                })
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_9e101(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_bool_0_tuple_FunctionRef_fn_ref(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn internal_InvokeWith_tuple_ref_13d16(this: *mut Self, args: *mut __Cr_tuple_ae173) -> *const i8 {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::internal_PerformDefaultAction_tuple_ref_string_ref_const_8f1ed(this, args, t_1.live())
                };
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_2bc9f(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_const_i8_ptr_0(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_eed67(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t_4, basic_string<i8>);
                Self::internal_PerformAction_void_ptr_tuple_ref_string_ref_const_22499(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                })
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_7dfc0(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_const_i8_ptr_0(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn internal_InvokeWith_tuple_ref_1eea5(
        this: *mut Self,
        args: *mut __Cr_tuple_ae173,
    ) -> __Cr_optional_15d95<i32> {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::internal_PerformDefaultAction_tuple_ref_string_ref_const_066ae(this, args, t_1.live())
                };
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_f0a38(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_optional_EmbedderStackState_0(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_6c01a(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t_4, basic_string<i8>);
                Self::internal_PerformAction_void_ptr_tuple_ref_string_ref_const_8a157(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                })
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_2b21d(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_optional_EmbedderStackState_0(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn internal_InvokeWith_tuple_ref_47472(
        this: *mut Self,
        args: *mut __Cr_tuple_ae173,
    ) -> __Cr_optional_15d95<i32> {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::internal_PerformDefaultAction_tuple_ref_string_ref_const_9092f(this, args, t_1.live())
                };
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_069eb(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_optional_i32_0(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_3b83f(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t_4, basic_string<i8>);
                Self::internal_PerformAction_void_ptr_tuple_ref_string_ref_const_42332(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                })
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_42d71(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_optional_i32_0(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn internal_InvokeWith_tuple_ref_93a3f(this: *mut Self, args: *mut __Cr_tuple_ae173) -> usize {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::internal_PerformDefaultAction_tuple_ref_string_ref_const_da25f(this, args, t_1.live())
                };
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_41115(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_usize_0(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_c801e(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t_4, basic_string<i8>);
                Self::internal_PerformAction_void_ptr_tuple_ref_string_ref_const_c78e0(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                })
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_79ffa(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_usize_0(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn InvokeWith_tuple_Isolate_ptr_Local_Object_ref(
        this: *mut Self,
        args: *mut tuple_Isolate_ptr_Local_Object,
    ) -> Maybe<bool> {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction_tuple_Isolate_ptr_Local_Object_ref(this, args, t_1.live())
                };
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_3d0e8(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_Maybe_bool_0(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_2ba83(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_Isolate_ptr_Local_Object_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                })
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_60dfb(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_Maybe_bool_0(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn InvokeWith_tuple_Isolate_ptr_8b82_ref(
        this: *mut Self,
        args: *mut tuple_Isolate_ptr_8b82,
    ) -> Maybe<u32> {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction_tuple_Isolate_ptr_8b82_ref(this, args, t_1.live())
                };
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_84521(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_Maybe_u32_0(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_7b9e1(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_Isolate_ptr_8b82_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                })
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_ddb50(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_Maybe_u32_0(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn internal_InvokeWith_tuple_Isolate_ptr_ref_b287d(
        this: *mut Self,
        args: *mut __Cr_tuple_39ed7<*mut Isolate>,
    ) -> MaybeLocal<Object> {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::internal_PerformDefaultAction_tuple_Isolate_ptr_ref_string_ref_const_1b0a2(
                        this,
                        args,
                        t_1.live(),
                    )
                };
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_873ae(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_MaybeLocal_Object_0(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_80165(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t_4, basic_string<i8>);
                Self::internal_PerformAction_void_ptr_tuple_Isolate_ptr_ref_string_ref_const_aa6cc(
                    this,
                    untyped_action,
                    args,
                    {
                        <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                )
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_61098(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_MaybeLocal_Object_0(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn InvokeWith_tuple_Isolate_ptr_u32_ref(
        this: *mut Self,
        args: *mut tuple_Isolate_ptr_u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction_tuple_Isolate_ptr_u32_ref(this, args, t_1.live())
                };
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_5d79f(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_MaybeLocal_SharedArrayBuffer_0(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_3b1cf(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_Isolate_ptr_u32_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                })
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_b77cd(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_MaybeLocal_SharedArrayBuffer_0(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn internal_InvokeWith_tuple_Node_ptr_ref_b1e03(
        this: *mut Self,
        args: *mut __Cr_tuple_39ed7<*mut Node>,
    ) -> Reduction {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction_tuple_Node_ptr_ref(this, args, t_1.live())
                };
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_8ff08(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_Reduction_0(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_99c30(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t_4, basic_string<i8>);
                Self::internal_PerformAction_void_ptr_tuple_Node_ptr_ref_string_ref_const_b3d44(
                    this,
                    untyped_action,
                    args,
                    {
                        <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                )
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_1f98f(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_Reduction_0(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn internal_InvokeWith_tuple_ref_80e0e(this: *mut Self, args: *mut __Cr_tuple_ae173) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::internal_PerformDefaultAction_tuple_ref_string_ref_const_67226(this, args, t_1.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_2e414(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_void_0(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_7ec66(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t_4, basic_string<i8>);
                Self::internal_PerformAction_void_ptr_tuple_ref_string_ref_const_51739(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
            }
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_a648f(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_void_0(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn InvokeWith_tuple_EmbedderStackState_ref(this: *mut Self, args: *mut __Cr_tuple_39ed7<i32>) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction::<EmbedderStackState>(this, args, t_1.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_18251(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_void_0_tuple_EmbedderStackState_ref(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_60763(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_EmbedderStackState_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
            }
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_9e761(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_void_0_tuple_EmbedderStackState_ref(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn InvokeWith_tuple_GCConfig_ref(this: *mut Self, args: *mut __Cr_tuple_39ed7<GCConfig>) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction_tuple_GCConfig_ref(this, args, t_1.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_e3844(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_void_0_tuple_GCConfig_ref(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_87211(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_GCConfig_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
            }
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_cbe75(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_void_0_tuple_GCConfig_ref(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn InvokeWith_tuple_f64_ref(this: *mut Self, args: *mut __Cr_tuple_39ed7<f64>) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction::<f64>(this, args, t_1.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_e4e50(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_void_0_tuple_f64_ref(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_5e1f7(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_f64_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
            }
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_2ed72(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_void_0_tuple_f64_ref(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn InvokeWith_tuple_122e_ref(this: *mut Self, args: *mut tuple_122e) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction_tuple_122e_ref(this, args, t_1.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_d162a(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_void_0_tuple_122e_ref(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_0940c(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_122e_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
            }
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_32a22(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_void_0_tuple_122e_ref(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn InvokeWith_tuple_unique_ptr_Task_e724_ref(this: *mut Self, args: *mut tuple_unique_ptr_Task_e724) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction_tuple_unique_ptr_Task_e724_ref(this, args, t_1.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_e092e(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_void_0_tuple_unique_ptr_Task_e724_ref(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_72f68(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_unique_ptr_Task_e724_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
            }
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_ed679(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_void_0_tuple_unique_ptr_Task_e724_ref(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn InvokeWith_tuple_unique_ptr_Task_cb6d_ref(this: *mut Self, args: *mut tuple_unique_ptr_Task_cb6d) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction_tuple_unique_ptr_Task_cb6d_ref(this, args, t_1.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_22fd9(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_void_0_tuple_unique_ptr_Task_cb6d_ref(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_e56ac(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_unique_ptr_Task_cb6d_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
            }
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_948d0(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_void_0_tuple_unique_ptr_Task_cb6d_ref(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn InvokeWith_tuple_usize_ref(this: *mut Self, args: *mut __Cr_tuple_39ed7<usize>) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction::<usize>(this, args, t_1.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_cd02c(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_void_0_tuple_usize_ref(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_05c70(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_usize_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
            }
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_ef33d(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_void_0_tuple_usize_ref(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn internal_InvokeWith_tuple_Node_ptr_ref_39281(
        this: *mut Self,
        args: *mut __Cr_tuple_39ed7<*mut Node>,
    ) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction::<*mut Node>(this, args, t_1.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_98222(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_void_0_tuple_Node_ptr_ref(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_9ee73(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t_4, basic_string<i8>);
                Self::internal_PerformAction_void_ptr_tuple_Node_ptr_ref_string_ref_const_86115(
                    this,
                    untyped_action,
                    args,
                    {
                        <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                );
            }
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_686bd(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_void_0_tuple_Node_ptr_ref(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn InvokeWith_tuple_Node_ptr_Node_ptr_ref(this: *mut Self, args: *mut tuple_Node_ptr_Node_ptr) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction_tuple_Node_ptr_Node_ptr_ref(this, args, t_1.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_be3da(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_void_0_tuple_Node_ptr_Node_ptr_ref(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_6956d(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_Node_ptr_Node_ptr_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
            }
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_27aaf(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_void_0_tuple_Node_ptr_Node_ptr_ref(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn InvokeWith_tuple_Node_ptr_Node_ptr_u32_ref(this: *mut Self, args: *mut tuple_Node_ptr_Node_ptr_u32) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction_tuple_Node_ptr_Node_ptr_u32_ref(this, args, t_1.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_4d923(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_void_0_tuple_Node_ptr_Node_ptr_u32_ref(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_cc052(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_Node_ptr_Node_ptr_u32_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
            }
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_b4547(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_void_0_tuple_Node_ptr_Node_ptr_u32_ref(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn InvokeWith_tuple_Node_ptr_458a_ref(this: *mut Self, args: *mut tuple_Node_ptr_458a) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        if vector_shared_ptr_ExpectationBase::size(&raw const (*this).base.untyped_expectations_) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::GetReactionOnUninterestingCalls(UntypedFunctionMockerBase::MockObject(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of ReportUninterestingCall().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if reaction == kAllow {
                LogIsVisible(kInfo)
            } else if reaction == kWarn {
                LogIsVisible(kWarning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    });
                    Self::PerformDefaultAction_tuple_Node_ptr_458a_ref(this, args, t_1.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::internal_UntypedDescribeUninterestingCall_void_ptr_ostream_ptr_const_7d8c6(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            // Perform the action, print the result, and then report the uninteresting
            // call.
            //
            // We use RAII to do the latter in case R is void or a non-moveable type. In
            // either case we can't assign it to a local variable.
            //
            // Note that std::bind() is essential here.
            // We *don't* use any local callback types (like lambdas).
            // Doing so slows down compilation dramatically because the *constructor* of
            // std::function<T> is re-instantiated with different template
            // parameters each time.
            let _report_uninteresting_call =
                rt::scoped(UntypedFunctionMockerBase_UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t_3, basic_string<i8>);
                Self::PerformActionAndPrintResult_void_0_tuple_Node_ptr_458a_ref(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str__const(t_3.p(), ss);
                        t_3.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        rt::local!(why, stringstream);
        stringstream::ctor(why);
        let _why = rt::guard(why);
        rt::local!(loc, stringstream);
        stringstream::ctor(loc);
        let _loc = rt::guard(loc);
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The UntypedFindMatchingExpectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::internal_UntypedFindMatchingExpectation_void_ptr_void_ptr_ptr_bool_ptr_ostream_ptr_ostr_11ef7(
                this,
                args as *const rt::c_void,
                &raw mut untyped_action,
                &raw mut is_excessive,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (why as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of Expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || LogIsVisible(kInfo);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t_4, basic_string<i8>);
                Self::PerformAction_tuple_Node_ptr_458a_ref(this, untyped_action, args, {
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                });
            }
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::Name(this as *const UntypedFunctionMockerBase),
        );
        Self::internal_UntypedPrintArgs_void_ptr_ostream_ptr_const_b498c(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::DescribeLocationTo(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
        // Perform the action, print the result, and then fail or log in whatever way
        // is appropriate.
        //
        // We use RAII to do the latter in case R is void or a non-moveable type. In
        // either case we can't assign it to a local variable.
        //
        // Note that we *don't* use any local callback types (like lambdas) here.
        // Doing so slows down compilation dramatically because the *constructor* of
        // std::function<T> is re-instantiated with different template
        // parameters each time.
        let _handle_failures = rt::scoped(UntypedFunctionMockerBase_FailureCleanupHandler {
            ss,
            why,
            loc,
            untyped_expectation,
            found,
            is_excessive,
        });
        {
            rt::temp!(t_5, basic_string<i8>);
            Self::PerformActionAndPrintResult_void_0_tuple_Node_ptr_458a_ref(
                this,
                untyped_action,
                args,
                {
                    stringstream::str__const(t_5.p(), ss);
                    t_5.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }
}
