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

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_platform::{IdleTask, Task};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{
    __policy_storage, function, function_17, function_18, function_2, function_29, function_3, function_30,
    function_31, function_4, function_5, function_6, function_7, function_9,
};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_ptr};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, string};
use crate::lib::tuple::{
    TupleIdleTask, TupleIsolateLocal, TupleIsolateMatcherObject, TupleIsolateMatcherSharedArrayBuffer, TupleMatcher,
    TupleMatcherMatcher, TupleNodeMatcherNode, TupleNodeMatcherU32, TupleTask, TupleTaskMatcherF64,
    TupleTaskMatcherSourceLocation, TupleUniquePtr, tuple, tuple_0, tuple_1_2, tuple_1_4, tuple_2, tuple_4,
};
use crate::lib::vector::{VectorExpectationBase, vector};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32, make_tuple_node_matcher,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_actions::BuiltInDefaultValuePtr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    universal_print_f64, universal_print_isolate, universal_print_node, universal_print_node_2, universal_print_node_3,
    universal_print_tuple,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, Action_2, Action_3, BuiltInDefaultValue, BuiltInDefaultValueBool, BuiltInDefaultValueUsize,
    DoDefaultAction, OnceAction, do_default,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::a;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    ActionAdaptor, CallReaction, Expectation, ExpectationBase, ExpectationBaseClause, FailureCleanupHandler,
    FunctionMocker, FunctionMockerVtable, Mock, MockSpec, MockSpec_2, MockSpec_3, OnCallSpec_18, OnCallSpec_20,
    Sequence, TypedExpectation, TypedExpectationVtable, TypedExpectationVtable_10, TypedExpectationVtable_11,
    TypedExpectationVtable_12, TypedExpectationVtable_13, TypedExpectationVtable_14, TypedExpectationVtable_2,
    TypedExpectationVtable_3, TypedExpectationVtable_4, TypedExpectationVtable_5, TypedExpectationVtable_6,
    TypedExpectationVtable_7, TypedExpectationVtable_8, TypedExpectationVtable_9, TypedExpectation_10,
    TypedExpectation_12, TypedExpectation_13, TypedExpectation_15, TypedExpectation_16, TypedExpectation_17,
    TypedExpectation_18, TypedExpectation_2, TypedExpectation_20, TypedExpectation_6, TypedExpectation_7,
    TypedExpectation_8, TypedExpectation_9, UninterestingCallCleanupHandler, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::LogSeverity;
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::log_is_visible;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, MatcherIsolate, MatcherIsolate_2, MatcherNode_2, MatcherNode_3, MatcherTaskTuple,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinter, UniversalPrinterOptional, universal_print_tuple_2, universal_print_unique_ptr,
};
use rt::offset_of;

impl OnCallSpec_18 {
    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) {
        Action::<function_5<*const __policy_storage, *mut Node, *mut Node>>::destroy(&raw mut (*this).action);
        MatcherNode_3::destroy_node_tuple(&raw mut (*this).extra_matcher);
        TupleMatcherMatcher::<Matcher<*mut Node>, Matcher<*mut Node>>::destroy_node(&raw mut (*this).matchers);
    }
}

impl OnCallSpec_20 {
    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) {
        Action_3::destroy(&raw mut (*this).action);
        MatcherNode_2::destroy_node_tuple(&raw mut (*this).extra_matcher);
        TupleNodeMatcherNode::destroy_node(&raw mut (*this).matchers);
    }
}

impl ActionAdaptor<function_2<usize>> {
    #[inline]
    pub unsafe fn call(self) -> usize { OnceAction::<function_2<usize>>::call(self.once_action.deref()) }
}

impl ActionAdaptor<function_6> {
    #[inline]
    pub unsafe fn call(self) { OnceAction::<function_6>::call(self.once_action.deref()); }
}

impl TypedExpectation_2 {
    #[inline]
    pub unsafe fn construct_isolate(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleMatcher<Matcher<*mut Isolate>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleMatcher::<Matcher<*mut Isolate>>::new_copy(m);
        a::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_3<*mut Isolate>>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_3<*mut Isolate>>;
            if !p.is_null() {
                Action::<function_3<*mut Isolate>>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_3<*mut Isolate>>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::destroy_isolate(
            &raw mut (*this).extra_matcher,
        );
        TupleMatcher::<Matcher<*mut Isolate>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    /// Returns an Expectation object that references and co-owns this
    /// expectation.
    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation<tuple_0, tuple_0, function_2<usize>> {
    #[inline]
    pub unsafe fn construct_tuple(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const tuple_0,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_2_VTABLE);
        (*this).owner = owner;
        a::<*const tuple_0, tuple_0>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_2<usize>>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_2_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_2<usize>>;
            if !p.is_null() {
                Action::<function_2<usize>>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_2<usize>>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const tuple_0, tuple_0>::destroy_tuple(&raw mut (*this).extra_matcher);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation_6 {
    #[inline]
    pub unsafe fn construct_isolate(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleIsolateMatcherObject,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_3_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleIsolateMatcherObject::new_copy(m);
        a::<*const TupleIsolateLocal<Local<Object>>, TupleIsolateLocal<Local<Object>>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_17>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_3_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_17>;
            if !p.is_null() {
                Action::<function_17>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_17>::destroy(&raw mut (*this).repeated_action);
        MatcherIsolate::destroy_isolate(&raw mut (*this).extra_matcher);
        TupleIsolateMatcherObject::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation_7 {
    #[inline]
    pub unsafe fn construct_isolate(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleIsolateMatcherSharedArrayBuffer,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_4_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleIsolateMatcherSharedArrayBuffer::new_copy(m);
        a::<*const TupleIsolateLocal<Local<SharedArrayBuffer>>, TupleIsolateLocal<Local<SharedArrayBuffer>>>(
            &raw mut (*this).extra_matcher,
        );
        DoDefaultAction::to_fn_action::<function_18>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_4_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_18>;
            if !p.is_null() {
                Action::<function_18>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_18>::destroy(&raw mut (*this).repeated_action);
        MatcherIsolate_2::destroy_isolate(&raw mut (*this).extra_matcher);
        TupleIsolateMatcherSharedArrayBuffer::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation_8 {
    #[inline]
    pub unsafe fn construct_isolate_2(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleMatcher<Matcher<*mut Isolate>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_5_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleMatcher::<Matcher<*mut Isolate>>::new_copy(m);
        a::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_3<*mut Isolate, MaybeLocal<Object>>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_5_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_3<*mut Isolate, MaybeLocal<Object>>>;
            if !p.is_null() {
                Action::<function_3<*mut Isolate, MaybeLocal<Object>>>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_3<*mut Isolate, MaybeLocal<Object>>>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::destroy_isolate(
            &raw mut (*this).extra_matcher,
        );
        TupleMatcher::<Matcher<*mut Isolate>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer_2(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle_2(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation_9 {
    #[inline]
    pub unsafe fn construct_isolate(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_6_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleMatcherMatcher::<Matcher<*mut Isolate>, Matcher<u32>>::new_copy(m);
        a::<*const TupleIsolateU32, TupleIsolateU32>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_6_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action_2;
            if !p.is_null() {
                Action_2::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action_2::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const TupleIsolateU32, TupleIsolateU32>::destroy_isolate(&raw mut (*this).extra_matcher);
        TupleMatcherMatcher::<Matcher<*mut Isolate>, Matcher<u32>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation_10 {
    #[inline]
    pub unsafe fn construct_node(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleMatcher<Matcher<*mut Node>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_7_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleMatcher::<Matcher<*mut Node>>::new_copy(m);
        a::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_3<*mut Node, Reduction>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_7_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_3<*mut Node, Reduction>>;
            if !p.is_null() {
                Action::<function_3<*mut Node, Reduction>>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_3<*mut Node, Reduction>>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::destroy_node_tuple(
            &raw mut (*this).extra_matcher,
        );
        TupleMatcher::<Matcher<*mut Node>>::destroy_node(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    /// Implements the .InSequence() clause.
    #[inline]
    pub unsafe fn in_sequence(this: *mut Self, s: *const Sequence) -> *mut Self {
        ExpectationBase::expect_spec_property(this as *const ExpectationBase, (*this).base.last_clause as i32 <= ExpectationBaseClause::InSequence as i32, &rt::scoped(string::with_s(c".InSequence() cannot appear after .After(), .WillOnce(), .WillRepeatedly(), or .RetiresOnSaturation().".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        (*this).base.last_clause = ExpectationBaseClause::InSequence;
        {
            rt::temp!(t, Expectation);
            Self::get_handle(t.p(), this);
            Sequence::add_expectation(s, t.live());
        }
        this
    }

    #[inline]
    pub unsafe fn in_sequence_with_s2(this: *mut Self, s1: *const Sequence, s2: *const Sequence) -> *mut Self {
        Self::in_sequence(Self::in_sequence(this, s1), s2)
    }

    #[inline]
    pub unsafe fn in_sequence_with_s2_and_s3(
        this: *mut Self,
        s1: *const Sequence,
        s2: *const Sequence,
        s3: *const Sequence,
    ) -> *mut Self {
        Self::in_sequence(Self::in_sequence_with_s2(this, s1, s2), s3)
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation<tuple_0, tuple_0, function_6> {
    #[inline]
    pub unsafe fn construct_tuple(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const tuple_0,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_8_VTABLE);
        (*this).owner = owner;
        a::<*const tuple_0, tuple_0>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_6>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_8_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_6>;
            if !p.is_null() {
                Action::<function_6>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_6>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const tuple_0, tuple_0>::destroy_tuple(&raw mut (*this).extra_matcher);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation_12 {
    #[inline]
    pub unsafe fn construct_gc_config(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleMatcher<Matcher<GCConfig>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_9_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleMatcher::<Matcher<GCConfig>>::new_copy(m);
        a::<*const TupleGCConfig, TupleGCConfig>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function<*const __policy_storage, *mut GCConfig>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_9_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function<*const __policy_storage, *mut GCConfig>>;
            if !p.is_null() {
                Action::<function<*const __policy_storage, *mut GCConfig>>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function<*const __policy_storage, *mut GCConfig>>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const TupleGCConfig, TupleGCConfig>::destroy_gc_config(&raw mut (*this).extra_matcher);
        TupleMatcher::<Matcher<GCConfig>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation_13 {
    #[inline]
    pub unsafe fn construct_f64(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleMatcher<Matcher<f64>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_10_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleMatcher::<Matcher<f64>>::new_copy(m);
        a::<*const TupleF64, TupleF64>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function<*const __policy_storage, f64>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_10_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function<*const __policy_storage, f64>>;
            if !p.is_null() {
                Action::<function<*const __policy_storage, f64>>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function<*const __policy_storage, f64>>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const TupleF64, TupleF64>::destroy_f64_tuple(&raw mut (*this).extra_matcher);
        TupleMatcher::<Matcher<f64>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation_15 {
    #[inline]
    pub unsafe fn construct_task(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleTaskMatcherSourceLocation,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_11_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleTaskMatcherSourceLocation::new_copy(m);
        a::<
            *const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
            TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
        >(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_30>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_11_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_30>;
            if !p.is_null() {
                Action::<function_30>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_30>::destroy(&raw mut (*this).repeated_action);
        MatcherTaskTuple::destroy_task_tuple(&raw mut (*this).extra_matcher);
        TupleTaskMatcherSourceLocation::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation_16 {
    #[inline]
    pub unsafe fn construct_usize(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleMatcher<Matcher<usize>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_12_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleMatcher::<Matcher<usize>>::new_copy(m);
        a::<*const tuple_1_4, tuple_1_4>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function<*const __policy_storage, usize>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_12_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function<*const __policy_storage, usize>>;
            if !p.is_null() {
                Action::<function<*const __policy_storage, usize>>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function<*const __policy_storage, usize>>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const tuple_1_4, tuple_1_4>::destroy_usize_tuple(&raw mut (*this).extra_matcher);
        TupleMatcher::<Matcher<usize>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation_17 {
    #[inline]
    pub unsafe fn construct_node(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleMatcher<Matcher<*mut Node>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_13_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleMatcher::<Matcher<*mut Node>>::new_copy(m);
        a::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function<*const __policy_storage, *mut Node>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_13_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function<*const __policy_storage, *mut Node>>;
            if !p.is_null() {
                Action::<function<*const __policy_storage, *mut Node>>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function<*const __policy_storage, *mut Node>>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::destroy_node_tuple(
            &raw mut (*this).extra_matcher,
        );
        TupleMatcher::<Matcher<*mut Node>>::destroy_node(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation_18 {
    #[inline]
    pub unsafe fn construct_node(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_14_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleMatcherMatcher::<Matcher<*mut Node>, Matcher<*mut Node>>::new_copy(m);
        a::<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_5<*const __policy_storage, *mut Node, *mut Node>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_14_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_5<*const __policy_storage, *mut Node, *mut Node>>;
            if !p.is_null() {
                Action::<function_5<*const __policy_storage, *mut Node, *mut Node>>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_5<*const __policy_storage, *mut Node, *mut Node>>::destroy(&raw mut (*this).repeated_action);
        MatcherNode_3::destroy_node_tuple(&raw mut (*this).extra_matcher);
        TupleMatcherMatcher::<Matcher<*mut Node>, Matcher<*mut Node>>::destroy_node(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

impl TypedExpectation_20 {
    #[inline]
    pub unsafe fn construct_node(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const TupleNodeMatcherNode,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_15_VTABLE);
        (*this).owner = owner;
        (*this).matchers = TupleNodeMatcherNode::new_copy(m);
        a::<
            *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
            tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
        >(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_9<*mut Node, *mut Node, *mut Node, *mut Node>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TYPED_EXPECTATION_15_VTABLE);
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(
            &raw mut (*this).base.untyped_actions
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action_3;
            if !p.is_null() {
                Action_3::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action_3::destroy(&raw mut (*this).repeated_action);
        MatcherNode_2::destroy_node_tuple(&raw mut (*this).extra_matcher);
        TupleNodeMatcherNode::destroy_node(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    pub unsafe fn maybe_describe_extra_matcher_to_by_pointer(this: *mut Self, os: *mut ostream) {
        Self::maybe_describe_extra_matcher_to(this, os)
    }

    #[inline]
    pub unsafe fn get_handle(ret: *mut Expectation, this: *mut Self) {
        UntypedFunctionMockerBase::get_handle_of(
            ret,
            (*this).owner as *mut UntypedFunctionMockerBase,
            this as *mut ExpectationBase,
        );
    }
}

/// Implements an expectation for the given function type.
/// class TypedExpectation
pub static TYPED_EXPECTATION_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_2 {
            destroy: TypedExpectation_2::destroy,
            delete: |p0| unsafe {
                TypedExpectation_2::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_2::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation_2::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_2_VTABLE: rt::Const<(
    rt::VTable<TypedExpectationVtable<tuple_0, tuple_0, function_2<usize>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedExpectationVtable::<tuple_0, tuple_0, function_2<usize>> {
        destroy: TypedExpectation::<tuple_0, tuple_0, function_2<usize>>::destroy,
        delete: |p0| unsafe {
            TypedExpectation::<tuple_0, tuple_0, function_2<usize>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        maybe_describe_extra_matcher_to:
            TypedExpectation::<tuple_0, tuple_0, function_2<usize>>::maybe_describe_extra_matcher_to_by_pointer,
        get_handle: TypedExpectation::<tuple_0, tuple_0, function_2<usize>>::get_handle,
    },
},));

pub static TYPED_EXPECTATION_3_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_3>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_3 {
            destroy: TypedExpectation_6::destroy,
            delete: |p0| unsafe {
                TypedExpectation_6::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_6::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation_6::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_4_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_4>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_4 {
            destroy: TypedExpectation_7::destroy,
            delete: |p0| unsafe {
                TypedExpectation_7::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_7::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation_7::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_5_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_5>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_5 {
            destroy: TypedExpectation_8::destroy_2,
            delete: |p0| unsafe {
                TypedExpectation_8::destroy_2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_8::maybe_describe_extra_matcher_to_by_pointer_2,
            get_handle: TypedExpectation_8::get_handle_2,
        },
    },));

pub static TYPED_EXPECTATION_6_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_6>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_6 {
            destroy: TypedExpectation_9::destroy,
            delete: |p0| unsafe {
                TypedExpectation_9::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_9::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation_9::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_7_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_7>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_7 {
            destroy: TypedExpectation_10::destroy,
            delete: |p0| unsafe {
                TypedExpectation_10::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_10::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation_10::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_8_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable<tuple_0, tuple_0, function_6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable::<tuple_0, tuple_0, function_6> {
            destroy: TypedExpectation::<tuple_0, tuple_0, function_6>::destroy,
            delete: |p0| unsafe {
                TypedExpectation::<tuple_0, tuple_0, function_6>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to:
                TypedExpectation::<tuple_0, tuple_0, function_6>::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation::<tuple_0, tuple_0, function_6>::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_9_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_8 {
            destroy: TypedExpectation_12::destroy,
            delete: |p0| unsafe {
                TypedExpectation_12::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_12::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation_12::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_10_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_9>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_9 {
            destroy: TypedExpectation_13::destroy,
            delete: |p0| unsafe {
                TypedExpectation_13::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_13::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation_13::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_11_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_10>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_10 {
            destroy: TypedExpectation_15::destroy,
            delete: |p0| unsafe {
                TypedExpectation_15::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_15::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation_15::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_12_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_11>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_11 {
            destroy: TypedExpectation_16::destroy,
            delete: |p0| unsafe {
                TypedExpectation_16::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_16::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation_16::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_13_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_12>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_12 {
            destroy: TypedExpectation_17::destroy,
            delete: |p0| unsafe {
                TypedExpectation_17::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_17::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation_17::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_14_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_13>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_13 {
            destroy: TypedExpectation_18::destroy,
            delete: |p0| unsafe {
                TypedExpectation_18::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_18::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation_18::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_15_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_14>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_14 {
            destroy: TypedExpectation_20::destroy,
            delete: |p0| unsafe {
                TypedExpectation_20::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_20::maybe_describe_extra_matcher_to_by_pointer,
            get_handle: TypedExpectation_20::get_handle,
        },
    },));

impl MockSpec_3 {
    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) {
        TupleMatcherMatcher::<Matcher<*mut Node>, Matcher<*mut Node>>::destroy_node(&raw mut (*this).matchers);
    }
}

impl MockSpec<TupleNodeMatcherNode> {
    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) { TupleNodeMatcherNode::destroy_node(&raw mut (*this).matchers); }
}

/// class MockSpec
impl rt::Destroy for MockSpec<TupleMatcher<Matcher<*mut Isolate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleMatcher<Matcher<*mut Isolate>>>) {
        MockSpec::<TupleMatcher<Matcher<*mut Isolate>>>::destroy(this)
    }
}

impl rt::Destroy for MockSpec<TupleIsolateMatcherObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleIsolateMatcherObject>) {
        MockSpec::<TupleIsolateMatcherObject>::destroy(this)
    }
}

impl rt::Destroy for MockSpec<TupleIsolateMatcherSharedArrayBuffer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleIsolateMatcherSharedArrayBuffer>) {
        MockSpec::<TupleIsolateMatcherSharedArrayBuffer>::destroy(this)
    }
}

impl rt::Destroy for MockSpec_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec_2) { MockSpec_2::destroy(this) }
}

impl rt::Destroy for MockSpec<TupleMatcher<Matcher<*mut Node>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleMatcher<Matcher<*mut Node>>>) {
        MockSpec::<TupleMatcher<Matcher<*mut Node>>>::destroy_2(this)
    }
}

impl rt::Destroy for MockSpec<TupleMatcher<Matcher<GCConfig>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleMatcher<Matcher<GCConfig>>>) {
        MockSpec::<TupleMatcher<Matcher<GCConfig>>>::destroy(this)
    }
}

impl rt::Destroy for MockSpec<TupleMatcher<Matcher<f64>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleMatcher<Matcher<f64>>>) {
        MockSpec::<TupleMatcher<Matcher<f64>>>::destroy(this)
    }
}

impl rt::Destroy for MockSpec<TupleTaskMatcherSourceLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleTaskMatcherSourceLocation>) {
        MockSpec::<TupleTaskMatcherSourceLocation>::destroy(this)
    }
}

impl rt::Destroy for MockSpec<TupleMatcher<Matcher<usize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleMatcher<Matcher<usize>>>) {
        MockSpec::<TupleMatcher<Matcher<usize>>>::destroy(this)
    }
}

impl rt::Destroy for MockSpec_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec_3) { MockSpec_3::destroy_fn(this) }
}

impl rt::Destroy for MockSpec<TupleNodeMatcherNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleNodeMatcherNode>) { MockSpec::<TupleNodeMatcherNode>::destroy_fn(this) }
}

/// Prints the held value as an action's result to os.
pub unsafe fn print_as_action_result_bool(result: *const bool, os: *mut ostream) {
    print_str(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinter::print_bool(*result, os);
}

pub unsafe fn print_as_action_result_str(result: *const *const i8, os: *mut ostream) {
    print_str(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinter::print_str(*result, os);
}

pub unsafe fn print_as_action_result_embedder_stack_state(
    result: *const optional<EmbedderStackState>,
    os: *mut ostream,
) {
    print_str(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinterOptional::<optional<EmbedderStackState>>::print(result, os);
}

pub unsafe fn print_as_action_result_i32(result: *const optional<i32>, os: *mut ostream) {
    print_str(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinterOptional::<optional<i32>>::print_optional(result, os);
}

pub unsafe fn print_as_action_result_usize(result: *const usize, os: *mut ostream) {
    print_str(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinter::print::<usize>(*result, os);
}

impl FunctionMocker {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_2(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_2_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_3(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_3_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_4(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_4_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_5(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_5_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_6(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_6_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_7(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_7_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_8(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_8_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_9(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_9_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_10(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_10_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_11(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_11_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_12(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_12_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_13(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_13_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_14(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_14_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_15(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_15_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_16(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_16_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_17(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_17_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_18(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_18_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_19(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_19_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_20(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_20_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_21(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_21_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_22(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_22_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_23(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = rt::table!(FUNCTION_MOCKER_23_VTABLE);
    }

    pub unsafe fn destroy_by_pointer(this: *mut Self) {
        Self::destroy::<TupleMatcher<Matcher<*mut Isolate>>, tuple_1_2<*mut Isolate>, function_3<*mut Isolate>>(this)
    }

    pub unsafe fn dispose(this: *mut Self) {
        Self::destroy::<
            TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>,
            TupleFnFunctionRef,
            function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>,
        >(this)
    }

    pub unsafe fn dispose_2(this: *mut Self) { Self::destroy::<tuple_0, tuple_0, function_2<*const i8>>(this) }

    pub unsafe fn dispose_3(this: *mut Self) {
        Self::destroy::<tuple_0, tuple_0, function_2<optional<EmbedderStackState>>>(this)
    }

    pub unsafe fn dispose_4(this: *mut Self) { Self::destroy::<tuple_0, tuple_0, function_2<optional<i32>>>(this) }

    pub unsafe fn dispose_5(this: *mut Self) { Self::destroy::<tuple_0, tuple_0, function_2<usize>>(this) }

    pub unsafe fn dispose_6(this: *mut Self) {
        Self::destroy::<TupleIsolateMatcherObject, TupleIsolateLocal<Local<Object>>, function_17>(this)
    }

    pub unsafe fn dispose_7(this: *mut Self) {
        Self::destroy::<TupleIsolateMatcherSharedArrayBuffer, TupleIsolateLocal<Local<SharedArrayBuffer>>, function_18>(
            this,
        )
    }

    pub unsafe fn dispose_8(this: *mut Self) {
        Self::destroy::<
            TupleMatcher<Matcher<*mut Isolate>>,
            tuple_1_2<*mut Isolate>,
            function_3<*mut Isolate, MaybeLocal<Object>>,
        >(this)
    }

    pub unsafe fn dispose_9(this: *mut Self) {
        Self::destroy::<
            TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
            TupleIsolateU32,
            function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
        >(this)
    }

    pub unsafe fn dispose_10(this: *mut Self) {
        Self::destroy::<TupleMatcher<Matcher<*mut Node>>, tuple_1_2<*mut Node>, function_3<*mut Node, Reduction>>(this)
    }

    pub unsafe fn dispose_11(this: *mut Self) { Self::destroy::<tuple_0, tuple_0, function_6>(this) }

    pub unsafe fn dispose_12(this: *mut Self) {
        Self::destroy::<
            TupleMatcher<Matcher<EmbedderStackState>>,
            TupleEmbedderStackState,
            function<*const __policy_storage, i32>,
        >(this)
    }

    pub unsafe fn dispose_13(this: *mut Self) {
        Self::destroy::<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>(
            this,
        )
    }

    pub unsafe fn dispose_14(this: *mut Self) {
        Self::destroy::<TupleMatcher<Matcher<f64>>, TupleF64, function<*const __policy_storage, f64>>(this)
    }

    pub unsafe fn dispose_15(this: *mut Self) {
        Self::destroy::<TupleIdleTask, TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>, function_29>(
            this,
        )
    }

    pub unsafe fn dispose_16(this: *mut Self) {
        Self::destroy::<
            TupleTaskMatcherSourceLocation,
            TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
            function_30,
        >(this)
    }

    pub unsafe fn dispose_17(this: *mut Self) { Self::destroy::<TupleTaskMatcherF64, TupleTask, function_31>(this) }

    pub unsafe fn dispose_18(this: *mut Self) {
        Self::destroy::<TupleMatcher<Matcher<usize>>, tuple_1_4, function<*const __policy_storage, usize>>(this)
    }

    pub unsafe fn dispose_19(this: *mut Self) {
        Self::destroy::<
            TupleMatcher<Matcher<*mut Node>>,
            tuple_1_2<*mut Node>,
            function<*const __policy_storage, *mut Node>,
        >(this)
    }

    pub unsafe fn dispose_20(this: *mut Self) {
        Self::destroy::<
            TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
            tuple_2<*mut Node, *mut Node>,
            function_5<*const __policy_storage, *mut Node, *mut Node>,
        >(this)
    }

    pub unsafe fn dispose_21(this: *mut Self) {
        Self::destroy::<TupleNodeMatcherU32, tuple<*mut Node, *mut Node, u32>, function_7<*mut Node, *mut Node, u32>>(
            this,
        )
    }

    pub unsafe fn dispose_22(this: *mut Self) {
        Self::destroy::<
            TupleNodeMatcherNode,
            tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
            function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleMatcher<Matcher<*mut Isolate>>,
            tuple_1_2<*mut Isolate>,
            function_3<*mut Isolate>,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_2(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>,
            TupleFnFunctionRef,
            function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_3(this: *mut Self) {
        Self::clear_default_actions_locked::<tuple_0, tuple_0, function_2<*const i8>>(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_4(this: *mut Self) {
        Self::clear_default_actions_locked::<tuple_0, tuple_0, function_2<optional<EmbedderStackState>>>(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_5(this: *mut Self) {
        Self::clear_default_actions_locked::<tuple_0, tuple_0, function_2<optional<i32>>>(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_6(this: *mut Self) {
        Self::clear_default_actions_locked::<tuple_0, tuple_0, function_2<usize>>(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_7(this: *mut Self) {
        Self::clear_default_actions_locked::<TupleIsolateMatcherObject, TupleIsolateLocal<Local<Object>>, function_17>(
            this,
        )
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_8(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleIsolateMatcherSharedArrayBuffer,
            TupleIsolateLocal<Local<SharedArrayBuffer>>,
            function_18,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_9(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleMatcher<Matcher<*mut Isolate>>,
            tuple_1_2<*mut Isolate>,
            function_3<*mut Isolate, MaybeLocal<Object>>,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_10(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
            TupleIsolateU32,
            function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_11(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleMatcher<Matcher<*mut Node>>,
            tuple_1_2<*mut Node>,
            function_3<*mut Node, Reduction>,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_12(this: *mut Self) {
        Self::clear_default_actions_locked::<tuple_0, tuple_0, function_6>(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_13(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleMatcher<Matcher<EmbedderStackState>>,
            TupleEmbedderStackState,
            function<*const __policy_storage, i32>,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_14(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleMatcher<Matcher<GCConfig>>,
            TupleGCConfig,
            function<*const __policy_storage, *mut GCConfig>,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_15(this: *mut Self) {
        Self::clear_default_actions_locked::<TupleMatcher<Matcher<f64>>, TupleF64, function<*const __policy_storage, f64>>(
            this,
        )
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_16(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleIdleTask,
            TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
            function_29,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_17(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleTaskMatcherSourceLocation,
            TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
            function_30,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_18(this: *mut Self) {
        Self::clear_default_actions_locked::<TupleTaskMatcherF64, TupleTask, function_31>(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_19(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleMatcher<Matcher<usize>>,
            tuple_1_4,
            function<*const __policy_storage, usize>,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_20(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleMatcher<Matcher<*mut Node>>,
            tuple_1_2<*mut Node>,
            function<*const __policy_storage, *mut Node>,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_21(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
            tuple_2<*mut Node, *mut Node>,
            function_5<*const __policy_storage, *mut Node, *mut Node>,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_22(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleNodeMatcherU32,
            tuple<*mut Node, *mut Node, u32>,
            function_7<*mut Node, *mut Node, u32>,
        >(this)
    }

    pub unsafe fn clear_default_actions_locked_by_pointer_23(this: *mut Self) {
        Self::clear_default_actions_locked::<
            TupleNodeMatcherNode,
            tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
            function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
        >(this)
    }

    /// Returns the result of invoking this mock function with the given
    /// arguments.  This function can be safely called from multiple
    /// threads concurrently.
    #[inline]
    pub unsafe fn invoke_fn(this: *mut Self) { Self::invoke_with_tuple_5(this, &mut rt::zeroed!(tuple_0)); }

    #[inline]
    pub unsafe fn invoke_fn_source_location(
        this: *mut Self,
        mut args: unique_ptr<Task, default_delete<Task>>,
        mut args_2: f64,
        args_3: *const SourceLocation,
    ) {
        let _args = rt::guard(&raw mut args);
        Self::invoke_with_task_2(
            this,
            &mut rt::scoped(TupleTask::with_3_u_f64(&raw mut args, &raw mut args_2, args_3)).0,
        );
    }

    #[inline]
    pub unsafe fn invoke_fn_node(this: *mut Self, args: *mut Node, args_2: *mut Node) {
        Self::invoke_with_node_3(this, &mut tuple_2::<*mut Node, *mut Node>::new_0(args, args_2));
    }

    #[inline]
    pub unsafe fn invoke_fn_u32(this: *mut Self, args: *mut Node, args_2: *mut Node, args_3: u32) {
        Self::invoke_with_node_4(this, &mut tuple::<*mut Node, *mut Node, u32>::with_3_u(args, args_2, args_3));
    }

    #[inline]
    pub unsafe fn invoke_fn_node_2(
        this: *mut Self,
        args: *mut Node,
        args_2: *mut Node,
        args_3: *mut Node,
        args_4: *mut Node,
    ) {
        Self::invoke_with_node_5(
            this,
            &mut tuple_4::<*mut Node, *mut Node, *mut Node, *mut Node>::with_4_u(args, args_2, args_3, args_4),
        );
    }

    #[inline]
    pub unsafe fn with_fn(
        ret: *mut MockSpec<TupleNodeMatcherNode>,
        this: *mut Self,
        m: *mut Matcher<*mut Node>,
        m_2: *mut Matcher<*mut Node>,
        m_3: *mut Matcher<*mut Node>,
        m_4: *mut Matcher<*mut Node>,
    ) {
        *ret = {
            rt::temp!(t, TupleNodeMatcherNode);
            make_tuple_node_matcher(t.p(), m, m_2, m_3, m_4);
            MockSpec::<TupleNodeMatcherNode>::new(this, t.live())
        };
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call_void::<Isolate, bool>(this, untyped_args, os)
    }

    /// Writes a message that the call is uninteresting (i.e. neither
    /// explicitly expected nor explicitly unexpected) to the given
    /// ostream.
    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_fn(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const TupleFnFunctionRef;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<
            TupleFnFunctionRef,
            TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>,
            function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple_2::<TupleFnFunctionRef, FunctionRef<unsafe fn(usize) -> bool>>(args, os);
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_2(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call::<*const i8>(this, untyped_args, os)
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_3(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call::<optional<EmbedderStackState>>(this, untyped_args, os)
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_4(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call::<optional<i32>>(this, untyped_args, os)
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_5(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call::<usize>(this, untyped_args, os)
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_6(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call_void_3::<Object, bool>(this, untyped_args, os)
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_7(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call_void_3::<SharedArrayBuffer, u32>(this, untyped_args, os)
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_8(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call_void::<Isolate, MaybeLocal<Object>>(this, untyped_args, os)
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_fn_2(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const TupleIsolateU32;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<
            TupleIsolateU32,
            TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
            function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_isolate(args, os);
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_9(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call_void::<Node, Reduction>(this, untyped_args, os)
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_fn_3(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_0;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<tuple_0, tuple_0, function_6>(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple(args, os);
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_10(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call_void_4::<TupleEmbedderStackState, EmbedderStackState, i32>(
            this,
            untyped_args,
            os,
        )
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_11(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call_void_4::<TupleGCConfig, GCConfig, *mut GCConfig>(
            this,
            untyped_args,
            os,
        )
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_fn_4(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const TupleF64;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<TupleF64, TupleMatcher<Matcher<f64>>, function<*const __policy_storage, f64>>(
            this, args, os,
        );
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_f64(args, os);
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_12(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call_void_5::<IdleTask>(this, untyped_args, os)
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_13(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call_void_5::<Task>(this, untyped_args, os)
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_14(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call_void_2::<TupleTask, TupleTaskMatcherF64, function_31, 3>(
            this,
            untyped_args,
            os,
        )
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_15(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call_void_2::<
            tuple_1_4,
            TupleMatcher<Matcher<usize>>,
            function<*const __policy_storage, usize>,
            1,
        >(this, untyped_args, os)
    }

    pub unsafe fn untyped_describe_uninteresting_call_by_pointer_16(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        Self::untyped_describe_uninteresting_call_void_2::<
            tuple_1_2<*mut Node>,
            TupleMatcher<Matcher<*mut Node>>,
            function<*const __policy_storage, *mut Node>,
            1,
        >(this, untyped_args, os)
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_fn_5(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_2<*mut Node, *mut Node>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<
            tuple_2<*mut Node, *mut Node>,
            TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
            function_5<*const __policy_storage, *mut Node, *mut Node>,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_node_3(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_fn_6(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple<*mut Node, *mut Node, u32>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<
            tuple<*mut Node, *mut Node, u32>,
            TupleNodeMatcherU32,
            function_7<*mut Node, *mut Node, u32>,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_node(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_fn_7(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<
            tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
            TupleNodeMatcherNode,
            function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_node_2(args, os);
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation::<
            tuple_1_2<*mut Isolate>,
            TupleMatcher<Matcher<*mut Isolate>>,
            function_3<*mut Isolate>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_2(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation::<
            TupleFnFunctionRef,
            TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>,
            function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_3(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation::<tuple_0, tuple_0, function_2<*const i8>>(
            this,
            untyped_args,
            untyped_action,
            is_excessive,
            what,
            why,
        )
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_4(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation::<tuple_0, tuple_0, function_2<optional<EmbedderStackState>>>(
            this,
            untyped_args,
            untyped_action,
            is_excessive,
            what,
            why,
        )
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_5(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation::<tuple_0, tuple_0, function_2<optional<i32>>>(
            this,
            untyped_args,
            untyped_action,
            is_excessive,
            what,
            why,
        )
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_6(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation::<tuple_0, tuple_0, function_2<usize>>(
            this,
            untyped_args,
            untyped_action,
            is_excessive,
            what,
            why,
        )
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_7(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation::<
            TupleIsolateLocal<Local<Object>>,
            TupleIsolateMatcherObject,
            function_17,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_8(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation::<
            TupleIsolateLocal<Local<SharedArrayBuffer>>,
            TupleIsolateMatcherSharedArrayBuffer,
            function_18,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_9(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation::<
            tuple_1_2<*mut Isolate>,
            TupleMatcher<Matcher<*mut Isolate>>,
            function_3<*mut Isolate, MaybeLocal<Object>>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_10(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation::<
            TupleIsolateU32,
            TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
            function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_11(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation::<
            tuple_1_2<*mut Node>,
            TupleMatcher<Matcher<*mut Node>>,
            function_3<*mut Node, Reduction>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_12(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation_2::<tuple_0, tuple_0, function_6>(
            this,
            untyped_args,
            untyped_action,
            is_excessive,
            what,
            why,
        )
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_13(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation_3::<
            TupleEmbedderStackState,
            TupleMatcher<Matcher<EmbedderStackState>>,
            function<*const __policy_storage, i32>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_14(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation_3::<
            TupleGCConfig,
            TupleMatcher<Matcher<GCConfig>>,
            function<*const __policy_storage, *mut GCConfig>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_15(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation_2::<
            TupleF64,
            TupleMatcher<Matcher<f64>>,
            function<*const __policy_storage, f64>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_16(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation_3::<
            TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
            TupleIdleTask,
            function_29,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_17(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation_3::<
            TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
            TupleTaskMatcherSourceLocation,
            function_30,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_18(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation_3::<TupleTask, TupleTaskMatcherF64, function_31>(
            this,
            untyped_args,
            untyped_action,
            is_excessive,
            what,
            why,
        )
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_19(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation_3::<
            tuple_1_4,
            TupleMatcher<Matcher<usize>>,
            function<*const __policy_storage, usize>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_20(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation_2::<
            tuple_1_2<*mut Node>,
            TupleMatcher<Matcher<*mut Node>>,
            function<*const __policy_storage, *mut Node>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_21(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation_2::<
            tuple_2<*mut Node, *mut Node>,
            TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
            function_5<*const __policy_storage, *mut Node, *mut Node>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_22(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation_2::<
            tuple<*mut Node, *mut Node, u32>,
            TupleNodeMatcherU32,
            function_7<*mut Node, *mut Node, u32>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    pub unsafe fn untyped_find_matching_expectation_by_pointer_23(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase {
        Self::untyped_find_matching_expectation_2::<
            tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
            TupleNodeMatcherNode,
            function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
        >(this, untyped_args, untyped_action, is_excessive, what, why)
    }

    /// Prints the given function arguments to the ostream.
    #[inline]
    pub unsafe fn untyped_print_args(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple_1_2<*mut Isolate>;
        gtest_printers::universal_print_tuple::<tuple_1_2<*mut Isolate>, 1, (), ()>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_2(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const TupleFnFunctionRef;
        universal_print_tuple_2::<TupleFnFunctionRef, FunctionRef<unsafe fn(usize) -> bool>>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_3(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple_0;
        universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_4(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple_0;
        universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_5(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple_0;
        universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_6(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple_0;
        universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_7(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const TupleIsolateLocal<Local<Object>>;
        gtest_printers::universal_print_isolate::<Object>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_8(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const TupleIsolateLocal<Local<SharedArrayBuffer>>;
        gtest_printers::universal_print_isolate::<SharedArrayBuffer>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_9(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple_1_2<*mut Isolate>;
        gtest_printers::universal_print_tuple::<tuple_1_2<*mut Isolate>, 1, (), ()>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_10(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const TupleIsolateU32;
        universal_print_isolate(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_11(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple_1_2<*mut Node>;
        gtest_printers::universal_print_tuple::<tuple_1_2<*mut Node>, 1, (), ()>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_12(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple_0;
        universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_13(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const TupleEmbedderStackState;
        universal_print_tuple_2::<TupleEmbedderStackState, EmbedderStackState>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_14(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const TupleGCConfig;
        universal_print_tuple_2::<TupleGCConfig, GCConfig>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_15(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const TupleF64;
        universal_print_f64(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_16(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>;
        universal_print_unique_ptr::<IdleTask>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_17(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>;
        universal_print_unique_ptr::<Task>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_18(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const TupleTask;
        gtest_printers::universal_print_tuple::<TupleTask, 3, (), ()>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_19(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple_1_4;
        gtest_printers::universal_print_tuple::<tuple_1_4, 1, (), ()>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_20(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple_1_2<*mut Node>;
        gtest_printers::universal_print_tuple::<tuple_1_2<*mut Node>, 1, (), ()>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_21(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple_2<*mut Node, *mut Node>;
        universal_print_node_3(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_22(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple<*mut Node, *mut Node, u32>;
        universal_print_node(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_23(this: *const Self, untyped_args: *const rt::c_void, os: *mut ostream) {
        let args = untyped_args as *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>;
        universal_print_node_2(args, os);
    }

    /// Perform the supplied action, printing the result to os.
    #[inline]
    pub unsafe fn perform_action_and_print_result_str(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_0,
        call_description: *const string,
        os: *mut ostream,
    ) -> *const i8 {
        let result = Self::perform_action_tuple::<
            tuple_0,
            *const i8,
            tuple_0,
            function_2<*const i8>,
            BuiltInDefaultValuePtr,
        >(this, untyped_action, args, call_description);
        print_as_action_result_str(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn perform_action_and_print_result_embedder_stack_state(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_0,
        call_description: *const string,
        os: *mut ostream,
    ) -> optional<EmbedderStackState> {
        let result = Self::perform_action_tuple::<
            tuple_0,
            optional<EmbedderStackState>,
            tuple_0,
            function_2<optional<EmbedderStackState>>,
            BuiltInDefaultValue<optional<EmbedderStackState>>,
        >(this, untyped_action, args, call_description);
        print_as_action_result_embedder_stack_state(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn perform_action_and_print_result_i32(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_0,
        call_description: *const string,
        os: *mut ostream,
    ) -> optional<i32> {
        let result = Self::perform_action_tuple::<
            tuple_0,
            optional<i32>,
            tuple_0,
            function_2<optional<i32>>,
            BuiltInDefaultValue<optional<i32>>,
        >(this, untyped_action, args, call_description);
        print_as_action_result_i32(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn perform_action_and_print_result_usize(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_0,
        call_description: *const string,
        os: *mut ostream,
    ) -> usize {
        let result = Self::perform_action_tuple::<tuple_0, usize, tuple_0, function_2<usize>, BuiltInDefaultValueUsize>(
            this,
            untyped_action,
            args,
            call_description,
        );
        print_as_action_result_usize(&raw const result, os);
        result
    }

    /// Returns the result of invoking this mock function with the given
    /// arguments. This function can be safely called from multiple
    /// threads concurrently.
    /// Calculates the result of invoking this mock function with the given
    /// arguments, prints it, and returns it.
    pub unsafe fn invoke_with_isolate(this: *mut Self, args: *mut tuple_1_2<*mut Isolate>) -> bool {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple_1_2<*mut Isolate>,
                        bool,
                        TupleMatcher<Matcher<*mut Isolate>>,
                        function_3<*mut Isolate>,
                        BuiltInDefaultValueBool,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_void::<Isolate, bool>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_bool::<tuple_1_2<*mut Isolate>, *mut Isolate, Isolate>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation::<
            tuple_1_2<*mut Isolate>,
            TupleMatcher<Matcher<*mut Isolate>>,
            function_3<*mut Isolate>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return Self::perform_action_tuple::<
                tuple_1_2<*mut Isolate>,
                bool,
                TupleMatcher<Matcher<*mut Isolate>>,
                function_3<*mut Isolate>,
                BuiltInDefaultValueBool,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_bool::<tuple_1_2<*mut Isolate>, *mut Isolate, Isolate>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn invoke_with_fn(this: *mut Self, args: *mut TupleFnFunctionRef) -> bool {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        TupleFnFunctionRef,
                        bool,
                        TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>,
                        function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>,
                        BuiltInDefaultValueBool,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_fn(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_bool::<
                    TupleFnFunctionRef,
                    FunctionRef<unsafe fn(usize) -> bool>,
                    FunctionRef<unsafe fn(usize) -> bool>,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation::<
            TupleFnFunctionRef,
            TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>,
            function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return Self::perform_action_tuple::<
                TupleFnFunctionRef,
                bool,
                TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>,
                function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>,
                BuiltInDefaultValueBool,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_2(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_bool::<
                TupleFnFunctionRef,
                FunctionRef<unsafe fn(usize) -> bool>,
                FunctionRef<unsafe fn(usize) -> bool>,
            >(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn invoke_with_tuple(this: *mut Self, args: *mut tuple_0) -> *const i8 {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple_0,
                        *const i8,
                        tuple_0,
                        function_2<*const i8>,
                        BuiltInDefaultValuePtr,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call::<*const i8>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_str(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation::<tuple_0, tuple_0, function_2<*const i8>>(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return Self::perform_action_tuple::<
                tuple_0,
                *const i8,
                tuple_0,
                function_2<*const i8>,
                BuiltInDefaultValuePtr,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_3(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_str(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn invoke_with_tuple_2(this: *mut Self, args: *mut tuple_0) -> optional<EmbedderStackState> {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple_0,
                        optional<EmbedderStackState>,
                        tuple_0,
                        function_2<optional<EmbedderStackState>>,
                        BuiltInDefaultValue<optional<EmbedderStackState>>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call::<optional<EmbedderStackState>>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_embedder_stack_state(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::untyped_find_matching_expectation::<tuple_0, tuple_0, function_2<optional<EmbedderStackState>>>(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return Self::perform_action_tuple::<
                tuple_0,
                optional<EmbedderStackState>,
                tuple_0,
                function_2<optional<EmbedderStackState>>,
                BuiltInDefaultValue<optional<EmbedderStackState>>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_4(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_embedder_stack_state(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn invoke_with_tuple_3(this: *mut Self, args: *mut tuple_0) -> optional<i32> {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple_0,
                        optional<i32>,
                        tuple_0,
                        function_2<optional<i32>>,
                        BuiltInDefaultValue<optional<i32>>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call::<optional<i32>>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_i32(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation::<tuple_0, tuple_0, function_2<optional<i32>>>(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return Self::perform_action_tuple::<
                tuple_0,
                optional<i32>,
                tuple_0,
                function_2<optional<i32>>,
                BuiltInDefaultValue<optional<i32>>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_5(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_i32(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn invoke_with_tuple_4(this: *mut Self, args: *mut tuple_0) -> usize {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<tuple_0, usize, tuple_0, function_2<usize>, BuiltInDefaultValueUsize>(
                        this,
                        args,
                        t_2.live(),
                    )
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call::<usize>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_usize(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation::<tuple_0, tuple_0, function_2<usize>>(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return Self::perform_action_tuple::<tuple_0, usize, tuple_0, function_2<usize>, BuiltInDefaultValueUsize>(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_6(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_usize(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn invoke_with_isolate_2(this: *mut Self, args: *mut TupleIsolateLocal<Local<Object>>) -> Maybe<bool> {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        TupleIsolateLocal<Local<Object>>,
                        Maybe<bool>,
                        TupleIsolateMatcherObject,
                        function_17,
                        BuiltInDefaultValue<Maybe<bool>>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_void_3::<Object, bool>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t, string);
                Self::perform_action_and_print_result::<
                    TupleIsolateLocal<Local<Object>>,
                    Maybe<bool>,
                    TupleIsolateMatcherObject,
                    function_17,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation::<
            TupleIsolateLocal<Local<Object>>,
            TupleIsolateMatcherObject,
            function_17,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return Self::perform_action_tuple::<
                TupleIsolateLocal<Local<Object>>,
                Maybe<bool>,
                TupleIsolateMatcherObject,
                function_17,
                BuiltInDefaultValue<Maybe<bool>>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_7(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result::<
                TupleIsolateLocal<Local<Object>>,
                Maybe<bool>,
                TupleIsolateMatcherObject,
                function_17,
            >(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn invoke_with_isolate_3(
        this: *mut Self,
        args: *mut TupleIsolateLocal<Local<SharedArrayBuffer>>,
    ) -> Maybe<u32> {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        TupleIsolateLocal<Local<SharedArrayBuffer>>,
                        Maybe<u32>,
                        TupleIsolateMatcherSharedArrayBuffer,
                        function_18,
                        BuiltInDefaultValue<Maybe<u32>>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_void_3::<SharedArrayBuffer, u32>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t, string);
                Self::perform_action_and_print_result::<
                    TupleIsolateLocal<Local<SharedArrayBuffer>>,
                    Maybe<u32>,
                    TupleIsolateMatcherSharedArrayBuffer,
                    function_18,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation::<
            TupleIsolateLocal<Local<SharedArrayBuffer>>,
            TupleIsolateMatcherSharedArrayBuffer,
            function_18,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return Self::perform_action_tuple::<
                TupleIsolateLocal<Local<SharedArrayBuffer>>,
                Maybe<u32>,
                TupleIsolateMatcherSharedArrayBuffer,
                function_18,
                BuiltInDefaultValue<Maybe<u32>>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_8(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result::<
                TupleIsolateLocal<Local<SharedArrayBuffer>>,
                Maybe<u32>,
                TupleIsolateMatcherSharedArrayBuffer,
                function_18,
            >(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn invoke_with_isolate_4(this: *mut Self, args: *mut tuple_1_2<*mut Isolate>) -> MaybeLocal<Object> {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple_1_2<*mut Isolate>,
                        MaybeLocal<Object>,
                        TupleMatcher<Matcher<*mut Isolate>>,
                        function_3<*mut Isolate, MaybeLocal<Object>>,
                        BuiltInDefaultValue<MaybeLocal<Object>>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_void::<Isolate, MaybeLocal<Object>>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t, string);
                Self::perform_action_and_print_result::<
                    tuple_1_2<*mut Isolate>,
                    MaybeLocal<Object>,
                    TupleMatcher<Matcher<*mut Isolate>>,
                    function_3<*mut Isolate, MaybeLocal<Object>>,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation::<
            tuple_1_2<*mut Isolate>,
            TupleMatcher<Matcher<*mut Isolate>>,
            function_3<*mut Isolate, MaybeLocal<Object>>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return Self::perform_action_tuple::<
                tuple_1_2<*mut Isolate>,
                MaybeLocal<Object>,
                TupleMatcher<Matcher<*mut Isolate>>,
                function_3<*mut Isolate, MaybeLocal<Object>>,
                BuiltInDefaultValue<MaybeLocal<Object>>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_9(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result::<
                tuple_1_2<*mut Isolate>,
                MaybeLocal<Object>,
                TupleMatcher<Matcher<*mut Isolate>>,
                function_3<*mut Isolate, MaybeLocal<Object>>,
            >(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn invoke_with_isolate_5(this: *mut Self, args: *mut TupleIsolateU32) -> MaybeLocal<SharedArrayBuffer> {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        TupleIsolateU32,
                        MaybeLocal<SharedArrayBuffer>,
                        TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
                        function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
                        BuiltInDefaultValue<MaybeLocal<SharedArrayBuffer>>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_fn_2(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t, string);
                Self::perform_action_and_print_result::<
                    TupleIsolateU32,
                    MaybeLocal<SharedArrayBuffer>,
                    TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
                    function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation::<
            TupleIsolateU32,
            TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
            function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return Self::perform_action_tuple::<
                TupleIsolateU32,
                MaybeLocal<SharedArrayBuffer>,
                TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
                function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
                BuiltInDefaultValue<MaybeLocal<SharedArrayBuffer>>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_10(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result::<
                TupleIsolateU32,
                MaybeLocal<SharedArrayBuffer>,
                TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
                function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
            >(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn invoke_with_node(this: *mut Self, args: *mut tuple_1_2<*mut Node>) -> Reduction {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                return {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple_1_2<*mut Node>,
                        Reduction,
                        TupleMatcher<Matcher<*mut Node>>,
                        function_3<*mut Node, Reduction>,
                        BuiltInDefaultValue<Reduction>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_void::<Node, Reduction>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            return {
                rt::temp!(t, string);
                Self::perform_action_and_print_result::<
                    tuple_1_2<*mut Node>,
                    Reduction,
                    TupleMatcher<Matcher<*mut Node>>,
                    function_3<*mut Node, Reduction>,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation::<
            tuple_1_2<*mut Node>,
            TupleMatcher<Matcher<*mut Node>>,
            function_3<*mut Node, Reduction>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return Self::perform_action_tuple::<
                tuple_1_2<*mut Node>,
                Reduction,
                TupleMatcher<Matcher<*mut Node>>,
                function_3<*mut Node, Reduction>,
                BuiltInDefaultValue<Reduction>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_11(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result::<
                tuple_1_2<*mut Node>,
                Reduction,
                TupleMatcher<Matcher<*mut Node>>,
                function_3<*mut Node, Reduction>,
            >(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            )
        }
    }

    pub unsafe fn invoke_with_tuple_5(this: *mut Self, args: *mut tuple_0) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple::<tuple_0, tuple_0, function_6>(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_fn_3(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_void::<tuple_0>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_2::<tuple_0, tuple_0, function_6>(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            Self::perform_action::<tuple_0, tuple_0, function_6>(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_12(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_void::<tuple_0>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn invoke_with_embedder_stack_state(this: *mut Self, args: *mut TupleEmbedderStackState) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple::<
                        TupleEmbedderStackState,
                        TupleMatcher<Matcher<EmbedderStackState>>,
                        function<*const __policy_storage, i32>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_void_4::<TupleEmbedderStackState, EmbedderStackState, i32>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_void::<TupleEmbedderStackState>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_3::<
            TupleEmbedderStackState,
            TupleMatcher<Matcher<EmbedderStackState>>,
            function<*const __policy_storage, i32>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            Self::perform_action::<
                TupleEmbedderStackState,
                TupleMatcher<Matcher<EmbedderStackState>>,
                function<*const __policy_storage, i32>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_13(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_void::<TupleEmbedderStackState>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn invoke_with_gc_config(this: *mut Self, args: *mut TupleGCConfig) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple::<
                        TupleGCConfig,
                        TupleMatcher<Matcher<GCConfig>>,
                        function<*const __policy_storage, *mut GCConfig>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_void_4::<TupleGCConfig, GCConfig, *mut GCConfig>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_void::<TupleGCConfig>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_3::<
            TupleGCConfig,
            TupleMatcher<Matcher<GCConfig>>,
            function<*const __policy_storage, *mut GCConfig>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            Self::perform_action::<
                TupleGCConfig,
                TupleMatcher<Matcher<GCConfig>>,
                function<*const __policy_storage, *mut GCConfig>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_14(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_void::<TupleGCConfig>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn invoke_with_f64(this: *mut Self, args: *mut TupleF64) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple::<
                        TupleF64,
                        TupleMatcher<Matcher<f64>>,
                        function<*const __policy_storage, f64>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_fn_4(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_void::<TupleF64>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_2::<
            TupleF64,
            TupleMatcher<Matcher<f64>>,
            function<*const __policy_storage, f64>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            Self::perform_action::<TupleF64, TupleMatcher<Matcher<f64>>, function<*const __policy_storage, f64>>(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_15(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_void::<TupleF64>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn invoke_with_idle_task(
        this: *mut Self,
        args: *mut TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
    ) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_unique_ptr::<
                        TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
                        TupleIdleTask,
                        function_29,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_void_5::<IdleTask>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_void::<
                    TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_3::<
            TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
            TupleIdleTask,
            function_29,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            Self::perform_action_unique_ptr::<
                TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
                TupleIdleTask,
                function_29,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_16(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_void::<TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn invoke_with_task(this: *mut Self, args: *mut TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_unique_ptr::<
                        TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
                        TupleTaskMatcherSourceLocation,
                        function_30,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_void_5::<Task>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_void::<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_3::<
            TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
            TupleTaskMatcherSourceLocation,
            function_30,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            Self::perform_action_unique_ptr::<
                TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
                TupleTaskMatcherSourceLocation,
                function_30,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_17(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_void::<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn invoke_with_task_2(this: *mut Self, args: *mut TupleTask) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_unique_ptr::<TupleTask, TupleTaskMatcherF64, function_31>(
                        this,
                        args,
                        t_2.live(),
                    );
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_void_2::<TupleTask, TupleTaskMatcherF64, function_31, 3>(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_void::<TupleTask>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation =
            Self::untyped_find_matching_expectation_3::<TupleTask, TupleTaskMatcherF64, function_31>(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            Self::perform_action_unique_ptr::<TupleTask, TupleTaskMatcherF64, function_31>(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_18(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_void::<TupleTask>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn invoke_with_usize(this: *mut Self, args: *mut tuple_1_4) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple::<
                        tuple_1_4,
                        TupleMatcher<Matcher<usize>>,
                        function<*const __policy_storage, usize>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_void_2::<
                tuple_1_4,
                TupleMatcher<Matcher<usize>>,
                function<*const __policy_storage, usize>,
                1,
            >(
                this, args as *const rt::c_void, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_void::<tuple_1_4>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_3::<
            tuple_1_4,
            TupleMatcher<Matcher<usize>>,
            function<*const __policy_storage, usize>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            Self::perform_action::<tuple_1_4, TupleMatcher<Matcher<usize>>, function<*const __policy_storage, usize>>(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_19(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_void::<tuple_1_4>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn invoke_with_node_2(this: *mut Self, args: *mut tuple_1_2<*mut Node>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple::<
                        tuple_1_2<*mut Node>,
                        TupleMatcher<Matcher<*mut Node>>,
                        function<*const __policy_storage, *mut Node>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_void_2::<
                tuple_1_2<*mut Node>,
                TupleMatcher<Matcher<*mut Node>>,
                function<*const __policy_storage, *mut Node>,
                1,
            >(
                this, args as *const rt::c_void, (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_void::<tuple_1_2<*mut Node>>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_2::<
            tuple_1_2<*mut Node>,
            TupleMatcher<Matcher<*mut Node>>,
            function<*const __policy_storage, *mut Node>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            Self::perform_action::<
                tuple_1_2<*mut Node>,
                TupleMatcher<Matcher<*mut Node>>,
                function<*const __policy_storage, *mut Node>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_20(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_void::<tuple_1_2<*mut Node>>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn invoke_with_node_3(this: *mut Self, args: *mut tuple_2<*mut Node, *mut Node>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple::<
                        tuple_2<*mut Node, *mut Node>,
                        TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
                        function_5<*const __policy_storage, *mut Node, *mut Node>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_fn_5(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_void::<tuple_2<*mut Node, *mut Node>>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_2::<
            tuple_2<*mut Node, *mut Node>,
            TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
            function_5<*const __policy_storage, *mut Node, *mut Node>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            Self::perform_action::<
                tuple_2<*mut Node, *mut Node>,
                TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
                function_5<*const __policy_storage, *mut Node, *mut Node>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_21(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_void::<tuple_2<*mut Node, *mut Node>>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn invoke_with_node_4(this: *mut Self, args: *mut tuple<*mut Node, *mut Node, u32>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple::<
                        tuple<*mut Node, *mut Node, u32>,
                        TupleNodeMatcherU32,
                        function_7<*mut Node, *mut Node, u32>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_fn_6(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_void::<tuple<*mut Node, *mut Node, u32>>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_2::<
            tuple<*mut Node, *mut Node, u32>,
            TupleNodeMatcherU32,
            function_7<*mut Node, *mut Node, u32>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            Self::perform_action::<
                tuple<*mut Node, *mut Node, u32>,
                TupleNodeMatcherU32,
                function_7<*mut Node, *mut Node, u32>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_22(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_void::<tuple<*mut Node, *mut Node, u32>>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }

    pub unsafe fn invoke_with_node_5(this: *mut Self, args: *mut tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBase::size(&raw const (*this).base.untyped_expectations) == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(UntypedFunctionMockerBase::mock_object(
                this as *const UntypedFunctionMockerBase,
            ));
            // True if and only if we need to print this call's arguments and return
            // value.  This definition must be kept in sync with
            // the behavior of report_uninteresting_call().
            // If the user allows this uninteresting call, we print it
            // only when they want informational messages.
            // If the user wants this to be a warning, we print
            // it only when they want to see warnings.
            // Otherwise, the user wants this to be an error, and we
            // should always print detailed information in the error.
            let need_to_report_uninteresting_call: bool = if matches!(reaction, CallReaction::Allow) {
                log_is_visible(LogSeverity::Info)
            } else if matches!(reaction, CallReaction::Warn) {
                log_is_visible(LogSeverity::Warning)
            } else {
                true
            };
            if !need_to_report_uninteresting_call {
                // Perform the action without printing the call information.
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"Function call: ".as_ptr(), {
                        *t.p() = string::with_s(
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple::<
                        tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
                        TupleNodeMatcherNode,
                        function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            Self::untyped_describe_uninteresting_call_fn_7(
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
            let _report_uninteresting_call = rt::scoped(UninterestingCallCleanupHandler { reaction, ss });
            {
                rt::temp!(t, string);
                Self::perform_action_and_print_result_void::<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_2::<
            tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
            TupleNodeMatcherNode,
            function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
        >(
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
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            Self::perform_action::<
                tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
                TupleNodeMatcherNode,
                function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
            >(
                this,
                untyped_action,
                args,
                &rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_23(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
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
        let _handle_failures =
            rt::scoped(FailureCleanupHandler { ss, why, loc, untyped_expectation, found, is_excessive });
        {
            rt::temp!(t, string);
            Self::perform_action_and_print_result_void::<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>(
                this,
                untyped_action,
                args,
                {
                    stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
        }
    }
}

/// class FunctionMocker
pub static FUNCTION_MOCKER_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::destroy_by_pointer,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleMatcher<Matcher<*mut Isolate>>,
                tuple_1_2<*mut Isolate>,
                function_3<*mut Isolate>,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer,
        untyped_print_args: FunctionMocker::untyped_print_args,
    },
},));

pub static FUNCTION_MOCKER_2_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>,
                TupleFnFunctionRef,
                function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_2,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_fn,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_2,
        untyped_print_args: FunctionMocker::untyped_print_args_2,
    },
},));

pub static FUNCTION_MOCKER_3_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_2,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<tuple_0, tuple_0, function_2<*const i8>>(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_3,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_2,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_3,
        untyped_print_args: FunctionMocker::untyped_print_args_3,
    },
},));

pub static FUNCTION_MOCKER_4_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_3,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<tuple_0, tuple_0, function_2<optional<EmbedderStackState>>>(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_4,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_3,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_4,
        untyped_print_args: FunctionMocker::untyped_print_args_4,
    },
},));

pub static FUNCTION_MOCKER_5_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_4,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<tuple_0, tuple_0, function_2<optional<i32>>>(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_5,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_4,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_5,
        untyped_print_args: FunctionMocker::untyped_print_args_5,
    },
},));

pub static FUNCTION_MOCKER_6_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_5,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<tuple_0, tuple_0, function_2<usize>>(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_6,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_5,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_6,
        untyped_print_args: FunctionMocker::untyped_print_args_6,
    },
},));

pub static FUNCTION_MOCKER_7_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_6,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<TupleIsolateMatcherObject, TupleIsolateLocal<Local<Object>>, function_17>(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_7,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_6,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_7,
        untyped_print_args: FunctionMocker::untyped_print_args_7,
    },
},));

pub static FUNCTION_MOCKER_8_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_7,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleIsolateMatcherSharedArrayBuffer,
                TupleIsolateLocal<Local<SharedArrayBuffer>>,
                function_18,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_8,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_7,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_8,
        untyped_print_args: FunctionMocker::untyped_print_args_8,
    },
},));

pub static FUNCTION_MOCKER_9_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_8,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleMatcher<Matcher<*mut Isolate>>,
                tuple_1_2<*mut Isolate>,
                function_3<*mut Isolate, MaybeLocal<Object>>,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_9,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_8,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_9,
        untyped_print_args: FunctionMocker::untyped_print_args_9,
    },
},));

pub static FUNCTION_MOCKER_10_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_9,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
                TupleIsolateU32,
                function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_10,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_fn_2,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_10,
        untyped_print_args: FunctionMocker::untyped_print_args_10,
    },
},));

pub static FUNCTION_MOCKER_11_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_10,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleMatcher<Matcher<*mut Node>>,
                tuple_1_2<*mut Node>,
                function_3<*mut Node, Reduction>,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_11,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_9,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_11,
        untyped_print_args: FunctionMocker::untyped_print_args_11,
    },
},));

pub static FUNCTION_MOCKER_12_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_11,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<tuple_0, tuple_0, function_6>(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_12,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_fn_3,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_12,
        untyped_print_args: FunctionMocker::untyped_print_args_12,
    },
},));

pub static FUNCTION_MOCKER_13_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_12,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleMatcher<Matcher<EmbedderStackState>>,
                TupleEmbedderStackState,
                function<*const __policy_storage, i32>,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_13,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_10,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_13,
        untyped_print_args: FunctionMocker::untyped_print_args_13,
    },
},));

pub static FUNCTION_MOCKER_14_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_13,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleMatcher<Matcher<GCConfig>>,
                TupleGCConfig,
                function<*const __policy_storage, *mut GCConfig>,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_14,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_11,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_14,
        untyped_print_args: FunctionMocker::untyped_print_args_14,
    },
},));

pub static FUNCTION_MOCKER_15_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_14,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<TupleMatcher<Matcher<f64>>, TupleF64, function<*const __policy_storage, f64>>(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_15,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_fn_4,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_15,
        untyped_print_args: FunctionMocker::untyped_print_args_15,
    },
},));

pub static FUNCTION_MOCKER_16_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_15,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleIdleTask,
                TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
                function_29,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_16,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_12,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_16,
        untyped_print_args: FunctionMocker::untyped_print_args_16,
    },
},));

pub static FUNCTION_MOCKER_17_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_16,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleTaskMatcherSourceLocation,
                TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
                function_30,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_17,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_13,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_17,
        untyped_print_args: FunctionMocker::untyped_print_args_17,
    },
},));

pub static FUNCTION_MOCKER_18_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_17,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<TupleTaskMatcherF64, TupleTask, function_31>(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_18,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_14,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_18,
        untyped_print_args: FunctionMocker::untyped_print_args_18,
    },
},));

pub static FUNCTION_MOCKER_19_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_18,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<TupleMatcher<Matcher<usize>>, tuple_1_4, function<*const __policy_storage, usize>>(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_19,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_15,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_19,
        untyped_print_args: FunctionMocker::untyped_print_args_19,
    },
},));

pub static FUNCTION_MOCKER_20_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_19,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleMatcher<Matcher<*mut Node>>,
                tuple_1_2<*mut Node>,
                function<*const __policy_storage, *mut Node>,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_20,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_by_pointer_16,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_20,
        untyped_print_args: FunctionMocker::untyped_print_args_20,
    },
},));

pub static FUNCTION_MOCKER_21_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_20,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
                tuple_2<*mut Node, *mut Node>,
                function_5<*const __policy_storage, *mut Node, *mut Node>,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_21,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_fn_5,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_21,
        untyped_print_args: FunctionMocker::untyped_print_args_21,
    },
},));

pub static FUNCTION_MOCKER_22_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_21,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleNodeMatcherU32,
                tuple<*mut Node, *mut Node, u32>,
                function_7<*mut Node, *mut Node, u32>,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_22,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_fn_6,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_22,
        untyped_print_args: FunctionMocker::untyped_print_args_22,
    },
},));

pub static FUNCTION_MOCKER_23_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMockerVtable {
        destroy: FunctionMocker::dispose_22,
        delete: |p0| unsafe {
            FunctionMocker::destroy::<
                TupleNodeMatcherNode,
                tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
                function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
            >(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_by_pointer_23,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_fn_7,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_by_pointer_23,
        untyped_print_args: FunctionMocker::untyped_print_args_23,
    },
},));
