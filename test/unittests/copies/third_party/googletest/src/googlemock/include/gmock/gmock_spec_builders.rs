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

use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_platform::{IdleTask, Task};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{
    __policy_storage, function, function_17, function_18, function_2, function_29, function_3, function_30,
    function_31, function_4, function_5, function_6, function_7, function_9,
};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_ptr};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleIdleTask, TupleIsolateLocal, TupleIsolateMatcherObject, TupleIsolateMatcherSharedArrayBuffer, TupleMatcher,
    TupleMatcherMatcher, TupleNodeMatcherNode, TupleNodeMatcherU32, TupleTask, TupleTaskMatcherF64,
    TupleTaskMatcherSourceLocation, TupleUniquePtr, tuple, tuple_0, tuple_1, tuple_1_3, tuple_2, tuple_4,
};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32, make_tuple_node_matcher,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, Action_2, Action_3, do_default,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{TuplePrefix, TuplePrefix0, a};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    ActionAdaptor, Expectation, ExpectationBase, ExpectationBaseClause, FunctionMocker, FunctionMockerVtable, MockSpec,
    MockSpec_2, MockSpec_3, OnCallSpec_20, Sequence, TypedExpectation, TypedExpectationVtable,
    TypedExpectationVtable_10, TypedExpectationVtable_11, TypedExpectationVtable_12, TypedExpectationVtable_13,
    TypedExpectationVtable_14, TypedExpectationVtable_2, TypedExpectationVtable_3, TypedExpectationVtable_4,
    TypedExpectationVtable_5, TypedExpectationVtable_6, TypedExpectationVtable_7, TypedExpectationVtable_8,
    TypedExpectationVtable_9, TypedExpectation_10, TypedExpectation_12, TypedExpectation_13, TypedExpectation_15,
    TypedExpectation_16, TypedExpectation_17, TypedExpectation_18, TypedExpectation_2, TypedExpectation_20,
    TypedExpectation_6, TypedExpectation_7, TypedExpectation_8, TypedExpectation_9, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinter, UniversalPrinterOptional,
};
use rt::{Place as _, Ptr, Text as _};

impl OnCallSpec_20 {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
    }
}

impl ActionAdaptor<function_3<usize>> {
    #[inline]
    pub unsafe fn call(self) -> usize { self.once_action.deref().call() }
}

impl ActionAdaptor<function_6> {
    #[inline]
    pub unsafe fn call(self) { self.once_action.deref().call(); }
}

impl TypedExpectation_2 {
    #[inline]
    pub unsafe fn construct_isolate(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleMatcher<Matcher<Ptr<Isolate>>>>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleMatcher::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function_2<*mut Isolate>>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation<tuple_0, tuple_0, function_3<usize>> {
    #[inline]
    pub unsafe fn construct_tuple(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<tuple_0>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_2_VTABLE));
        self.m().owner = owner;
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_2_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        self.check_action_count_if_not_done();
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function_3<usize>>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation_6 {
    #[inline]
    pub unsafe fn construct_isolate(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleIsolateMatcherObject>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_3_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleIsolateMatcherObject::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_3_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function_17>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation_7 {
    #[inline]
    pub unsafe fn construct_isolate(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleIsolateMatcherSharedArrayBuffer>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_4_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleIsolateMatcherSharedArrayBuffer::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_4_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function_18>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation_8 {
    #[inline]
    pub unsafe fn construct_isolate_2(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleMatcher<Matcher<Ptr<Isolate>>>>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_5_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleMatcher::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy_2(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_5_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function_2<*mut Isolate, MaybeLocal<Object>>>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation_9 {
    #[inline]
    pub unsafe fn construct_isolate(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_6_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleMatcherMatcher::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_6_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action_2>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation_10 {
    #[inline]
    pub unsafe fn construct_node(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleMatcher<Matcher<Ptr<Node>>>>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_7_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleMatcher::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_7_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function_2<*mut Node, Reduction>>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }

    /// Implements the .InSequence() clause.
    #[inline]
    pub unsafe fn in_sequence(&self, s: Ptr<Sequence>) -> Ptr<Self> {
        ExpectationBase::expect_spec_property(self, self.last_clause as i32 <= ExpectationBaseClause::InSequence as i32, Ptr::to(&mut rt::scoped(string::with_value(c".InSequence() cannot appear after .After(), .WillOnce(), .WillRepeatedly(), or .RetiresOnSaturation().".p(), rt::zeroed!(allocator<i8>))).0));
        self.m().last_clause = ExpectationBaseClause::InSequence;
        {
            rt::temp!(t, Expectation);
            s.add_expectation({
                self.get_handle(t.p());
                t.live()
            });
        }
        self.p()
    }

    #[inline]
    pub unsafe fn in_sequence_with_s2(&self, s1: Ptr<Sequence>, s2: Ptr<Sequence>) -> Ptr<Self> {
        self.in_sequence(s1).in_sequence(s2)
    }

    #[inline]
    pub unsafe fn in_sequence_with_s2_and_s3(
        &self,
        s1: Ptr<Sequence>,
        s2: Ptr<Sequence>,
        s3: Ptr<Sequence>,
    ) -> Ptr<Self> {
        self.in_sequence_with_s2(s1, s2).in_sequence(s3)
    }
}

impl TypedExpectation<tuple_0, tuple_0, function_6> {
    #[inline]
    pub unsafe fn construct_tuple(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<tuple_0>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_8_VTABLE));
        self.m().owner = owner;
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_8_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        self.check_action_count_if_not_done();
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function_6>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation_12 {
    #[inline]
    pub unsafe fn construct_gc_config(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleMatcher<Matcher<GCConfig>>>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_9_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleMatcher::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_9_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function<*const __policy_storage, *mut GCConfig>>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation_13 {
    #[inline]
    pub unsafe fn construct_f64(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleMatcher<Matcher<f64>>>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_10_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleMatcher::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_10_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function<*const __policy_storage, f64>>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation_15 {
    #[inline]
    pub unsafe fn construct_task(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleTaskMatcherSourceLocation>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_11_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleTaskMatcherSourceLocation::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_11_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function_30>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation_16 {
    #[inline]
    pub unsafe fn construct_usize(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleMatcher<Matcher<usize>>>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_12_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleMatcher::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_12_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function<*const __policy_storage, usize>>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation_17 {
    #[inline]
    pub unsafe fn construct_node(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleMatcher<Matcher<Ptr<Node>>>>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_13_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleMatcher::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_13_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function<*const __policy_storage, *mut Node>>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation_18 {
    #[inline]
    pub unsafe fn construct_node(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_14_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleMatcherMatcher::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_14_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action<function_5<*const __policy_storage, *mut Node, *mut Node>>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }
}

impl TypedExpectation_20 {
    #[inline]
    pub unsafe fn construct_node(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<TupleNodeMatcherNode>,
    ) {
        ExpectationBase::construct(self, a_file, a_line, a_source_text);
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_15_VTABLE));
        self.m().owner = owner;
        self.m().matchers = TupleNodeMatcherNode::new_copy(m);
        a(self.extra_matcher.p());
        do_default().to_action(self.repeated_action.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPED_EXPECTATION_15_VTABLE));
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(self);
        let it = __wrap_iter::from_ptr(self.untyped_actions.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_actions.end_mut()) {
            let p = (*it.deref()).cast::<Action_3>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        self.repeated_action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
        ExpectationBase::destroy(self);
    }
}

/// Implements an expectation for the given function type.
/// class TypedExpectation
pub static TYPED_EXPECTATION_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_2 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_2_VTABLE: rt::Const<(
    rt::VTable<TypedExpectationVtable<tuple_0, tuple_0, function_3<usize>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypedExpectationVtable::<tuple_0, tuple_0, function_3<usize>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
        get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
    },
},));

pub static TYPED_EXPECTATION_3_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_3>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_3 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_4_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_4>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_4 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_5_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_5>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_5 {
            destroy: |p0| unsafe { (*p0).destroy_2() },
            delete: |p0| unsafe {
                (*p0).destroy_2();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_6_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_6>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_6 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_7_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_7>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_7 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_8_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable<tuple_0, tuple_0, function_6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable::<tuple_0, tuple_0, function_6> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_9_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_8 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_10_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_9>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_9 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_11_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_10>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_10 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_12_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_11>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_11 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_13_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_12>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_12 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_14_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_13>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_13 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

pub static TYPED_EXPECTATION_15_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_14>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedExpectationVtable_14 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            maybe_describe_extra_matcher_to: |p0, p1| unsafe { (*p0).maybe_describe_extra_matcher_to(Ptr::new(p1)) },
            get_handle: |p0, p1| unsafe { (*p1).get_handle(Ptr::new(p0)) },
        },
    },));

impl MockSpec<TupleNodeMatcherNode> {
    #[inline]
    pub unsafe fn destroy(&self) { self.matchers.destroy(); }
}

/// class MockSpec
impl rt::Destroy for MockSpec<TupleMatcher<Matcher<Ptr<Isolate>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleMatcher<Matcher<Ptr<Isolate>>>>) {
        MockSpec::<TupleMatcher<Matcher<Ptr<Isolate>>>>::destroy(&*this)
    }
}

impl rt::Destroy for MockSpec<TupleIsolateMatcherObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleIsolateMatcherObject>) {
        MockSpec::<TupleIsolateMatcherObject>::destroy(&*this)
    }
}

impl rt::Destroy for MockSpec<TupleIsolateMatcherSharedArrayBuffer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleIsolateMatcherSharedArrayBuffer>) {
        MockSpec::<TupleIsolateMatcherSharedArrayBuffer>::destroy(&*this)
    }
}

impl rt::Destroy for MockSpec_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec_2) { MockSpec_2::destroy(&*this) }
}

impl rt::Destroy for MockSpec<TupleMatcher<Matcher<Ptr<Node>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>) {
        MockSpec::<TupleMatcher<Matcher<Ptr<Node>>>>::destroy(&*this)
    }
}

impl rt::Destroy for MockSpec<TupleMatcher<Matcher<GCConfig>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleMatcher<Matcher<GCConfig>>>) {
        MockSpec::<TupleMatcher<Matcher<GCConfig>>>::destroy(&*this)
    }
}

impl rt::Destroy for MockSpec<TupleMatcher<Matcher<f64>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleMatcher<Matcher<f64>>>) {
        MockSpec::<TupleMatcher<Matcher<f64>>>::destroy(&*this)
    }
}

impl rt::Destroy for MockSpec<TupleTaskMatcherSourceLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleTaskMatcherSourceLocation>) {
        MockSpec::<TupleTaskMatcherSourceLocation>::destroy(&*this)
    }
}

impl rt::Destroy for MockSpec<TupleMatcher<Matcher<usize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleMatcher<Matcher<usize>>>) {
        MockSpec::<TupleMatcher<Matcher<usize>>>::destroy(&*this)
    }
}

impl rt::Destroy for MockSpec_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec_3) { MockSpec_3::destroy(&*this) }
}

impl rt::Destroy for MockSpec<TupleNodeMatcherNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<TupleNodeMatcherNode>) { MockSpec::<TupleNodeMatcherNode>::destroy(&*this) }
}

/// Prints the held value as an action's result to os.
pub unsafe fn print_as_action_result_embedder_stack_state(
    result: Ptr<optional_2<EmbedderStackState>>,
    os: Ptr<ostream>,
) {
    print_str(os, c"\n          Returns: ".p());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinterOptional::<optional_2<EmbedderStackState>>::print(result, os);
}

pub unsafe fn print_as_action_result_i32(result: Ptr<optional_2<i32>>, os: Ptr<ostream>) {
    print_str(os, c"\n          Returns: ".p());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinterOptional::print_optional(result, os);
}

pub unsafe fn print_as_action_result_usize(result: Ptr<usize>, os: Ptr<ostream>) {
    print_str(os, c"\n          Returns: ".p());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinter::print_2(*result, os);
}

impl FunctionMocker {
    #[inline]
    pub unsafe fn construct(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_2(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_2_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_3(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_3_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_4(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_4_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_5(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_5_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_6(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_6_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_7(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_7_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_8(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_8_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_9(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_9_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_10(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_10_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_11(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_11_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_12(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_12_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_13(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_13_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_14(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_14_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_15(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_15_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_16(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_16_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_17(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_17_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_18(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_18_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_19(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_19_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_20(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_20_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_21(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_21_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_22(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_22_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_23(&self) {
        UntypedFunctionMockerBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_MOCKER_23_VTABLE));
    }

    /// Returns the result of invoking this mock function with the given
    /// arguments.  This function can be safely called from multiple
    /// threads concurrently.
    #[inline]
    pub unsafe fn invoke_fn(&self) {
        self.invoke_with::<tuple_0, tuple_0, function_6, _, _, _, _, _, _>(Ptr::to(&mut rt::zeroed!(tuple_0)));
    }

    #[inline]
    pub unsafe fn invoke_fn_source_location(
        &self,
        mut args: unique_ptr<Task, default_delete<Task>>,
        mut args_2: f64,
        args_3: Ptr<SourceLocation>,
    ) {
        let _args = rt::guard(args.p());
        self.invoke_with::<_, TupleTaskMatcherF64, function_31, (), (), (), 0, (), ()>(Ptr::to(
            &mut rt::scoped(TupleTask::with_3_values_0_f64(args.p(), args_2.p(), args_3)).0,
        ));
    }

    #[inline]
    pub unsafe fn invoke_fn_node(&self, args: Ptr<Node>, args_2: Ptr<Node>) {
        self.invoke_with::<_, TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>, function_5<*const __policy_storage, *mut Node, *mut Node>, (), (), (), 0, (), ()>(Ptr::to(&mut tuple_2::new_0(args, args_2)));
    }

    #[inline]
    pub unsafe fn invoke_fn_u32(&self, args: Ptr<Node>, args_2: Ptr<Node>, args_3: u32) {
        self.invoke_with::<_, TupleNodeMatcherU32, function_7<*mut Node, *mut Node, u32>, (), (), (), 0, (), ()>(
            Ptr::to(&mut tuple::with_3_values_0(args, args_2, args_3)),
        );
    }

    #[inline]
    pub unsafe fn invoke_fn_node_2(&self, args: Ptr<Node>, args_2: Ptr<Node>, args_3: Ptr<Node>, args_4: Ptr<Node>) {
        self.invoke_with::<_, TupleNodeMatcherNode, function_9<*mut Node, *mut Node, *mut Node, *mut Node>, (), (), (), 0, (), ()>(Ptr::to(&mut tuple_4::with_4_values_0(args, args_2, args_3, args_4)));
    }

    #[inline]
    pub unsafe fn with_fn(
        &self,
        ret: Ptr<MockSpec<TupleNodeMatcherNode>>,
        m: Ptr<Matcher<Ptr<Node>>>,
        m_2: Ptr<Matcher<Ptr<Node>>>,
        m_3: Ptr<Matcher<Ptr<Node>>>,
        m_4: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *ret.m() = {
            rt::object!(TupleNodeMatcherNode, t = make_tuple_node_matcher(m, m_2, m_3, m_4));
            MockSpec::new(self.p(), t)
        };
    }
}

/// class FunctionMocker
pub static FUNCTION_MOCKER_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>, function_2<*mut Isolate>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>, function_2<*mut Isolate>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleMatcher<Matcher<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>, function_2<*mut Isolate>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call_2::<tuple_1<Ptr<Isolate>>, TupleMatcher<Matcher<Ptr<Isolate>>>, function_2<*mut Isolate>, (), (), (), 0, ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation_2::<tuple_1<Ptr<Isolate>>, TupleMatcher<Matcher<Ptr<Isolate>>>, function_2<*mut Isolate>, (), (), (), 0, (), _>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<tuple_1<Ptr<Isolate>>>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

pub static FUNCTION_MOCKER_2_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, TupleFnFunctionRef, function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, TupleFnFunctionRef, function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, TupleFnFunctionRef, function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call_2::<TupleFnFunctionRef, TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>, (), (), (), 0, ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation_2::<TupleFnFunctionRef, TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>, (), (), (), 0, (), _>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<TupleFnFunctionRef>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

pub static FUNCTION_MOCKER_3_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe { (*p0).destroy::<tuple_0, tuple_0, function_3<*const i8>>() },
        delete: |p0| unsafe {
            (*p0).destroy::<tuple_0, tuple_0, function_3<*const i8>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<tuple_0, tuple_0, function_3<*const i8>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call_2::<tuple_0, tuple_0, function_3<*const i8>, _, _, _, _, _>(
                Ptr::new(p1),
                Ptr::new(p2),
            )
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0)
                .untyped_find_matching_expectation_2::<tuple_0, tuple_0, function_3<*const i8>, _, _, _, _, _, Ptr<i8>>(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                );
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe { (*p0).untyped_print_args::<tuple_0>(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static FUNCTION_MOCKER_4_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe { (*p0).destroy::<tuple_0, tuple_0, function_3<optional_2<EmbedderStackState>>>() },
        delete: |p0| unsafe {
            (*p0).destroy::<tuple_0, tuple_0, function_3<optional_2<EmbedderStackState>>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<tuple_0, tuple_0, function_3<optional_2<EmbedderStackState>>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call_2::<tuple_0, tuple_0, function_3<optional_2<EmbedderStackState>>, _, _, _, _, _>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation_2::<tuple_0, tuple_0, function_3<optional_2<EmbedderStackState>>, _, _, _, _, _, optional_2<EmbedderStackState>>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe { (*p0).untyped_print_args::<tuple_0>(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static FUNCTION_MOCKER_5_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe { (*p0).destroy::<tuple_0, tuple_0, function_3<optional_2<i32>>>() },
        delete: |p0| unsafe {
            (*p0).destroy::<tuple_0, tuple_0, function_3<optional_2<i32>>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<tuple_0, tuple_0, function_3<optional_2<i32>>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call_2::<tuple_0, tuple_0, function_3<optional_2<i32>>, _, _, _, _, _>(
                Ptr::new(p1),
                Ptr::new(p2),
            )
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation_2::<tuple_0, tuple_0, function_3<optional_2<i32>>, _, _, _, _, _, optional_2<i32>>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe { (*p0).untyped_print_args::<tuple_0>(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static FUNCTION_MOCKER_6_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe { (*p0).destroy::<tuple_0, tuple_0, function_3<usize>>() },
        delete: |p0| unsafe {
            (*p0).destroy::<tuple_0, tuple_0, function_3<usize>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<tuple_0, tuple_0, function_3<usize>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call_2::<tuple_0, tuple_0, function_3<usize>, _, _, _, _, _>(
                Ptr::new(p1),
                Ptr::new(p2),
            )
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0)
                .untyped_find_matching_expectation_2::<tuple_0, tuple_0, function_3<usize>, _, _, _, _, _, usize>(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                );
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe { (*p0).untyped_print_args::<tuple_0>(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static FUNCTION_MOCKER_7_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleIsolateMatcherObject, TupleIsolateLocal<Local<Object>>, function_17>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleIsolateMatcherObject, TupleIsolateLocal<Local<Object>>, function_17>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleIsolateMatcherObject, TupleIsolateLocal<Local<Object>>, function_17>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call_2::<TupleIsolateLocal<Local<Object>>, TupleIsolateMatcherObject, function_17, TuplePrefix<1>, Local<Object>, TuplePrefix0, 1, Ptr<Isolate>>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation_2::<TupleIsolateLocal<Local<Object>>, TupleIsolateMatcherObject, function_17, TuplePrefix<1>, Local<Object>, TuplePrefix0, 1, Ptr<Isolate>, _>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<TupleIsolateLocal<Local<Object>>>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

pub static FUNCTION_MOCKER_8_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleIsolateMatcherSharedArrayBuffer, TupleIsolateLocal<Local<SharedArrayBuffer>>, function_18>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleIsolateMatcherSharedArrayBuffer, TupleIsolateLocal<Local<SharedArrayBuffer>>, function_18>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleIsolateMatcherSharedArrayBuffer, TupleIsolateLocal<Local<SharedArrayBuffer>>, function_18>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call_2::<TupleIsolateLocal<Local<SharedArrayBuffer>>, TupleIsolateMatcherSharedArrayBuffer, function_18, TuplePrefix<1>, Local<SharedArrayBuffer>, TuplePrefix0, 1, Ptr<Isolate>>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation_2::<TupleIsolateLocal<Local<SharedArrayBuffer>>, TupleIsolateMatcherSharedArrayBuffer, function_18, TuplePrefix<1>, Local<SharedArrayBuffer>, TuplePrefix0, 1, Ptr<Isolate>, _>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<TupleIsolateLocal<Local<SharedArrayBuffer>>>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

pub static FUNCTION_MOCKER_9_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>, function_2<*mut Isolate, MaybeLocal<Object>>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>, function_2<*mut Isolate, MaybeLocal<Object>>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleMatcher<Matcher<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>, function_2<*mut Isolate, MaybeLocal<Object>>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call_2::<tuple_1<Ptr<Isolate>>, TupleMatcher<Matcher<Ptr<Isolate>>>, function_2<*mut Isolate, MaybeLocal<Object>>, (), (), (), 0, ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation_2::<tuple_1<Ptr<Isolate>>, TupleMatcher<Matcher<Ptr<Isolate>>>, function_2<*mut Isolate, MaybeLocal<Object>>, (), (), (), 0, (), _>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<tuple_1<Ptr<Isolate>>>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

pub static FUNCTION_MOCKER_10_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>, TupleIsolateU32, function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>, TupleIsolateU32, function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>, TupleIsolateU32, function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call_2::<TupleIsolateU32, TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>, function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>, TuplePrefix<1>, u32, TuplePrefix0, 1, Ptr<Isolate>>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation_2::<TupleIsolateU32, TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>, function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>, TuplePrefix<1>, u32, TuplePrefix0, 1, Ptr<Isolate>, _>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<TupleIsolateU32>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

pub static FUNCTION_MOCKER_11_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call_2::<tuple_1<Ptr<Node>>, TupleMatcher<Matcher<Ptr<Node>>>, function_2<*mut Node, Reduction>, (), (), (), 0, ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation_2::<tuple_1<Ptr<Node>>, TupleMatcher<Matcher<Ptr<Node>>>, function_2<*mut Node, Reduction>, (), (), (), 0, (), _>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<tuple_1<Ptr<Node>>>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

pub static FUNCTION_MOCKER_12_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe { (*p0).destroy::<tuple_0, tuple_0, function_6>() },
        delete: |p0| unsafe {
            (*p0).destroy::<tuple_0, tuple_0, function_6>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<tuple_0, tuple_0, function_6>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call::<tuple_0, tuple_0, function_6, _, _, _, _, _, _>(
                Ptr::new(p1),
                Ptr::new(p2),
            )
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation::<tuple_0, tuple_0, function_6, _, _, _, _, _, _>(
                Ptr::new(p1),
                Ptr::new(p2),
                Ptr::new(p3),
                Ptr::new(p4),
                Ptr::new(p5),
            );
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe { (*p0).untyped_print_args::<tuple_0>(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static FUNCTION_MOCKER_13_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<EmbedderStackState>>, TupleEmbedderStackState, function<*const __policy_storage, i32>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<EmbedderStackState>>, TupleEmbedderStackState, function<*const __policy_storage, i32>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleMatcher<Matcher<EmbedderStackState>>, TupleEmbedderStackState, function<*const __policy_storage, i32>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call::<TupleEmbedderStackState, TupleMatcher<Matcher<EmbedderStackState>>, function<*const __policy_storage, i32>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation::<TupleEmbedderStackState, TupleMatcher<Matcher<EmbedderStackState>>, function<*const __policy_storage, i32>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<TupleEmbedderStackState>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

pub static FUNCTION_MOCKER_14_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call::<TupleGCConfig, TupleMatcher<Matcher<GCConfig>>, function<*const __policy_storage, *mut GCConfig>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation::<TupleGCConfig, TupleMatcher<Matcher<GCConfig>>, function<*const __policy_storage, *mut GCConfig>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<TupleGCConfig>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

pub static FUNCTION_MOCKER_15_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<f64>>, TupleF64, function<*const __policy_storage, f64>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<f64>>, TupleF64, function<*const __policy_storage, f64>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleMatcher<Matcher<f64>>, TupleF64, function<*const __policy_storage, f64>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call::<TupleF64, TupleMatcher<Matcher<f64>>, function<*const __policy_storage, f64>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation::<TupleF64, TupleMatcher<Matcher<f64>>, function<*const __policy_storage, f64>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe { (*p0).untyped_print_args::<TupleF64>(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static FUNCTION_MOCKER_16_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0)
                .destroy::<TupleIdleTask, TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>, function_29>()
        },
        delete: |p0| unsafe {
            (*p0)
                .destroy::<TupleIdleTask, TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>, function_29>(
                );
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleIdleTask, TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>, function_29>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call::<TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>, TupleIdleTask, function_29, TuplePrefix<1>, Ptr<SourceLocation>, SourceLocation, 1, TuplePrefix0, unique_ptr<IdleTask, default_delete<IdleTask>>>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation::<TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>, TupleIdleTask, function_29, TuplePrefix<1>, Ptr<SourceLocation>, SourceLocation, 1, TuplePrefix0, unique_ptr<IdleTask, default_delete<IdleTask>>>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>>(
                Ptr::new(p1),
                Ptr::new(p2),
            )
        },
    },
},));

pub static FUNCTION_MOCKER_17_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleTaskMatcherSourceLocation, TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, function_30>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleTaskMatcherSourceLocation, TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, function_30>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleTaskMatcherSourceLocation, TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, function_30>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call::<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, TupleTaskMatcherSourceLocation, function_30, TuplePrefix<1>, Ptr<SourceLocation>, SourceLocation, 1, TuplePrefix0, unique_ptr<Task, default_delete<Task>>>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation::<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, TupleTaskMatcherSourceLocation, function_30, TuplePrefix<1>, Ptr<SourceLocation>, SourceLocation, 1, TuplePrefix0, unique_ptr<Task, default_delete<Task>>>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>(
                Ptr::new(p1),
                Ptr::new(p2),
            )
        },
    },
},));

pub static FUNCTION_MOCKER_18_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe { (*p0).destroy::<TupleTaskMatcherF64, TupleTask, function_31>() },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleTaskMatcherF64, TupleTask, function_31>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleTaskMatcherF64, TupleTask, function_31>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call::<TupleTask, TupleTaskMatcherF64, function_31, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation::<TupleTask, TupleTaskMatcherF64, function_31, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe { (*p0).untyped_print_args::<TupleTask>(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static FUNCTION_MOCKER_19_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call::<tuple_1_3, TupleMatcher<Matcher<usize>>, function<*const __policy_storage, usize>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation::<tuple_1_3, TupleMatcher<Matcher<usize>>, function<*const __policy_storage, usize>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe { (*p0).untyped_print_args::<tuple_1_3>(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static FUNCTION_MOCKER_20_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call::<tuple_1<Ptr<Node>>, TupleMatcher<Matcher<Ptr<Node>>>, function<*const __policy_storage, *mut Node>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation::<tuple_1<Ptr<Node>>, TupleMatcher<Matcher<Ptr<Node>>>, function<*const __policy_storage, *mut Node>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<tuple_1<Ptr<Node>>>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

pub static FUNCTION_MOCKER_21_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>, tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>, tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>, tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call::<tuple_2<Ptr<Node>, Ptr<Node>>, TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>, function_5<*const __policy_storage, *mut Node, *mut Node>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation::<tuple_2<Ptr<Node>, Ptr<Node>>, TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>, function_5<*const __policy_storage, *mut Node, *mut Node>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<tuple_2<Ptr<Node>, Ptr<Node>>>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

pub static FUNCTION_MOCKER_22_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleNodeMatcherU32, tuple<Ptr<Node>, Ptr<Node>, u32>, function_7<*mut Node, *mut Node, u32>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleNodeMatcherU32, tuple<Ptr<Node>, Ptr<Node>, u32>, function_7<*mut Node, *mut Node, u32>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleNodeMatcherU32, tuple<Ptr<Node>, Ptr<Node>, u32>, function_7<*mut Node, *mut Node, u32>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call::<tuple<Ptr<Node>, Ptr<Node>, u32>, TupleNodeMatcherU32, function_7<*mut Node, *mut Node, u32>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation::<tuple<Ptr<Node>, Ptr<Node>, u32>, TupleNodeMatcherU32, function_7<*mut Node, *mut Node, u32>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<tuple<Ptr<Node>, Ptr<Node>, u32>>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

pub static FUNCTION_MOCKER_23_VTABLE: rt::Const<(rt::VTable<FunctionMockerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionMockerVtable {
        destroy: |p0| unsafe {
            (*p0).destroy::<TupleNodeMatcherNode, tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>()
        },
        delete: |p0| unsafe {
            (*p0).destroy::<TupleNodeMatcherNode, tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        clear_default_actions_locked: |p0| unsafe {
            (*p0).clear_default_actions_locked::<TupleNodeMatcherNode, tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>()
        },
        untyped_describe_uninteresting_call: |p0, p1, p2| unsafe {
            (*p0).untyped_describe_uninteresting_call::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, TupleNodeMatcherNode, function_9<*mut Node, *mut Node, *mut Node, *mut Node>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2))
        },
        untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).untyped_find_matching_expectation::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, TupleNodeMatcherNode, function_9<*mut Node, *mut Node, *mut Node, *mut Node>, (), (), (), 0, (), ()>(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5));
            p_.raw() as *const ExpectationBase
        },
        untyped_print_args: |p0, p1, p2| unsafe {
            (*p0).untyped_print_args::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));
