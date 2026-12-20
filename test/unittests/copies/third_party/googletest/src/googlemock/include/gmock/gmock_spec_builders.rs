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
    __policy_storage, function, function_111, function_112, function_113, function_15, function_2, function_3,
    function_41, function_42, function_43, function_44, function_6, function_76, function_77, function_78,
};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_ptr};
use crate::lib::memory::{UniquePtrIdleTask, UniquePtrTask, allocator};
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{add_str_move, basic_string};
use crate::lib::tuple::{
    TupleF64Matcher, TupleF64Task, TupleFn, TupleNodePtrMatcher, TupleNodePtrMatcherNode, TupleNodePtrMatcherU32,
    TupleNodePtrNodeNode_3, TupleNodePtrNodeU32, TupleObjectLocal, TupleObjectLocalMatcher,
    TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocalMatcher, TupleSourceLocationIdleTask,
    TupleSourceLocationTask, TupleU32Matcher, tuple, tuple_2, tuple_5,
};
use crate::lib::vector::{VectorExpectationBaseSharedPtrAllocator, VectorVoidPtrAllocator};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::tuple::make_tuple_node_ptr_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    universal_print_f64, universal_print_node, universal_print_task,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, Action_2, Action_3, Action_4, Action_5, Action_6, Action_7, Action_8, Action_9, BuiltInDefaultValue,
    BuiltInDefaultValueBool, BuiltInDefaultValueStr, BuiltInDefaultValueUsize, DoDefaultAction, OnceAction, do_default,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::a;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    CallReaction, Expectation, ExpectationBase, ExpectationBaseClause, FailureCleanupHandler, FunctionMocker,
    FunctionMocker_2, Mock, MockSpec, OnCallSpec_10, OnCallSpec_11, OnCallSpec_12, OnCallSpec_13, OnCallSpec_14,
    OnCallSpec_15, OnCallSpec_16, OnCallSpec_17, OnCallSpec_18, OnCallSpec_19, OnCallSpec_2, OnCallSpec_20,
    OnCallSpec_21, OnCallSpec_22, OnCallSpec_23, OnCallSpec_24, OnCallSpec_3, OnCallSpec_4, OnCallSpec_5, OnCallSpec_6,
    OnCallSpec_7, OnCallSpec_8, OnCallSpec_9, Sequence, TypedExpectationActionAdaptor, TypedExpectationVtable,
    TypedExpectationVtable_10, TypedExpectationVtable_11, TypedExpectationVtable_12, TypedExpectationVtable_13,
    TypedExpectationVtable_14, TypedExpectationVtable_15, TypedExpectationVtable_2, TypedExpectationVtable_3,
    TypedExpectationVtable_4, TypedExpectationVtable_5, TypedExpectationVtable_6, TypedExpectationVtable_7,
    TypedExpectationVtable_8, TypedExpectationVtable_9, TypedExpectation_10, TypedExpectation_11, TypedExpectation_12,
    TypedExpectation_13, TypedExpectation_14, TypedExpectation_15, TypedExpectation_16, TypedExpectation_17,
    TypedExpectation_18, TypedExpectation_19, TypedExpectation_20, TypedExpectation_21, TypedExpectation_22,
    TypedExpectation_23, TypedExpectation_24, TypedExpectation_25, TypedExpectation_3, TypedExpectation_4,
    TypedExpectation_5, TypedExpectation_6, TypedExpectation_7, TypedExpectation_8, TypedExpectation_9,
    UninterestingCallCleanupHandler, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::LogSeverity;
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::log_is_visible;
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::G_GMOCK_MUTEX;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, MatcherBase, MatcherBaseF64, MatcherBaseGCConfig, MatcherBaseIsolate, MatcherBaseIsolate_2,
    MatcherBaseNodePtrTuple, MatcherBaseNodePtrTuple_2, MatcherBaseTask, MatcherBaseUsize, MatcherF64, MatcherFn,
    MatcherGCConfig, MatcherIsolate, MatcherIsolate_2, MatcherNodePtrTuple, MatcherNodePtrTuple_2, MatcherTask,
    MatcherUsize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinter, UniversalPrinterOptional, universal_print_tuple, universal_print_tuple_2,
    universal_print_tuple_3, universal_print_unique_ptr_tuple,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{GTestMutexLock, MutexBase};
use rt::offset_of;

impl TypedExpectationActionAdaptor<function_2<usize>> {
    #[inline]
    pub unsafe fn call_fn(self) -> usize { OnceAction::<function_2<usize>>::call_fn(self.once_action.deref()) }
}

impl TypedExpectationActionAdaptor<function_6> {
    #[inline]
    pub unsafe fn call_fn(self) { OnceAction::<function_6>::call_fn(self.once_action.deref()); }
}

impl TypedExpectation_3 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<*mut Isolate>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = tuple::<Matcher<*mut Isolate>>::new_copy(m);
        a::<*const tuple<*mut Isolate>, tuple<*mut Isolate>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_3<*mut Isolate>>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_3<*mut Isolate>>;
            if !p.is_null() {
                Action::<function_3<*mut Isolate>>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_3<*mut Isolate>>::destroy(&raw mut (*this).repeated_action);
        MatcherIsolate_2::destroy_isolate_ptr_tuple(&raw mut (*this).extra_matcher);
        tuple::<Matcher<*mut Isolate>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    /// If this mock method has an extra matcher (i.e. .With(matcher)),
    /// describes it to the ostream.
    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBaseIsolate_2::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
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

impl TypedExpectation_8 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple_5,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        a::<*const tuple_5, tuple_5>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_2<usize>>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_2_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_2<usize>>;
            if !p.is_null() {
                Action::<function_2<usize>>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_2<usize>>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const tuple_5, tuple_5>::destroy_tuple(&raw mut (*this).extra_matcher);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const tuple_5, tuple_5>::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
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

impl TypedExpectation_9 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const TupleObjectLocalMatcher,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_3_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = TupleObjectLocalMatcher::new_copy(m);
        a::<*const TupleObjectLocal, TupleObjectLocal>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_41>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_3_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_41>;
            if !p.is_null() {
                Action::<function_41>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_41>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const TupleObjectLocal, TupleObjectLocal>::destroy_isolate_ptr_tuple(&raw mut (*this).extra_matcher);
        TupleObjectLocalMatcher::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::describe_to(
                &raw const (*this).extra_matcher.base,
                os,
            );
            print_str(os, c"\n".as_ptr());
        }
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
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const TupleSharedArrayBufferLocalMatcher,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_4_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = TupleSharedArrayBufferLocalMatcher::new_copy(m);
        a::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_42>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_4_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_42>;
            if !p.is_null() {
                Action::<function_42>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_42>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::destroy_isolate_ptr_tuple(
            &raw mut (*this).extra_matcher,
        );
        TupleSharedArrayBufferLocalMatcher::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::describe_to(
                &raw const (*this).extra_matcher.base,
                os,
            );
            print_str(os, c"\n".as_ptr());
        }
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

impl TypedExpectation_11 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<*mut Isolate>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_5_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = tuple::<Matcher<*mut Isolate>>::new_copy(m);
        a::<*const tuple<*mut Isolate>, tuple<*mut Isolate>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_43>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_5_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_43>;
            if !p.is_null() {
                Action::<function_43>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_43>::destroy(&raw mut (*this).repeated_action);
        MatcherIsolate_2::destroy_isolate_ptr_tuple(&raw mut (*this).extra_matcher);
        tuple::<Matcher<*mut Isolate>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBaseIsolate_2::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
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
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const TupleU32Matcher,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_6_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = TupleU32Matcher::new_copy(m);
        a::<*const tuple_2<*mut Isolate, u32>, tuple_2<*mut Isolate, u32>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_44>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_6_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_44>;
            if !p.is_null() {
                Action::<function_44>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_44>::destroy(&raw mut (*this).repeated_action);
        MatcherIsolate::destroy_isolate_ptr_tuple(&raw mut (*this).extra_matcher);
        TupleU32Matcher::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBaseIsolate::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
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
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<*mut Node>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_7_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = tuple::<Matcher<*mut Node>>::new_copy(m);
        a::<*const tuple<*mut Node>, tuple<*mut Node>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_3<*mut Node, Reduction>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_7_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action_4;
            if !p.is_null() {
                Action_4::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action_4::destroy(&raw mut (*this).repeated_action);
        MatcherNodePtrTuple_2::destroy_node_ptr_tuple(&raw mut (*this).extra_matcher);
        tuple::<Matcher<*mut Node>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    /// Implements the .InSequence() clause.
    #[inline]
    pub unsafe fn in_sequence(this: *mut Self, s: *const Sequence) -> *mut Self {
        {
            rt::temp!(t, basic_string<i8>);
            ExpectationBase::expect_spec_property(
                this as *const ExpectationBase,
                (*this).base.last_clause as i32 <= ExpectationBaseClause::InSequence as i32,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c".InSequence() cannot appear after .After(), .WillOnce(), .WillRepeatedly(), or .RetiresOnSaturation().".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
        }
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

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBaseNodePtrTuple_2::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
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

impl TypedExpectation_14 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple_5,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_8_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        a::<*const tuple_5, tuple_5>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_6>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_8_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_6>;
            if !p.is_null() {
                Action::<function_6>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_6>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const tuple_5, tuple_5>::destroy_tuple(&raw mut (*this).extra_matcher);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const tuple_5, tuple_5>::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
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
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<GCConfig>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_9_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = tuple::<Matcher<GCConfig>>::new_copy(m);
        a::<*const tuple<GCConfig>, tuple<GCConfig>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function<*const __policy_storage, *mut GCConfig>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_9_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action_6;
            if !p.is_null() {
                Action_6::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action_6::destroy(&raw mut (*this).repeated_action);
        MatcherGCConfig::destroy_gc_config_tuple(&raw mut (*this).extra_matcher);
        tuple::<Matcher<GCConfig>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBaseGCConfig::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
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
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<f64>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_10_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = tuple::<Matcher<f64>>::new_copy(m);
        a::<*const tuple<f64>, tuple<f64>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function<*const __policy_storage, f64>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_10_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action_7;
            if !p.is_null() {
                Action_7::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action_7::destroy(&raw mut (*this).repeated_action);
        MatcherF64::destroy_f64_tuple(&raw mut (*this).extra_matcher);
        tuple::<Matcher<f64>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBaseF64::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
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

impl TypedExpectation_19 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const TupleSourceLocationTask,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_11_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = TupleSourceLocationTask::new_copy(m);
        a::<*const tuple_2<UniquePtrTask, *const SourceLocation>, tuple_2<UniquePtrTask, *const SourceLocation>>(
            &raw mut (*this).extra_matcher,
        );
        DoDefaultAction::to_fn_action::<function_77>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_11_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_77>;
            if !p.is_null() {
                Action::<function_77>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_77>::destroy(&raw mut (*this).repeated_action);
        MatcherTask::destroy_task_unique_ptr_tuple(&raw mut (*this).extra_matcher);
        TupleSourceLocationTask::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBaseTask::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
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

impl TypedExpectation_21 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<usize>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_12_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = tuple::<Matcher<usize>>::new_copy(m);
        a::<*const tuple<usize>, tuple<usize>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function<*const __policy_storage, usize>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_12_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action_8;
            if !p.is_null() {
                Action_8::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action_8::destroy(&raw mut (*this).repeated_action);
        MatcherUsize::destroy_usize_tuple(&raw mut (*this).extra_matcher);
        tuple::<Matcher<usize>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBaseUsize::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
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

impl TypedExpectation_22 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<*mut Node>>,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_13_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = tuple::<Matcher<*mut Node>>::new_copy(m);
        a::<*const tuple<*mut Node>, tuple<*mut Node>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function<*const __policy_storage, *mut Node>>(
            &raw mut (*this).repeated_action,
            do_default(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_13_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action_9;
            if !p.is_null() {
                Action_9::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action_9::destroy(&raw mut (*this).repeated_action);
        MatcherNodePtrTuple_2::destroy_node_ptr_tuple(&raw mut (*this).extra_matcher);
        tuple::<Matcher<*mut Node>>::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBaseNodePtrTuple_2::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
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

impl TypedExpectation_23 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const TupleNodePtrMatcher,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_14_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = TupleNodePtrMatcher::new_copy(m);
        a::<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_111>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_14_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_111>;
            if !p.is_null() {
                Action::<function_111>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_111>::destroy(&raw mut (*this).repeated_action);
        MatcherNodePtrTuple::destroy_node_ptr_tuple(&raw mut (*this).extra_matcher);
        TupleNodePtrMatcher::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBaseNodePtrTuple::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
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

impl TypedExpectation_25 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const TupleNodePtrMatcherNode,
    ) {
        ExpectationBase::construct(this as *mut ExpectationBase, a_file, a_line, a_source_text);
        (*this).base.vptr = &raw const TYPED_EXPECTATION_15_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*this).matchers = TupleNodePtrMatcherNode::new_copy(m);
        a::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>(&raw mut (*this).extra_matcher);
        DoDefaultAction::to_fn_action::<function_113>(&raw mut (*this).repeated_action, do_default());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPED_EXPECTATION_15_VTABLE.0.0.slots as *const rt::Table;
        // Check the validity of the action count if it hasn't been done
        // yet (for example, if the expectation was never used).
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(
            &raw mut (*this).base.untyped_actions,
        ));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            VectorVoidPtrAllocator::end(&raw mut (*this).base.untyped_actions),
        ) {
            let p = *it.deref() as *mut Action<function_113>;
            if !p.is_null() {
                Action::<function_113>::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        Action::<function_113>::destroy(&raw mut (*this).repeated_action);
        Matcher::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::destroy_node_ptr_tuple(
            &raw mut (*this).extra_matcher,
        );
        TupleNodePtrMatcherNode::destroy(&raw mut (*this).matchers);
        ExpectationBase::destroy(this as *mut ExpectationBase);
    }

    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut basic_ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::describe_to(
                &raw const (*this).extra_matcher.base,
                os,
            );
            print_str(os, c"\n".as_ptr());
        }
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
pub static TYPED_EXPECTATION_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedExpectationVtable {
        destroy: TypedExpectation_3::destroy,
        delete: |p0| unsafe {
            TypedExpectation_3::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        maybe_describe_extra_matcher_to: TypedExpectation_3::maybe_describe_extra_matcher_to,
        get_handle: TypedExpectation_3::get_handle,
    },
},));

pub static TYPED_EXPECTATION_2_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_2 {
            destroy: TypedExpectation_8::destroy,
            delete: |p0| unsafe {
                TypedExpectation_8::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_8::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_8::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_3_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_3>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_3 {
            destroy: TypedExpectation_9::destroy,
            delete: |p0| unsafe {
                TypedExpectation_9::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_9::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_9::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_4_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_4>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_4 {
            destroy: TypedExpectation_10::destroy,
            delete: |p0| unsafe {
                TypedExpectation_10::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_10::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_10::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_5_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_5>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_5 {
            destroy: TypedExpectation_11::destroy,
            delete: |p0| unsafe {
                TypedExpectation_11::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_11::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_11::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_6_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_6>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_6 {
            destroy: TypedExpectation_12::destroy,
            delete: |p0| unsafe {
                TypedExpectation_12::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_12::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_12::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_7_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_7>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_7 {
            destroy: TypedExpectation_13::destroy,
            delete: |p0| unsafe {
                TypedExpectation_13::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_13::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_13::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_8_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_8 {
            destroy: TypedExpectation_14::destroy,
            delete: |p0| unsafe {
                TypedExpectation_14::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_14::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_14::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_9_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_9>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_9 {
            destroy: TypedExpectation_16::destroy,
            delete: |p0| unsafe {
                TypedExpectation_16::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_16::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_16::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_10_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_10>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_10 {
            destroy: TypedExpectation_17::destroy,
            delete: |p0| unsafe {
                TypedExpectation_17::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_17::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_17::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_11_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_11>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_11 {
            destroy: TypedExpectation_19::destroy,
            delete: |p0| unsafe {
                TypedExpectation_19::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_19::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_19::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_12_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_12>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_12 {
            destroy: TypedExpectation_21::destroy,
            delete: |p0| unsafe {
                TypedExpectation_21::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_21::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_21::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_13_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_13>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_13 {
            destroy: TypedExpectation_22::destroy,
            delete: |p0| unsafe {
                TypedExpectation_22::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_22::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_22::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_14_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_14>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_14 {
            destroy: TypedExpectation_23::destroy,
            delete: |p0| unsafe {
                TypedExpectation_23::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_23::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_23::get_handle,
        },
    },));

pub static TYPED_EXPECTATION_15_VTABLE: rt::Const<(rt::VTable<TypedExpectationVtable_15>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedExpectationVtable_15 {
            destroy: TypedExpectation_25::destroy,
            delete: |p0| unsafe {
                TypedExpectation_25::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            maybe_describe_extra_matcher_to: TypedExpectation_25::maybe_describe_extra_matcher_to,
            get_handle: TypedExpectation_25::get_handle,
        },
    },));

/// Prints the held value as an action's result to os.
pub unsafe fn print_as_action_result_bool(result: *const bool, os: *mut basic_ostream) {
    print_str(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinter::print_bool(*result, os);
}

pub unsafe fn print_as_action_result_str(result: *const *const i8, os: *mut basic_ostream) {
    print_str(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinter::print_str(*result, os);
}

pub unsafe fn print_as_action_result_embedder_stack_state(
    result: *const optional<EmbedderStackState>,
    os: *mut basic_ostream,
) {
    print_str(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinterOptional::<optional<EmbedderStackState>>::print(result, os);
}

pub unsafe fn print_as_action_result_i32(result: *const optional<i32>, os: *mut basic_ostream) {
    print_str(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinterOptional::<optional<i32>>::print_optional(result, os);
}

pub unsafe fn print_as_action_result_usize(result: *const usize, os: *mut basic_ostream) {
    print_str(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinter::print::<usize>(*result, os);
}

impl FunctionMocker {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_2(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_3(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_3_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_4(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_4_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_5(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_5_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_6(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_6_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_7(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_7_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_8(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_9(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_9_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_10(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_10_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_11(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_11_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_12(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_12_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_13(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_13_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_14(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_14_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_15(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_15_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_16(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_17(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_17_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_18(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_18_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_19(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_19_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_20(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_20_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_21(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_21_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_22(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_22_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_23(this: *mut Self) {
        UntypedFunctionMockerBase::construct(this as *mut UntypedFunctionMockerBase);
        (*this).base.vptr = &raw const FUNCTION_MOCKER_23_VTABLE.0.0.slots as *const rt::Table;
    }

    /// The destructor verifies that all expectations on this mock
    /// function have been satisfied.  If not, it will report Google Test
    /// non-fatal failures for the violations.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_2(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_3(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_4(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_5(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_6(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_7(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_8(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_8(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_9(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_9(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_10(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_10(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_11(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_11(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_12(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_12(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_13(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_13(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_14(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_14(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_15(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_15(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_16(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_16(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_17(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_17(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_18(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_18(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_19(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_19(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_20(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_20(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_21(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_21(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_22(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_22(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    #[inline]
    pub unsafe fn destroy_23(this: *mut Self) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked_23(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    /// Implements UntypedFunctionMockerBase::clear_default_actions_locked():
    /// clears the ON_CALL()s set on this mock function.
    #[inline]
    pub unsafe fn clear_default_actions_locked(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_2;
            if !p.is_null() {
                OnCallSpec_2::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_2(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_3;
            if !p.is_null() {
                OnCallSpec_3::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_3(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_4;
            if !p.is_null() {
                OnCallSpec_4::destroy_2(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_4(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_5;
            if !p.is_null() {
                OnCallSpec_5::destroy_2(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_5(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_6;
            if !p.is_null() {
                OnCallSpec_6::destroy_2(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_6(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_7;
            if !p.is_null() {
                OnCallSpec_7::destroy_2(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_7(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_8;
            if !p.is_null() {
                OnCallSpec_8::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_8(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_9;
            if !p.is_null() {
                OnCallSpec_9::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_9(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_10;
            if !p.is_null() {
                OnCallSpec_10::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_10(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_11;
            if !p.is_null() {
                OnCallSpec_11::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_11(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_12;
            if !p.is_null() {
                OnCallSpec_12::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_12(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_13;
            if !p.is_null() {
                OnCallSpec_13::destroy_2(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_13(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_14;
            if !p.is_null() {
                OnCallSpec_14::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_14(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_15;
            if !p.is_null() {
                OnCallSpec_15::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_15(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_16;
            if !p.is_null() {
                OnCallSpec_16::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_16(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_17;
            if !p.is_null() {
                OnCallSpec_17::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_17(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_18;
            if !p.is_null() {
                OnCallSpec_18::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_18(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_19;
            if !p.is_null() {
                OnCallSpec_19::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_19(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_20;
            if !p.is_null() {
                OnCallSpec_20::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_20(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_21;
            if !p.is_null() {
                OnCallSpec_21::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_21(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_22;
            if !p.is_null() {
                OnCallSpec_22::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_22(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_23;
            if !p.is_null() {
                OnCallSpec_23::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    #[inline]
    pub unsafe fn clear_default_actions_locked_23(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(VectorVoidPtrAllocator, specs_to_delete = VectorVoidPtrAllocator::new());
        VectorVoidPtrAllocator::swap(&raw mut (*this).base.untyped_on_call_specs, &raw mut specs_to_delete);
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it =
            __wrap_iter::<*const *const rt::c_void>::from_ptr(VectorVoidPtrAllocator::begin(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(it, VectorVoidPtrAllocator::end(&raw mut specs_to_delete)) {
            let p = *it.deref() as *mut OnCallSpec_24;
            if !p.is_null() {
                OnCallSpec_24::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            __wrap_iter::<*const *const rt::c_void>::inc(&raw mut it);
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        MutexBase::lock(G_GMOCK_MUTEX.p());
    }

    /// Returns the result of invoking this mock function with the given
    /// arguments.  This function can be safely called from multiple
    /// threads concurrently.
    #[inline]
    pub unsafe fn invoke_fn(this: *mut Self) { Self::invoke_with_tuple_5(this, &mut rt::zeroed!(tuple_5)); }

    #[inline]
    pub unsafe fn invoke_fn_source_location(
        this: *mut Self,
        mut args: UniquePtrTask,
        mut args_2: f64,
        args_3: *const SourceLocation,
    ) {
        let _args = rt::guard(&raw mut args);
        Self::invoke_with_task_2(
            this,
            &mut rt::scoped(TupleF64Task::with_u_f64(&raw mut args, &raw mut args_2, args_3)).0,
        );
    }

    #[inline]
    pub unsafe fn invoke_fn_node(this: *mut Self, args: *mut Node, args_2: *mut Node) {
        Self::invoke_with_node_3(this, &mut tuple_2::<*mut Node, *mut Node>::with_u(args, args_2));
    }

    #[inline]
    pub unsafe fn invoke_fn_u32(this: *mut Self, args: *mut Node, args_2: *mut Node, args_3: u32) {
        Self::invoke_with_node_4(this, &mut TupleNodePtrNodeU32::with_u(args, args_2, args_3));
    }

    #[inline]
    pub unsafe fn invoke_fn_node_2(
        this: *mut Self,
        args: *mut Node,
        args_2: *mut Node,
        args_3: *mut Node,
        args_4: *mut Node,
    ) {
        Self::invoke_with_node_5(this, &mut TupleNodePtrNodeNode_3::with_u(args, args_2, args_3, args_4));
    }

    #[inline]
    pub unsafe fn with_fn(
        ret: *mut MockSpec<TupleNodePtrMatcherNode>,
        this: *mut Self,
        m: *mut Matcher<*mut Node>,
        m_2: *mut Matcher<*mut Node>,
        m_3: *mut Matcher<*mut Node>,
        m_4: *mut Matcher<*mut Node>,
    ) {
        *ret = {
            rt::temp!(t, TupleNodePtrMatcherNode);
            make_tuple_node_ptr_matcher(t.p(), m, m_2, m_3, m_4);
            MockSpec::<TupleNodePtrMatcherNode>::new(this, t.live())
        };
    }

    /// Writes a message that the call is uninteresting (i.e. neither
    /// explicitly expected nor explicitly unexpected) to the given
    /// ostream.
    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple<*mut Isolate>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<tuple<*mut Isolate>, tuple<Matcher<*mut Isolate>>, function_3<*mut Isolate>>(
            this, args, os,
        );
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple_3::<tuple<*mut Isolate>, 1>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_2(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const TupleFn;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<TupleFn, tuple<MatcherFn>, function_15>(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple::<FunctionRef<unsafe fn(usize) -> bool>>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_3(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple_5;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<tuple_5, tuple_5, function_2<*const i8>>(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        gtest_printers::universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_4(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple_5;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<tuple_5, tuple_5, function_2<optional<EmbedderStackState>>>(
            this, args, os,
        );
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        gtest_printers::universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_5(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple_5;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<tuple_5, tuple_5, function_2<optional<i32>>>(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        gtest_printers::universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_6(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple_5;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<tuple_5, tuple_5, function_2<usize>>(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        gtest_printers::universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_7(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const TupleObjectLocal;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<TupleObjectLocal, TupleObjectLocalMatcher, function_41>(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple_2::<*mut Isolate, Local<Object>>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_8(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const TupleSharedArrayBufferLocal;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<
            TupleSharedArrayBufferLocal,
            TupleSharedArrayBufferLocalMatcher,
            function_42,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple_2::<*mut Isolate, Local<SharedArrayBuffer>>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_9(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple<*mut Isolate>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<tuple<*mut Isolate>, tuple<Matcher<*mut Isolate>>, function_43>(
            this, args, os,
        );
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple_3::<tuple<*mut Isolate>, 1>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_10(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple_2<*mut Isolate, u32>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<tuple_2<*mut Isolate, u32>, TupleU32Matcher, function_44>(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple_3::<tuple_2<*mut Isolate, u32>, 2>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_11(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple<*mut Node>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<
            tuple<*mut Node>,
            tuple<Matcher<*mut Node>>,
            function_3<*mut Node, Reduction>,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple_3::<tuple<*mut Node>, 1>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_12(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple_5;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<tuple_5, tuple_5, function_6>(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        gtest_printers::universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_13(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple<EmbedderStackState>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<
            tuple<EmbedderStackState>,
            tuple<Matcher<EmbedderStackState>>,
            function<*const __policy_storage, i32>,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple::<EmbedderStackState>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_14(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple<GCConfig>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<
            tuple<GCConfig>,
            tuple<Matcher<GCConfig>>,
            function<*const __policy_storage, *mut GCConfig>,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple::<GCConfig>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_15(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple<f64>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<tuple<f64>, tuple<Matcher<f64>>, function<*const __policy_storage, f64>>(
            this, args, os,
        );
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_f64(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_16(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple_2<UniquePtrIdleTask, *const SourceLocation>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<
            tuple_2<UniquePtrIdleTask, *const SourceLocation>,
            TupleSourceLocationIdleTask,
            function_76,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_unique_ptr_tuple::<IdleTask>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_17(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple_2<UniquePtrTask, *const SourceLocation>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<
            tuple_2<UniquePtrTask, *const SourceLocation>,
            TupleSourceLocationTask,
            function_77,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_unique_ptr_tuple::<Task>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_18(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const TupleF64Task;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<TupleF64Task, TupleF64Matcher, function_78>(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_task(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_19(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple<usize>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<tuple<usize>, tuple<Matcher<usize>>, function<*const __policy_storage, usize>>(
            this, args, os,
        );
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple_3::<tuple<usize>, 1>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_20(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple<*mut Node>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<
            tuple<*mut Node>,
            tuple<Matcher<*mut Node>>,
            function<*const __policy_storage, *mut Node>,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple_3::<tuple<*mut Node>, 1>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_21(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const tuple_2<*mut Node, *mut Node>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<tuple_2<*mut Node, *mut Node>, TupleNodePtrMatcher, function_111>(
            this, args, os,
        );
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_node(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_22(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const TupleNodePtrNodeU32;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<TupleNodePtrNodeU32, TupleNodePtrMatcherU32, function_112>(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple_3::<TupleNodePtrNodeU32, 3>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_23(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut basic_ostream,
    ) {
        let args = untyped_args as *const TupleNodePtrNodeNode_3;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<TupleNodePtrNodeNode_3, TupleNodePtrMatcherNode, function_113>(
            this, args, os,
        );
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple_3::<TupleNodePtrNodeNode_3, 4>(args, os);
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
    pub unsafe fn untyped_find_matching_expectation(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple<*mut Isolate>;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<
            tuple<*mut Isolate>,
            tuple<Matcher<*mut Isolate>>,
            function_3<*mut Isolate>,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked_2::<
                tuple<*mut Isolate>,
                tuple<Matcher<*mut Isolate>>,
                function_3<*mut Isolate>,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_3::get_action_for_arguments(exp, this, args, what, why);
        if !action.is_null() && Action::<function_3<*mut Isolate>>::is_do_default(action) {
            action = std::ptr::null::<Action<function_3<*mut Isolate>>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_2(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const TupleFn;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<TupleFn, tuple<MatcherFn>, function_15>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked_2::<TupleFn, tuple<MatcherFn>, function_15>(
                this, args, what, why,
            );
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_4::get_action_for_arguments_2(exp, this, args, what, why);
        if !action.is_null() && Action::<function_15>::is_do_default(action) {
            action = std::ptr::null::<Action<function_15>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_3(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_5;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<tuple_5, tuple_5, function_2<*const i8>>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked_2::<tuple_5, tuple_5, function_2<*const i8>>(
                this, args, what, why,
            );
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_5::get_action_for_arguments(exp, this, args, what, why);
        if !action.is_null() && Action::<function_2<*const i8>>::is_do_default(action) {
            action = std::ptr::null::<Action<function_2<*const i8>>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_4(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_5;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<tuple_5, tuple_5, function_2<optional<EmbedderStackState>>>(
            this, args,
        );
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked_2::<tuple_5, tuple_5, function_2<optional<EmbedderStackState>>>(
                this, args, what, why,
            );
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_6::get_action_for_arguments_2(exp, this, args, what, why);
        if !action.is_null() && Action_2::is_do_default(action) {
            action = std::ptr::null::<Action_2>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_5(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_5;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<tuple_5, tuple_5, function_2<optional<i32>>>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked_2::<tuple_5, tuple_5, function_2<optional<i32>>>(
                this, args, what, why,
            );
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_7::get_action_for_arguments_2(exp, this, args, what, why);
        if !action.is_null() && Action_3::is_do_default(action) {
            action = std::ptr::null::<Action_3>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_6(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_5;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<tuple_5, tuple_5, function_2<usize>>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked_2::<tuple_5, tuple_5, function_2<usize>>(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_8::get_action_for_arguments_2(exp, this, args, what, why);
        if !action.is_null() && Action::<function_2<usize>>::is_do_default(action) {
            action = std::ptr::null::<Action<function_2<usize>>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_7(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const TupleObjectLocal;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<TupleObjectLocal, TupleObjectLocalMatcher, function_41>(
            this, args,
        );
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked_2::<TupleObjectLocal, TupleObjectLocalMatcher, function_41>(
                this, args, what, why,
            );
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_9::get_action_for_arguments(exp, this, args, what, why);
        if !action.is_null() && Action::<function_41>::is_do_default(action) {
            action = std::ptr::null::<Action<function_41>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_8(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const TupleSharedArrayBufferLocal;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<
            TupleSharedArrayBufferLocal,
            TupleSharedArrayBufferLocalMatcher,
            function_42,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked_2::<
                TupleSharedArrayBufferLocal,
                TupleSharedArrayBufferLocalMatcher,
                function_42,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_10::get_action_for_arguments(exp, this, args, what, why);
        if !action.is_null() && Action::<function_42>::is_do_default(action) {
            action = std::ptr::null::<Action<function_42>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_9(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple<*mut Isolate>;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp =
            Self::find_matching_expectation_locked::<tuple<*mut Isolate>, tuple<Matcher<*mut Isolate>>, function_43>(
                this, args,
            );
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked_2::<
                tuple<*mut Isolate>,
                tuple<Matcher<*mut Isolate>>,
                function_43,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_11::get_action_for_arguments(exp, this, args, what, why);
        if !action.is_null() && Action::<function_43>::is_do_default(action) {
            action = std::ptr::null::<Action<function_43>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_10(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_2<*mut Isolate, u32>;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<tuple_2<*mut Isolate, u32>, TupleU32Matcher, function_44>(
            this, args,
        );
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked_2::<tuple_2<*mut Isolate, u32>, TupleU32Matcher, function_44>(
                this, args, what, why,
            );
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_12::get_action_for_arguments(exp, this, args, what, why);
        if !action.is_null() && Action::<function_44>::is_do_default(action) {
            action = std::ptr::null::<Action<function_44>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_11(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple<*mut Node>;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<
            tuple<*mut Node>,
            tuple<Matcher<*mut Node>>,
            function_3<*mut Node, Reduction>,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked_2::<
                tuple<*mut Node>,
                tuple<Matcher<*mut Node>>,
                function_3<*mut Node, Reduction>,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_13::get_action_for_arguments(exp, this, args, what, why);
        if !action.is_null() && Action_4::is_do_default(action) {
            action = std::ptr::null::<Action_4>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_12(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_5;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<tuple_5, tuple_5, function_6>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<tuple_5, tuple_5, function_6>(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_14::get_action_for_arguments_3(exp, this, args, what, why);
        if !action.is_null() && Action::<function_6>::is_do_default(action) {
            action = std::ptr::null::<Action<function_6>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_13(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple<EmbedderStackState>;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<
            tuple<EmbedderStackState>,
            tuple<Matcher<EmbedderStackState>>,
            function<*const __policy_storage, i32>,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<
                tuple<EmbedderStackState>,
                tuple<Matcher<EmbedderStackState>>,
                function<*const __policy_storage, i32>,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_15::get_action_for_arguments_4(exp, this, args, what, why);
        if !action.is_null() && Action_5::is_do_default(action) {
            action = std::ptr::null::<Action_5>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_14(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple<GCConfig>;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<
            tuple<GCConfig>,
            tuple<Matcher<GCConfig>>,
            function<*const __policy_storage, *mut GCConfig>,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<
                tuple<GCConfig>,
                tuple<Matcher<GCConfig>>,
                function<*const __policy_storage, *mut GCConfig>,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_16::get_action_for_arguments_4(exp, this, args, what, why);
        if !action.is_null() && Action_6::is_do_default(action) {
            action = std::ptr::null::<Action_6>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_15(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple<f64>;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<
            tuple<f64>,
            tuple<Matcher<f64>>,
            function<*const __policy_storage, f64>,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<
                tuple<f64>,
                tuple<Matcher<f64>>,
                function<*const __policy_storage, f64>,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_17::get_action_for_arguments_3(exp, this, args, what, why);
        if !action.is_null() && Action_7::is_do_default(action) {
            action = std::ptr::null::<Action_7>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_16(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_2<UniquePtrIdleTask, *const SourceLocation>;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<
            tuple_2<UniquePtrIdleTask, *const SourceLocation>,
            TupleSourceLocationIdleTask,
            function_76,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<
                tuple_2<UniquePtrIdleTask, *const SourceLocation>,
                TupleSourceLocationIdleTask,
                function_76,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_18::get_action_for_arguments_4(exp, this, args, what, why);
        if !action.is_null() && Action::<function_76>::is_do_default(action) {
            action = std::ptr::null::<Action<function_76>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_17(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_2<UniquePtrTask, *const SourceLocation>;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<
            tuple_2<UniquePtrTask, *const SourceLocation>,
            TupleSourceLocationTask,
            function_77,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<
                tuple_2<UniquePtrTask, *const SourceLocation>,
                TupleSourceLocationTask,
                function_77,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_19::get_action_for_arguments_4(exp, this, args, what, why);
        if !action.is_null() && Action::<function_77>::is_do_default(action) {
            action = std::ptr::null::<Action<function_77>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_18(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const TupleF64Task;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<TupleF64Task, TupleF64Matcher, function_78>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<TupleF64Task, TupleF64Matcher, function_78>(
                this, args, what, why,
            );
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_20::get_action_for_arguments_4(exp, this, args, what, why);
        if !action.is_null() && Action::<function_78>::is_do_default(action) {
            action = std::ptr::null::<Action<function_78>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_19(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple<usize>;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<
            tuple<usize>,
            tuple<Matcher<usize>>,
            function<*const __policy_storage, usize>,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<
                tuple<usize>,
                tuple<Matcher<usize>>,
                function<*const __policy_storage, usize>,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_21::get_action_for_arguments_4(exp, this, args, what, why);
        if !action.is_null() && Action_8::is_do_default(action) {
            action = std::ptr::null::<Action_8>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_20(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple<*mut Node>;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<
            tuple<*mut Node>,
            tuple<Matcher<*mut Node>>,
            function<*const __policy_storage, *mut Node>,
        >(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<
                tuple<*mut Node>,
                tuple<Matcher<*mut Node>>,
                function<*const __policy_storage, *mut Node>,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_22::get_action_for_arguments_3(exp, this, args, what, why);
        if !action.is_null() && Action_9::is_do_default(action) {
            action = std::ptr::null::<Action_9>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_21(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const tuple_2<*mut Node, *mut Node>;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp =
            Self::find_matching_expectation_locked::<tuple_2<*mut Node, *mut Node>, TupleNodePtrMatcher, function_111>(
                this, args,
            );
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<
                tuple_2<*mut Node, *mut Node>,
                TupleNodePtrMatcher,
                function_111,
            >(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_23::get_action_for_arguments_3(exp, this, args, what, why);
        if !action.is_null() && Action::<function_111>::is_do_default(action) {
            action = std::ptr::null::<Action<function_111>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_22(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const TupleNodePtrNodeU32;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<TupleNodePtrNodeU32, TupleNodePtrMatcherU32, function_112>(
            this, args,
        );
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<TupleNodePtrNodeU32, TupleNodePtrMatcherU32, function_112>(
                this, args, what, why,
            );
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_24::get_action_for_arguments_3(exp, this, args, what, why);
        if !action.is_null() && Action::<function_112>::is_do_default(action) {
            action = std::ptr::null::<Action<function_112>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_23(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
    ) -> *const ExpectationBase {
        let args = untyped_args as *const TupleNodePtrNodeNode_3;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<TupleNodePtrNodeNode_3, TupleNodePtrMatcherNode, function_113>(
            this, args,
        );
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<TupleNodePtrNodeNode_3, TupleNodePtrMatcherNode, function_113>(
                this, args, what, why,
            );
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation_25::get_action_for_arguments_3(exp, this, args, what, why);
        if !action.is_null() && Action::<function_113>::is_do_default(action) {
            action = std::ptr::null::<Action<function_113>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    /// Prints the given function arguments to the ostream.
    #[inline]
    pub unsafe fn untyped_print_args(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple<*mut Isolate>;
        universal_print_tuple_3::<tuple<*mut Isolate>, 1>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_2(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const TupleFn;
        universal_print_tuple::<FunctionRef<unsafe fn(usize) -> bool>>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_3(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple_5;
        gtest_printers::universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_4(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple_5;
        gtest_printers::universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_5(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple_5;
        gtest_printers::universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_6(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple_5;
        gtest_printers::universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_7(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const TupleObjectLocal;
        universal_print_tuple_2::<*mut Isolate, Local<Object>>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_8(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const TupleSharedArrayBufferLocal;
        universal_print_tuple_2::<*mut Isolate, Local<SharedArrayBuffer>>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_9(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple<*mut Isolate>;
        universal_print_tuple_3::<tuple<*mut Isolate>, 1>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_10(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple_2<*mut Isolate, u32>;
        universal_print_tuple_3::<tuple_2<*mut Isolate, u32>, 2>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_11(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple<*mut Node>;
        universal_print_tuple_3::<tuple<*mut Node>, 1>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_12(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple_5;
        gtest_printers::universal_print_tuple(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_13(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple<EmbedderStackState>;
        universal_print_tuple::<EmbedderStackState>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_14(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple<GCConfig>;
        universal_print_tuple::<GCConfig>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_15(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple<f64>;
        universal_print_f64(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_16(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple_2<UniquePtrIdleTask, *const SourceLocation>;
        universal_print_unique_ptr_tuple::<IdleTask>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_17(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple_2<UniquePtrTask, *const SourceLocation>;
        universal_print_unique_ptr_tuple::<Task>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_18(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const TupleF64Task;
        universal_print_task(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_19(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple<usize>;
        universal_print_tuple_3::<tuple<usize>, 1>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_20(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple<*mut Node>;
        universal_print_tuple_3::<tuple<*mut Node>, 1>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_21(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const tuple_2<*mut Node, *mut Node>;
        universal_print_node(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_22(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const TupleNodePtrNodeU32;
        universal_print_tuple_3::<TupleNodePtrNodeU32, 3>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_print_args_23(this: *const Self, untyped_args: *const rt::c_void, os: *mut basic_ostream) {
        let args = untyped_args as *const TupleNodePtrNodeNode_3;
        universal_print_tuple_3::<TupleNodePtrNodeNode_3, 4>(args, os);
    }

    /// Perform the supplied action, printing the result to os.
    #[inline]
    pub unsafe fn perform_action_and_print_result_str(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_5,
        call_description: *const basic_string<i8>,
        os: *mut basic_ostream,
    ) -> *const i8 {
        let result = Self::perform_action::<tuple_5, *const i8, tuple_5, function_2<*const i8>, BuiltInDefaultValueStr>(
            this,
            untyped_action,
            args,
            call_description,
        );
        print_as_action_result_str(&raw const result, os);
        result
    }

    #[inline]
    pub unsafe fn perform_action_and_print_result_embedder_stack_state(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_5,
        call_description: *const basic_string<i8>,
        os: *mut basic_ostream,
    ) -> optional<EmbedderStackState> {
        let result = Self::perform_action::<
            tuple_5,
            optional<EmbedderStackState>,
            tuple_5,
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
        args: *mut tuple_5,
        call_description: *const basic_string<i8>,
        os: *mut basic_ostream,
    ) -> optional<i32> {
        let result = Self::perform_action::<
            tuple_5,
            optional<i32>,
            tuple_5,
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
        args: *mut tuple_5,
        call_description: *const basic_string<i8>,
        os: *mut basic_ostream,
    ) -> usize {
        let result = Self::perform_action::<tuple_5, usize, tuple_5, function_2<usize>, BuiltInDefaultValueUsize>(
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
    pub unsafe fn invoke_with_isolate(this: *mut Self, args: *mut tuple<*mut Isolate>) -> bool {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple<*mut Isolate>,
                        bool,
                        tuple<Matcher<*mut Isolate>>,
                        function_3<*mut Isolate>,
                        BuiltInDefaultValueBool,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_bool::<*mut Isolate, Isolate>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action::<
                    tuple<*mut Isolate>,
                    bool,
                    tuple<Matcher<*mut Isolate>>,
                    function_3<*mut Isolate>,
                    BuiltInDefaultValueBool,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_bool::<*mut Isolate, Isolate>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            )
        }
    }

    pub unsafe fn invoke_with_fn(this: *mut Self, args: *mut TupleFn) -> bool {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<TupleFn, bool, tuple<MatcherFn>, function_15, BuiltInDefaultValueBool>(
                        this,
                        args,
                        t_2.live(),
                    )
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_2(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_bool::<
                    FunctionRef<unsafe fn(usize) -> bool>,
                    FunctionRef<unsafe fn(usize) -> bool>,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_2(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action::<TupleFn, bool, tuple<MatcherFn>, function_15, BuiltInDefaultValueBool>(
                    this,
                    untyped_action,
                    args,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                )
            };
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_2(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_bool::<
                FunctionRef<unsafe fn(usize) -> bool>,
                FunctionRef<unsafe fn(usize) -> bool>,
            >(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            )
        }
    }

    pub unsafe fn invoke_with_tuple(this: *mut Self, args: *mut tuple_5) -> *const i8 {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple_5,
                        *const i8,
                        tuple_5,
                        function_2<*const i8>,
                        BuiltInDefaultValueStr,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_3(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_str(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_3(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action::<tuple_5, *const i8, tuple_5, function_2<*const i8>, BuiltInDefaultValueStr>(
                    this,
                    untyped_action,
                    args,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                )
            };
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_3(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_str(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            )
        }
    }

    pub unsafe fn invoke_with_tuple_2(this: *mut Self, args: *mut tuple_5) -> optional<EmbedderStackState> {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple_5,
                        optional<EmbedderStackState>,
                        tuple_5,
                        function_2<optional<EmbedderStackState>>,
                        BuiltInDefaultValue<optional<EmbedderStackState>>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_4(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_embedder_stack_state(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_4(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action::<
                    tuple_5,
                    optional<EmbedderStackState>,
                    tuple_5,
                    function_2<optional<EmbedderStackState>>,
                    BuiltInDefaultValue<optional<EmbedderStackState>>,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_4(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_embedder_stack_state(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            )
        }
    }

    pub unsafe fn invoke_with_tuple_3(this: *mut Self, args: *mut tuple_5) -> optional<i32> {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple_5,
                        optional<i32>,
                        tuple_5,
                        function_2<optional<i32>>,
                        BuiltInDefaultValue<optional<i32>>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_5(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_i32(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_5(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action::<
                    tuple_5,
                    optional<i32>,
                    tuple_5,
                    function_2<optional<i32>>,
                    BuiltInDefaultValue<optional<i32>>,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_5(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_i32(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            )
        }
    }

    pub unsafe fn invoke_with_tuple_4(this: *mut Self, args: *mut tuple_5) -> usize {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<tuple_5, usize, tuple_5, function_2<usize>, BuiltInDefaultValueUsize>(
                        this,
                        args,
                        t_2.live(),
                    )
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_6(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_usize(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_6(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action::<tuple_5, usize, tuple_5, function_2<usize>, BuiltInDefaultValueUsize>(
                    this,
                    untyped_action,
                    args,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                )
            };
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_6(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_usize(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            )
        }
    }

    pub unsafe fn invoke_with_isolate_2(this: *mut Self, args: *mut TupleObjectLocal) -> Maybe<bool> {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        TupleObjectLocal,
                        Maybe<bool>,
                        TupleObjectLocalMatcher,
                        function_41,
                        BuiltInDefaultValue<Maybe<bool>>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_7(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result::<
                    TupleObjectLocal,
                    Maybe<bool>,
                    TupleObjectLocalMatcher,
                    function_41,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_7(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action::<
                    TupleObjectLocal,
                    Maybe<bool>,
                    TupleObjectLocalMatcher,
                    function_41,
                    BuiltInDefaultValue<Maybe<bool>>,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_7(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result::<TupleObjectLocal, Maybe<bool>, TupleObjectLocalMatcher, function_41>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            )
        }
    }

    pub unsafe fn invoke_with_isolate_3(this: *mut Self, args: *mut TupleSharedArrayBufferLocal) -> Maybe<u32> {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        TupleSharedArrayBufferLocal,
                        Maybe<u32>,
                        TupleSharedArrayBufferLocalMatcher,
                        function_42,
                        BuiltInDefaultValue<Maybe<u32>>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_8(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result::<
                    TupleSharedArrayBufferLocal,
                    Maybe<u32>,
                    TupleSharedArrayBufferLocalMatcher,
                    function_42,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_8(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action::<
                    TupleSharedArrayBufferLocal,
                    Maybe<u32>,
                    TupleSharedArrayBufferLocalMatcher,
                    function_42,
                    BuiltInDefaultValue<Maybe<u32>>,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_8(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result::<
                TupleSharedArrayBufferLocal,
                Maybe<u32>,
                TupleSharedArrayBufferLocalMatcher,
                function_42,
            >(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            )
        }
    }

    pub unsafe fn invoke_with_isolate_4(this: *mut Self, args: *mut tuple<*mut Isolate>) -> MaybeLocal<Object> {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple<*mut Isolate>,
                        MaybeLocal<Object>,
                        tuple<Matcher<*mut Isolate>>,
                        function_43,
                        BuiltInDefaultValue<MaybeLocal<Object>>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_9(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result::<
                    tuple<*mut Isolate>,
                    MaybeLocal<Object>,
                    tuple<Matcher<*mut Isolate>>,
                    function_43,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_9(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action::<
                    tuple<*mut Isolate>,
                    MaybeLocal<Object>,
                    tuple<Matcher<*mut Isolate>>,
                    function_43,
                    BuiltInDefaultValue<MaybeLocal<Object>>,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_9(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result::<
                tuple<*mut Isolate>,
                MaybeLocal<Object>,
                tuple<Matcher<*mut Isolate>>,
                function_43,
            >(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            )
        }
    }

    pub unsafe fn invoke_with_isolate_5(
        this: *mut Self,
        args: *mut tuple_2<*mut Isolate, u32>,
    ) -> MaybeLocal<SharedArrayBuffer> {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple_2<*mut Isolate, u32>,
                        MaybeLocal<SharedArrayBuffer>,
                        TupleU32Matcher,
                        function_44,
                        BuiltInDefaultValue<MaybeLocal<SharedArrayBuffer>>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_10(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result::<
                    tuple_2<*mut Isolate, u32>,
                    MaybeLocal<SharedArrayBuffer>,
                    TupleU32Matcher,
                    function_44,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_10(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action::<
                    tuple_2<*mut Isolate, u32>,
                    MaybeLocal<SharedArrayBuffer>,
                    TupleU32Matcher,
                    function_44,
                    BuiltInDefaultValue<MaybeLocal<SharedArrayBuffer>>,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_10(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result::<
                tuple_2<*mut Isolate, u32>,
                MaybeLocal<SharedArrayBuffer>,
                TupleU32Matcher,
                function_44,
            >(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            )
        }
    }

    pub unsafe fn invoke_with_node(this: *mut Self, args: *mut tuple<*mut Node>) -> Reduction {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action::<
                        tuple<*mut Node>,
                        Reduction,
                        tuple<Matcher<*mut Node>>,
                        function_3<*mut Node, Reduction>,
                        BuiltInDefaultValue<Reduction>,
                    >(this, args, t_2.live())
                };
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_11(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result::<
                    tuple<*mut Node>,
                    Reduction,
                    tuple<Matcher<*mut Node>>,
                    function_3<*mut Node, Reduction>,
                >(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                )
            };
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_11(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action::<
                    tuple<*mut Node>,
                    Reduction,
                    tuple<Matcher<*mut Node>>,
                    function_3<*mut Node, Reduction>,
                    BuiltInDefaultValue<Reduction>,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            };
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_11(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result::<
                tuple<*mut Node>,
                Reduction,
                tuple<Matcher<*mut Node>>,
                function_3<*mut Node, Reduction>,
            >(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            )
        }
    }

    pub unsafe fn invoke_with_tuple_5(this: *mut Self, args: *mut tuple_5) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple_move::<tuple_5, tuple_5, function_6>(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_12(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_void::<tuple_5, ()>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_12(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_tuple_move::<tuple_5, tuple_5, function_6>(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_12(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_void::<tuple_5, ()>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
        }
    }

    pub unsafe fn invoke_with_embedder_stack_state(this: *mut Self, args: *mut tuple<EmbedderStackState>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple_move::<
                        tuple<EmbedderStackState>,
                        tuple<Matcher<EmbedderStackState>>,
                        function<*const __policy_storage, i32>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_13(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_void::<tuple<EmbedderStackState>, i32>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_13(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_tuple_move::<
                    tuple<EmbedderStackState>,
                    tuple<Matcher<EmbedderStackState>>,
                    function<*const __policy_storage, i32>,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_13(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_void::<tuple<EmbedderStackState>, i32>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
        }
    }

    pub unsafe fn invoke_with_gc_config(this: *mut Self, args: *mut tuple<GCConfig>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple_move::<
                        tuple<GCConfig>,
                        tuple<Matcher<GCConfig>>,
                        function<*const __policy_storage, *mut GCConfig>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_14(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_void::<tuple<GCConfig>, *mut GCConfig>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_14(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_tuple_move::<
                    tuple<GCConfig>,
                    tuple<Matcher<GCConfig>>,
                    function<*const __policy_storage, *mut GCConfig>,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_14(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_void::<tuple<GCConfig>, *mut GCConfig>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
        }
    }

    pub unsafe fn invoke_with_f64(this: *mut Self, args: *mut tuple<f64>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple_move::<
                        tuple<f64>,
                        tuple<Matcher<f64>>,
                        function<*const __policy_storage, f64>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_15(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_void::<tuple<f64>, f64>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_15(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_tuple_move::<
                    tuple<f64>,
                    tuple<Matcher<f64>>,
                    function<*const __policy_storage, f64>,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_15(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_void::<tuple<f64>, f64>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
        }
    }

    pub unsafe fn invoke_with_idle_task(this: *mut Self, args: *mut tuple_2<UniquePtrIdleTask, *const SourceLocation>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_unique_ptr_tuple_move::<
                        tuple_2<UniquePtrIdleTask, *const SourceLocation>,
                        TupleSourceLocationIdleTask,
                        function_76,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_16(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_void::<tuple_2<UniquePtrIdleTask, *const SourceLocation>, ()>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_16(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_unique_ptr_tuple_move::<
                    tuple_2<UniquePtrIdleTask, *const SourceLocation>,
                    TupleSourceLocationIdleTask,
                    function_76,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_16(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_void::<tuple_2<UniquePtrIdleTask, *const SourceLocation>, ()>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
        }
    }

    pub unsafe fn invoke_with_task(this: *mut Self, args: *mut tuple_2<UniquePtrTask, *const SourceLocation>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_unique_ptr_tuple_move::<
                        tuple_2<UniquePtrTask, *const SourceLocation>,
                        TupleSourceLocationTask,
                        function_77,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_17(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_void::<tuple_2<UniquePtrTask, *const SourceLocation>, ()>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_17(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_unique_ptr_tuple_move::<
                    tuple_2<UniquePtrTask, *const SourceLocation>,
                    TupleSourceLocationTask,
                    function_77,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_17(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_void::<tuple_2<UniquePtrTask, *const SourceLocation>, ()>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
        }
    }

    pub unsafe fn invoke_with_task_2(this: *mut Self, args: *mut TupleF64Task) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_unique_ptr_tuple_move::<TupleF64Task, TupleF64Matcher, function_78>(
                        this,
                        args,
                        t_2.live(),
                    );
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_18(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_void::<TupleF64Task, ()>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_18(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_unique_ptr_tuple_move::<TupleF64Task, TupleF64Matcher, function_78>(
                    this,
                    untyped_action,
                    args,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
            }
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_18(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_void::<TupleF64Task, ()>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
        }
    }

    pub unsafe fn invoke_with_usize(this: *mut Self, args: *mut tuple<usize>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple_move::<
                        tuple<usize>,
                        tuple<Matcher<usize>>,
                        function<*const __policy_storage, usize>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_19(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_void::<tuple<usize>, usize>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_19(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_tuple_move::<
                    tuple<usize>,
                    tuple<Matcher<usize>>,
                    function<*const __policy_storage, usize>,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_19(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_void::<tuple<usize>, usize>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
        }
    }

    pub unsafe fn invoke_with_node_2(this: *mut Self, args: *mut tuple<*mut Node>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple_move::<
                        tuple<*mut Node>,
                        tuple<Matcher<*mut Node>>,
                        function<*const __policy_storage, *mut Node>,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_20(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_void::<tuple<*mut Node>, *mut Node>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_20(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_tuple_move::<
                    tuple<*mut Node>,
                    tuple<Matcher<*mut Node>>,
                    function<*const __policy_storage, *mut Node>,
                >(this, untyped_action, args, {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_20(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_void::<tuple<*mut Node>, *mut Node>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
        }
    }

    pub unsafe fn invoke_with_node_3(this: *mut Self, args: *mut tuple_2<*mut Node, *mut Node>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple_move::<
                        tuple_2<*mut Node, *mut Node>,
                        TupleNodePtrMatcher,
                        function_111,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_21(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_void::<tuple_2<*mut Node, *mut Node>, ()>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_21(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_tuple_move::<tuple_2<*mut Node, *mut Node>, TupleNodePtrMatcher, function_111>(
                    this,
                    untyped_action,
                    args,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
            }
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_21(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_void::<tuple_2<*mut Node, *mut Node>, ()>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
        }
    }

    pub unsafe fn invoke_with_node_4(this: *mut Self, args: *mut TupleNodePtrNodeU32) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple_move::<TupleNodePtrNodeU32, TupleNodePtrMatcherU32, function_112>(
                        this,
                        args,
                        t_2.live(),
                    );
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_22(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_void::<TupleNodePtrNodeU32, ()>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_22(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_tuple_move::<TupleNodePtrNodeU32, TupleNodePtrMatcherU32, function_112>(
                    this,
                    untyped_action,
                    args,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
            }
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_22(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_void::<TupleNodePtrNodeU32, ()>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
        }
    }

    pub unsafe fn invoke_with_node_5(this: *mut Self, args: *mut TupleNodePtrNodeNode_3) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations) == 0 {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"Function call: ".as_ptr(), {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    Self::perform_default_action_tuple_move::<
                        TupleNodePtrNodeNode_3,
                        TupleNodePtrMatcherNode,
                        function_113,
                    >(this, args, t_2.live());
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = basic_stringstream::construct());
            Self::untyped_describe_uninteresting_call_23(
                this,
                args as *const rt::c_void,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_and_print_result_void::<TupleNodePtrNodeNode_3, ()>(
                    this,
                    std::ptr::null::<rt::c_void>(),
                    args,
                    {
                        basic_stringstream::str(t.p(), ss);
                        t.live()
                    },
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = basic_stringstream::construct());
        rt::object!(why = basic_stringstream::construct());
        rt::object!(loc = basic_stringstream::construct());
        let mut untyped_action: *const rt::c_void = std::ptr::null::<rt::c_void>();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = Self::untyped_find_matching_expectation_23(
            this,
            args as *const rt::c_void,
            &raw mut untyped_action,
            &raw mut is_excessive,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            (why as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            {
                rt::temp!(t, basic_string<i8>);
                Self::perform_action_tuple_move::<TupleNodePtrNodeNode_3, TupleNodePtrMatcherNode, function_113>(
                    this,
                    untyped_action,
                    args,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
            }
            return;
        }
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"    Function call: ".as_ptr(),
            ),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        Self::untyped_print_args_23(
            this,
            args as *const rt::c_void,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            ExpectationBase::describe_location_to(
                untyped_expectation,
                (loc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t, basic_string<i8>);
            Self::perform_action_and_print_result_void::<TupleNodePtrNodeNode_3, ()>(
                this,
                untyped_action,
                args,
                {
                    basic_stringstream::str(t.p(), ss);
                    t.live()
                },
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
        }
    }
}

/// class FunctionMocker
pub static FUNCTION_MOCKER_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy,
        delete: |p0| unsafe {
            FunctionMocker::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation,
        untyped_print_args: FunctionMocker::untyped_print_args,
    },
},));

pub static FUNCTION_MOCKER_2_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_2,
        delete: |p0| unsafe {
            FunctionMocker::destroy_2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_2,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_2,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_2,
        untyped_print_args: FunctionMocker::untyped_print_args_2,
    },
},));

pub static FUNCTION_MOCKER_3_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_3,
        delete: |p0| unsafe {
            FunctionMocker::destroy_3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_3,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_3,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_3,
        untyped_print_args: FunctionMocker::untyped_print_args_3,
    },
},));

pub static FUNCTION_MOCKER_4_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_4,
        delete: |p0| unsafe {
            FunctionMocker::destroy_4(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_4,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_4,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_4,
        untyped_print_args: FunctionMocker::untyped_print_args_4,
    },
},));

pub static FUNCTION_MOCKER_5_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_5,
        delete: |p0| unsafe {
            FunctionMocker::destroy_5(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_5,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_5,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_5,
        untyped_print_args: FunctionMocker::untyped_print_args_5,
    },
},));

pub static FUNCTION_MOCKER_6_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_6,
        delete: |p0| unsafe {
            FunctionMocker::destroy_6(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_6,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_6,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_6,
        untyped_print_args: FunctionMocker::untyped_print_args_6,
    },
},));

pub static FUNCTION_MOCKER_7_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_7,
        delete: |p0| unsafe {
            FunctionMocker::destroy_7(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_7,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_7,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_7,
        untyped_print_args: FunctionMocker::untyped_print_args_7,
    },
},));

pub static FUNCTION_MOCKER_8_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_8,
        delete: |p0| unsafe {
            FunctionMocker::destroy_8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_8,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_8,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_8,
        untyped_print_args: FunctionMocker::untyped_print_args_8,
    },
},));

pub static FUNCTION_MOCKER_9_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_9,
        delete: |p0| unsafe {
            FunctionMocker::destroy_9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_9,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_9,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_9,
        untyped_print_args: FunctionMocker::untyped_print_args_9,
    },
},));

pub static FUNCTION_MOCKER_10_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_10,
        delete: |p0| unsafe {
            FunctionMocker::destroy_10(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_10,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_10,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_10,
        untyped_print_args: FunctionMocker::untyped_print_args_10,
    },
},));

pub static FUNCTION_MOCKER_11_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_11,
        delete: |p0| unsafe {
            FunctionMocker::destroy_11(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_11,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_11,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_11,
        untyped_print_args: FunctionMocker::untyped_print_args_11,
    },
},));

pub static FUNCTION_MOCKER_12_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_12,
        delete: |p0| unsafe {
            FunctionMocker::destroy_12(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_12,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_12,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_12,
        untyped_print_args: FunctionMocker::untyped_print_args_12,
    },
},));

pub static FUNCTION_MOCKER_13_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_13,
        delete: |p0| unsafe {
            FunctionMocker::destroy_13(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_13,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_13,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_13,
        untyped_print_args: FunctionMocker::untyped_print_args_13,
    },
},));

pub static FUNCTION_MOCKER_14_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_14,
        delete: |p0| unsafe {
            FunctionMocker::destroy_14(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_14,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_14,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_14,
        untyped_print_args: FunctionMocker::untyped_print_args_14,
    },
},));

pub static FUNCTION_MOCKER_15_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_15,
        delete: |p0| unsafe {
            FunctionMocker::destroy_15(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_15,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_15,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_15,
        untyped_print_args: FunctionMocker::untyped_print_args_15,
    },
},));

pub static FUNCTION_MOCKER_16_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_16,
        delete: |p0| unsafe {
            FunctionMocker::destroy_16(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_16,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_16,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_16,
        untyped_print_args: FunctionMocker::untyped_print_args_16,
    },
},));

pub static FUNCTION_MOCKER_17_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_17,
        delete: |p0| unsafe {
            FunctionMocker::destroy_17(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_17,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_17,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_17,
        untyped_print_args: FunctionMocker::untyped_print_args_17,
    },
},));

pub static FUNCTION_MOCKER_18_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_18,
        delete: |p0| unsafe {
            FunctionMocker::destroy_18(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_18,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_18,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_18,
        untyped_print_args: FunctionMocker::untyped_print_args_18,
    },
},));

pub static FUNCTION_MOCKER_19_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_19,
        delete: |p0| unsafe {
            FunctionMocker::destroy_19(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_19,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_19,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_19,
        untyped_print_args: FunctionMocker::untyped_print_args_19,
    },
},));

pub static FUNCTION_MOCKER_20_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_20,
        delete: |p0| unsafe {
            FunctionMocker::destroy_20(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_20,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_20,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_20,
        untyped_print_args: FunctionMocker::untyped_print_args_20,
    },
},));

pub static FUNCTION_MOCKER_21_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_21,
        delete: |p0| unsafe {
            FunctionMocker::destroy_21(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_21,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_21,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_21,
        untyped_print_args: FunctionMocker::untyped_print_args_21,
    },
},));

pub static FUNCTION_MOCKER_22_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_22,
        delete: |p0| unsafe {
            FunctionMocker::destroy_22(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_22,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_22,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_22,
        untyped_print_args: FunctionMocker::untyped_print_args_22,
    },
},));

pub static FUNCTION_MOCKER_23_VTABLE: rt::Const<(rt::VTable<FunctionMocker_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionMocker_2 {
        destroy: FunctionMocker::destroy_23,
        delete: |p0| unsafe {
            FunctionMocker::destroy_23(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_default_actions_locked: FunctionMocker::clear_default_actions_locked_23,
        untyped_describe_uninteresting_call: FunctionMocker::untyped_describe_uninteresting_call_23,
        untyped_find_matching_expectation: FunctionMocker::untyped_find_matching_expectation_23,
        untyped_print_args: FunctionMocker::untyped_print_args_23,
    },
},));
