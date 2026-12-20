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

use crate::include::v8_maybe;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, NewWithZone};
use crate::include::v8_object::Object;
use crate::include::v8_platform::{IdleTask, Task};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional;
use crate::lib::functional::{
    ConstructTestBodyClosureStdFunctionAdaptor, ConstructTestBodyClosureStdFunctionAdaptor_2, Destroy_4, Destroy_5,
    Destroy_6, NewCopyTestBodyClosure, NewCopy_3, NewCopy_4, NewMoveActionAdaptor, NewMove_2, NewMove_4, New_2, New_5,
    ToBool, __policy_func, __policy_storage, function, function_2, function_3, function_4, function_5, function_6,
    function_7, function_9,
};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_ptr, ne_wrap_iter, reverse_iterator};
use crate::lib::memory::{
    ConstructWithAString, Delete, NewWithPMockTaskRunner, __allocation_guard, __shared_ptr_emplace,
    __shared_ptr_pointer, allocator, default_delete, eq_shared_ptr, make_shared, shared_ptr,
    shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::SetExpectation;
use crate::lib::sstream::stringstream;
use crate::lib::string::{add, add_copy_copy_str, add_str_string, string};
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::tuple::{
    TupleMatcher, TupleMatcherMatcher, __tuple_impl, make_tuple_3, make_tuple_move, tuple, tuple_0, tuple_1_2,
    tuple_1_4, tuple_2, tuple_4,
};
use crate::lib::vector::{VectorExpectationBase, vector};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::template_utils::GetOperation;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::copies::lib::tuple::make_tuple;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithU;
use crate::third_party::googletest::src::googlemock::include::gmock::{gmock_actions, gmock_matchers};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, Apply, Assign, AssignFn, BuiltInDefaultValue, BuiltInDefaultValueBool, DefaultValue, DefaultValueVoid,
    Exists, IsSet, OnceAction,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::Cardinality;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, ExplainMatchFailuresTo, TuplePrefix, TuplePrefix0, explain_match_failure_tuple_to,
    print_if_not_empty, tuple_matches,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    LogSeverity, WithoutMatchers, assert_, expect,
};
use crate::third_party::googletest::src::googlemock::src::gmock_cardinalities::{at_least, exactly};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::log;
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::{
    G_GMOCK_IMPLICIT_SEQUENCE, G_GMOCK_MUTEX, log_with_location, report_uninteresting_call,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, Matcher, MatcherBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    PrintTupleTo, UniversalPrinter, universal_print_tuple, universal_print_tuple_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    DefaultValueHolderFactory, GTestMutexLock, Mutex, MutexBase, ThreadLocal,
};
use crate::third_party::googletest::src::googletest::src::gtest_port::format_file_location;
#[cfg(feature = "unittests")]
use crate::lib::functional::{function_17, function_18, function_29, function_30, function_31};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleIdleTask, TupleIsolateLocal, TupleIsolateMatcherObject, TupleIsolateMatcherSharedArrayBuffer,
    TupleNodeMatcherNode, TupleNodeMatcherU32, TupleTask, TupleTaskMatcherF64, TupleTaskMatcherSourceLocation,
    TupleUniquePtr,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::print_as_action_result_bool;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::Action_2;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{StringMatchResultListener, a};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    universal_print_isolate, universal_print_unique_ptr,
};
use rt::offset_of;

/// Abstract base class of FunctionMocker.  This is the
/// type-agnostic part of the function mocker interface.  Its pure
/// virtual methods are implemented by FunctionMocker.
/// class UntypedFunctionMockerBase
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFunctionMockerBase {
    pub vptr: *const rt::Table,
    /// Address of the mock object this mock method belongs to.  Only
    /// valid after this mock method has been called or
    /// ON_CALL/EXPECT_CALL has been invoked on it.
    /// Protected by g_gmock_mutex.
    pub mock_obj: *const rt::c_void,
    /// Name of the function being mocked.  Only valid after this mock
    /// method has been called.
    /// Protected by g_gmock_mutex.
    pub name: *const i8,
    /// All default action specs for this function mocker.
    pub untyped_on_call_specs: vector<*const rt::c_void, allocator<*const rt::c_void>>,
    /// All expectations for this function mocker.
    ///
    /// It's undefined behavior to interleave expectations (EXPECT_CALLs
    /// or ON_CALLs) and mock function calls.  Also, the order of
    /// expectations is important.  Therefore it's a logic race condition
    /// to read/write untyped_expectations concurrently.  In order for
    /// tools like tsan to catch concurrent read/write accesses to
    /// untyped_expectations, we deliberately leave accesses to it
    /// unprotected.
    pub untyped_expectations: VectorExpectationBase,
}

impl UntypedFunctionMockerBase {
    /// Clears the ON_CALL()s set on this mock function.
    #[inline(always)]
    pub unsafe fn clear_default_actions_locked(this: *mut Self) {
        ((**(this as *const *const UntypedFunctionMockerBaseVtable)).clear_default_actions_locked)(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFunctionMockerBaseVtable {
    pub destroy: unsafe fn(*mut UntypedFunctionMockerBase),
    pub delete: unsafe fn(*mut UntypedFunctionMockerBase),
    pub clear_default_actions_locked: unsafe fn(*mut UntypedFunctionMockerBase),
    pub untyped_describe_uninteresting_call:
        unsafe fn(*const UntypedFunctionMockerBase, *const rt::c_void, *mut ostream),
    pub untyped_find_matching_expectation: unsafe fn(
        *mut UntypedFunctionMockerBase,
        *const rt::c_void,
        *mut *const rt::c_void,
        *mut bool,
        *mut ostream,
        *mut ostream,
    ) -> *const ExpectationBase,
    pub untyped_print_args: unsafe fn(*const UntypedFunctionMockerBase, *const rt::c_void, *mut ostream),
}

pub static UNTYPED_FUNCTION_MOCKER_BASE_VTABLE: rt::Const<(rt::VTable<UntypedFunctionMockerBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UntypedFunctionMockerBaseVtable {
            destroy: UntypedFunctionMockerBase::destroy,
            delete: |p0| unsafe {
                UntypedFunctionMockerBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            clear_default_actions_locked: |p0| rt::pure_virtual(),
            untyped_describe_uninteresting_call: |p0, p1, p2| rt::pure_virtual(),
            untyped_find_matching_expectation: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            untyped_print_args: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

/// Untyped base class for OnCallSpec<F>.
/// class UntypedOnCallSpecBase
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedOnCallSpecBase {
    pub file: *const i8,
    pub line: i32,
    /// The last clause in the ON_CALL() statement as seen so far.
    /// Initially kNone and changes as the statement is parsed.
    pub last_clause: UntypedOnCallSpecBaseClause,
}

/// Gives each clause in the ON_CALL() statement a name.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UntypedOnCallSpecBaseClause {
    /// Do not change the order of the enum members!  The run-time
    /// syntax checking relies on it.
    None,
    With,
    WillByDefault,
}

impl UntypedOnCallSpecBase {
    /// The arguments are the location of the ON_CALL() statement.
    #[inline]
    pub unsafe fn new(a_file: *const i8, a_line: i32) -> Self {
        Self { file: a_file, line: a_line, last_clause: UntypedOnCallSpecBaseClause::None }
    }

    /// Where in the source file was the default action spec defined?
    #[inline]
    pub unsafe fn file(self) -> *const i8 { self.file }

    #[inline]
    pub unsafe fn line(self) -> i32 { self.line }

    /// Asserts that the ON_CALL() statement has a certain property.
    #[inline]
    pub unsafe fn assert_spec_property(self, property: bool, failure_message: *const string) {
        assert_(property, self.file, self.line, failure_message);
    }

    /// Expects that the ON_CALL() statement has a certain property.
    #[inline]
    pub unsafe fn expect_spec_property(self, property: bool, failure_message: *const string) {
        expect(property, self.file, self.line, failure_message);
    }
}

/// This template class implements an ON_CALL spec.
/// class OnCallSpec
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnCallSpec<T, U, V> {
    pub base: UntypedOnCallSpecBase,
    /// The information in statement
    ///
    ///   ON_CALL(mock_object, Method(matchers))
    ///       .With(multi-argument-matcher)
    ///       .will_by_default(action);
    ///
    /// is recorded in the data members like this:
    ///
    ///   source file that contains the statement => file
    ///   line number of the statement            => line
    ///   matchers                                => matchers
    ///   multi-argument-matcher                  => extra_matcher
    ///   action                                  => action
    pub matchers: T,
    pub extra_matcher: Matcher<*const U, U>,
    pub action: Action<V>,
}

pub type OnCallSpec_2 =
    OnCallSpec<TupleMatcher<Matcher<*mut Isolate>>, tuple_1_2<*mut Isolate>, function_3<*mut Isolate>>;

impl<T: Copy, U: Copy, V: Copy> OnCallSpec<T, U, V> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        V: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        Matcher<*const U, U>: Destroy_2,
        T: Destroy_3,
    {
        Action::<V>::destroy(&raw mut (*this).action);
        <Matcher<*const U, U> as Destroy_2>::destroy(&raw mut (*this).extra_matcher);
        <T as Destroy_3>::destroy(&raw mut (*this).matchers);
    }

    /// Constructs an OnCallSpec object from the information inside
    /// the parenthesis of an ON_CALL() statement.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, a_file: *const i8, a_line: i32, matchers: *const T)
    where
        T: NewWithZone<*const T, (), false, (), (), false>,
        Matcher<*const U, U>: gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>,
        V: gmock_actions::New,
    {
        *(this as *mut UntypedOnCallSpecBase) = UntypedOnCallSpecBase::new(a_file, a_line);
        (*this).matchers = <T as NewWithZone<*const T, (), false, (), (), false>>::new(matchers);
        a::<*const U, U>(&raw mut (*this).extra_matcher);
        (*this).action = Action::<V>::new();
    }

    /// Implements the .will_by_default() clause.
    #[inline]
    pub unsafe fn will_by_default(this: *mut Self, action: *const Action<V>) -> *mut Self
    where
        V: ToBool + AssignFn,
    {
        {
            rt::temp!(t, string);
            let a = ((*this).base.last_clause as i32) < UntypedOnCallSpecBaseClause::WillByDefault as i32;
            *t.p() = string::with_s(
                c".WillByDefault() must appear exactly once in an ON_CALL().".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let a_2 = t.live() as *const string;
            (*this).base.expect_spec_property(a, a_2);
        }
        (*this).base.last_clause = UntypedOnCallSpecBaseClause::WillByDefault;
        {
            rt::temp!(t, string);
            let a = !Action::<V>::is_do_default(action);
            *t.p() = string::with_s(c"DoDefault() cannot be used in ON_CALL().".as_ptr(), rt::zeroed!(allocator<i8>));
            let a_2 = t.live() as *const string;
            (*this).base.expect_spec_property(a, a_2);
        }
        Action::<V>::assign(&raw mut (*this).action, action);
        this
    }

    /// Returns true if and only if the given arguments match the matchers.
    #[inline]
    pub unsafe fn matches<
        const N: usize,
        W: Copy,
        X: Copy,
        Y: Copy,
        const M: usize,
        Z: Copy,
        T2: Copy,
        const K: usize,
        const L: usize,
    >(
        this: *const Self,
        args: *const U,
    ) -> bool
    where
        TuplePrefix<N>: gmock_matchers::Matches<*const T, *const U, T, U, W, X, Y, M, Z, T2, K, L>,
    {
        tuple_matches::<*const T, *const U, TuplePrefix<N>, T, U, W, X, Y, M, Z, T2, K, L>(
            &raw const (*this).matchers,
            args,
        ) && MatcherBase::<*const U, U>::matches(&raw const (*this).extra_matcher.base, args)
    }

    /// Returns the action specified by the user.
    #[inline]
    pub unsafe fn get_action(this: *const Self) -> *const Action<V> {
        {
            rt::temp!(t, string);
            let a = matches!((*this).base.last_clause, UntypedOnCallSpecBaseClause::WillByDefault);
            *t.p() = string::with_s(
                c".WillByDefault() must appear exactly once in an ON_CALL().".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let a_2 = t.live() as *const string;
            (*this).base.assert_spec_property(a, a_2);
        }
        &raw const (*this).action
    }
}

#[cfg(feature = "unittests")]
pub type OnCallSpec_3 = OnCallSpec<
    TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>,
    TupleFnFunctionRef,
    function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>,
>;

impl<T: Copy> OnCallSpec<tuple_0, tuple_0, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        Action::<T>::destroy(&raw mut (*this).action);
        Matcher::<*const tuple_0, tuple_0>::destroy_tuple(&raw mut (*this).extra_matcher);
    }

    #[inline]
    pub unsafe fn matches_tuple(this: *const Self, args: *const tuple_0) -> bool {
        tuple_matches::<tuple_0, tuple_0, TuplePrefix0, tuple_0, tuple_0, (), (), (), 0, (), (), 0, 0>(
            (*this).matchers,
            *args,
        ) && MatcherBase::<*const tuple_0, tuple_0>::matches(&raw const (*this).extra_matcher.base, args)
    }
}

pub type OnCallSpec_4 = OnCallSpec<tuple_0, tuple_0, function_2<optional<EmbedderStackState>>>;

pub type OnCallSpec_5 = OnCallSpec<tuple_0, tuple_0, function_2<optional<i32>>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_6 = OnCallSpec<TupleIsolateMatcherObject, TupleIsolateLocal<Local<Object>>, function_17>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_7 =
    OnCallSpec<TupleIsolateMatcherSharedArrayBuffer, TupleIsolateLocal<Local<SharedArrayBuffer>>, function_18>;

pub type OnCallSpec_8 = OnCallSpec<
    TupleMatcher<Matcher<*mut Isolate>>,
    tuple_1_2<*mut Isolate>,
    function_3<*mut Isolate, MaybeLocal<Object>>,
>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_9 = OnCallSpec<
    TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
    TupleIsolateU32,
    function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
>;

pub type OnCallSpec_10 =
    OnCallSpec<TupleMatcher<Matcher<*mut Node>>, tuple_1_2<*mut Node>, function_3<*mut Node, Reduction>>;

impl<T: Copy> OnCallSpec<TupleMatcher<Matcher<*mut Node>>, tuple_1_2<*mut Node>, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        Action::<T>::destroy(&raw mut (*this).action);
        Matcher::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::destroy_node_tuple(
            &raw mut (*this).extra_matcher,
        );
        TupleMatcher::<Matcher<*mut Node>>::destroy_node(&raw mut (*this).matchers);
    }
}

#[cfg(feature = "unittests")]
pub type OnCallSpec_11 = OnCallSpec<
    TupleMatcher<Matcher<EmbedderStackState>>,
    TupleEmbedderStackState,
    function<*const __policy_storage, i32>,
>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_12 =
    OnCallSpec<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_13 = OnCallSpec<TupleMatcher<Matcher<f64>>, TupleF64, function<*const __policy_storage, f64>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_14 =
    OnCallSpec<TupleIdleTask, TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>, function_29>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_15 =
    OnCallSpec<TupleTaskMatcherSourceLocation, TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, function_30>;

pub type OnCallSpec_16 = OnCallSpec<TupleMatcher<Matcher<usize>>, tuple_1_4, function<*const __policy_storage, usize>>;

pub type OnCallSpec_17 =
    OnCallSpec<TupleMatcher<Matcher<*mut Node>>, tuple_1_2<*mut Node>, function<*const __policy_storage, *mut Node>>;

pub type OnCallSpec_18 = OnCallSpec<
    TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
    tuple_2<*mut Node, *mut Node>,
    function_5<*const __policy_storage, *mut Node, *mut Node>,
>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_19 =
    OnCallSpec<TupleNodeMatcherU32, tuple<*mut Node, *mut Node, u32>, function_7<*mut Node, *mut Node, u32>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_20 = OnCallSpec<
    TupleNodeMatcherNode,
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
>;

pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub trait Destroy_3: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(feature = "unittests")]
impl<T: Copy> Destroy
    for OnCallSpec<TupleMatcher<Matcher<*mut Isolate>>, tuple_1_2<*mut Isolate>, function_3<*mut Isolate, T>>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate) -> T>: functional::Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        OnCallSpec::<TupleMatcher<Matcher<*mut Isolate>>, tuple_1_2<*mut Isolate>, function_3<*mut Isolate, T>>::destroy(
            this,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OnCallSpec_3 as Destroy: destroy(this: *mut Self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Destroy
    for OnCallSpec<
        TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<Local<T>>>,
        TupleIsolateLocal<Local<T>>,
        function_4<*mut Isolate, *mut Local<T>, Maybe<U>>,
    >
where
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, *mut Local<T>) -> Maybe<U>>: Destroy_5,
    Matcher<*const TupleIsolateLocal<Local<T>>, TupleIsolateLocal<Local<T>>>: Destroy_2,
    __tuple_impl<Matcher<*mut Isolate>, Matcher<Local<T>>>: crate::lib::tuple::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        OnCallSpec::<
            TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<Local<T>>>,
            TupleIsolateLocal<Local<T>>,
            function_4<*mut Isolate, *mut Local<T>, Maybe<U>>,
        >::destroy(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OnCallSpec_9 as Destroy: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(OnCallSpec_11 as Destroy: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(OnCallSpec_12 as Destroy: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(OnCallSpec_13 as Destroy: destroy(this: *mut Self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy> Destroy
    for OnCallSpec<
        TupleMatcherMatcher<Matcher<unique_ptr<T, default_delete<T>>>, Matcher<*const SourceLocation, SourceLocation>>,
        TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
        function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    >
where
    __policy_func<unsafe fn(*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation)>:
        Destroy_4,
    Matcher<*const TupleUniquePtr<unique_ptr<T, default_delete<T>>>, TupleUniquePtr<unique_ptr<T, default_delete<T>>>>:
        Destroy_2,
    __tuple_impl<Matcher<unique_ptr<T, default_delete<T>>>, Matcher<*const SourceLocation, SourceLocation>>:
        crate::lib::tuple::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        OnCallSpec::<
            TupleMatcherMatcher<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<*const SourceLocation, SourceLocation>,
            >,
            TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
            function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>,
        >::destroy(this)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Destroy
    for OnCallSpec<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, U, V>>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut X, U, V)>: Destroy_6,
    MatcherBase<*const tuple<T, U, V>, tuple<T, U, V>>: gtest_matchers::Destroy_2,
    tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>: Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        OnCallSpec::<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, U, V>>::destroy(
            this,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OnCallSpec_16 as Destroy: destroy(this: *mut Self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy> Destroy for OnCallSpec<tuple_0, tuple_0, T>
where
    T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OnCallSpec::<tuple_0, tuple_0, T>::destroy_2(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Destroy for OnCallSpec<TupleMatcher<Matcher<*mut Node>>, tuple_1_2<*mut Node>, T>
where
    T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        OnCallSpec::<TupleMatcher<Matcher<*mut Node>>, tuple_1_2<*mut Node>, T>::destroy_2(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OnCallSpec_18 as Destroy: destroy(this: *mut Self) = Self::destroy_fn);
#[cfg(feature = "unittests")]
rt::forward!(OnCallSpec_20 as Destroy: destroy(this: *mut Self) = Self::destroy_fn);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> Matches<T> for OnCallSpec<TupleMatcher<Matcher<U>>, T, V>
where
    *const T: GetOperation<*const U, U>,
{
    #[inline(always)]
    unsafe fn matches(this: *const Self, args: *const T) -> bool {
        OnCallSpec::<TupleMatcher<Matcher<U>>, T, V>::matches::<1, (), (), (), 0, (), (), 0, 0>(this, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Matches<T>
    for OnCallSpec<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T, X>
where
    *const T: gmock_matchers::Get<U, 0, U, V> + gmock_matchers::Get<W, 1, U, V>,
{
    #[inline(always)]
    unsafe fn matches(this: *const Self, args: *const T) -> bool {
        OnCallSpec::<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T, X>::matches::<
            2,
            TuplePrefix<1>,
            V,
            W,
            1,
            TuplePrefix0,
            U,
            0,
            0,
        >(this, args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Matches<tuple<T, U, V>>
    for OnCallSpec<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, U, V>>
where
    TuplePrefix<3>: gmock_matchers::Matches<
            *const tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            *const tuple<T, U, V>,
            tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            tuple<T, U, V>,
            (),
            (),
            (),
            0,
            (),
            (),
            0,
            0,
        >,
{
    #[inline(always)]
    unsafe fn matches(this: *const Self, args: *const tuple<T, U, V>) -> bool {
        OnCallSpec::<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, U, V>>::matches::<
            3,
            (),
            (),
            (),
            0,
            (),
            (),
            0,
            0,
        >(this, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OnCallSpec_20 as Matches<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>: matches(this: *const Self, args: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>) -> bool = Self::matches::<4, TuplePrefix<3>, TuplePrefix<2>, TuplePrefix<1>, 3, TuplePrefix0, (), 2, 1>);

impl<T: Copy> Matches<tuple_0> for OnCallSpec<tuple_0, tuple_0, T> {
    #[inline(always)]
    unsafe fn matches(this: *const Self, args: *const tuple_0) -> bool {
        OnCallSpec::<tuple_0, tuple_0, T>::matches_tuple(this, args)
    }
}

/// Possible reactions on uninteresting calls.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallReaction {
    Allow,
    Warn,
    Fail,
}

impl CallReaction {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Fail as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Utilities for manipulating mock objects.
/// class Mock
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mock {
    pub _empty: u8,
}

// An abstract handle of an expectation.  Useful in the .After()
// clause of EXPECT_CALL() for setting the (partial) order of
// expectations.  The syntax:
//
//   Expectation e1 = EXPECT_CALL(...)...;
//   EXPECT_CALL(...).After(e1)...;
//
// sets two expectations where the latter can only be matched after
// the former has been satisfied.
//
// Notes:
//   - This class is copyable and has value semantics.
//   - Constness is shallow: a const Expectation object itself cannot
//     be modified, but the mutable methods of the ExpectationBase
//     object it references can be called via expectation_base().

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expectation {
    /// A shared_ptr that co-owns the expectation this handle references.
    pub expectation_base: shared_ptr<ExpectationBase>,
}

/// This comparator is needed for putting Expectation objects into a set.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectationLess {
    pub _empty: u8,
}

impl ExpectationLess {
    #[inline]
    pub unsafe fn call(self, lhs: *const Expectation, rhs: *const Expectation) -> bool {
        (*lhs).expectation_base.get() < (*rhs).expectation_base.get()
    }
}

impl Expectation {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { expectation_base: <shared_ptr<ExpectationBase>>::new_copy((*other).expectation_base) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        <shared_ptr<ExpectationBase>>::assign(&raw mut (*this).expectation_base, (*other).expectation_base);
        this
    }

    // The compiler-generated copy ctor and operator= work exactly as
    // intended, so we don't need to define our own.

    /// Returns true if and only if rhs references the same expectation as this
    /// object does.
    #[inline]
    pub unsafe fn eq(this: *const Self, rhs: *const Self) -> bool {
        eq_shared_ptr::<ExpectationBase>((*this).expectation_base, (*rhs).expectation_base)
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, rhs: *const Self) -> bool { !Self::eq(this, rhs) }

    /// Returns the expectation this object references.
    #[inline]
    pub unsafe fn expectation_base(this: *const Self) -> *const shared_ptr<ExpectationBase> {
        &raw const (*this).expectation_base
    }
}

impl rt::Destroy for Expectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Expectation) { Expectation::destroy(this) }
}

rt::forward!(Expectation as NewWithZone<*const Expectation, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);

/// A set of expectation handles.  Useful in the .After() clause of
/// EXPECT_CALL() for setting the (partial) order of expectations.  The
/// syntax:
///
///   ExpectationSet es;
///   es += EXPECT_CALL(...)...;
///   es += EXPECT_CALL(...)...;
///   EXPECT_CALL(...).After(es)...;
///
/// sets three expectations where the last one can only be matched
/// after the first two have both been satisfied.
///
/// This class is copyable and has value semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectationSet {
    pub expectations: SetExpectation,
}

impl ExpectationSet {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SetExpectation::destroy_3(&raw mut (*this).expectations); }

    /// Constructs an empty set.
    #[inline]
    pub unsafe fn construct(this: *mut Self) { SetExpectation::construct(&raw mut (*this).expectations); }

    /// Implements the syntax
    ///   expectation_set += EXPECT_CALL(...);
    #[inline]
    pub unsafe fn add_assign(this: *mut Self, e: *const Expectation) -> *mut Self {
        SetExpectation::insert_copy_expectation(&raw mut (*this).expectations, e);
        this
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> __tree_const_iterator<Expectation, *mut __tree_node<Expectation, Expectation>> {
        SetExpectation::begin(&raw const (*this).expectations)
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> __tree_const_iterator<Expectation, *mut __tree_node<Expectation, Expectation>> {
        SetExpectation::end(&raw const (*this).expectations)
    }
}

impl rt::Destroy for ExpectationSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectationSet) { ExpectationSet::destroy(this) }
}

/// Sequence objects are used by a user to specify the relative order
/// in which the expectations should match.  They are copyable (we rely
/// on the compiler-defined copy constructor and assignment operator).
/// class Sequence
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sequence {
    /// The last expectation in this sequence.
    pub last_expectation: shared_ptr<Expectation>,
}

impl Sequence {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<Expectation>>::destroy(&raw mut (*this).last_expectation); }

    /// Constructs an empty sequence.
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<Expectation>()) as *mut Expectation;
        Expectation::construct(p);
        Self {
            last_expectation: <shared_ptr<Expectation>>::with_p::<
                unique_ptr<Expectation, default_delete<Expectation>>,
                Expectation,
                shared_ptr_shared_ptr_default_delete<Expectation, Expectation>,
            >(p),
        }
    }
}

impl rt::Destroy for Sequence {
    #[inline(always)]
    unsafe fn destroy(this: *mut Sequence) { Sequence::destroy(this) }
}

/// An object of this type causes all EXPECT_CALL() statements
/// encountered in its scope to be put in an anonymous sequence.  The
/// work is done in the constructor and destructor.  You should only
/// create an InSequence object on the stack.
///
/// The sole purpose for this class is to support easy definition of
/// sequential expectations, e.g.
///
///   {
///     InSequence dummy;  // The name of the object doesn't matter.
///
///     // The following expectations must match in the order they appear.
///     EXPECT_CALL(a, bar())...;
///     EXPECT_CALL(a, Baz())...;
///     ...
///     EXPECT_CALL(b, Xyz())...;
///   }
///
/// You can create InSequence objects in multiple threads, as long as
/// they are used to affect different mock objects.  The idea is that
/// each thread can create and set up its own mocks as if it's the only
/// thread.  However, for clarity of your tests we recommend you to set
/// up mocks in the main thread unless you have a good reason not to do
/// so.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InSequence {
    pub sequence_created: bool,
}

impl rt::Destroy for InSequence {
    #[inline(always)]
    unsafe fn destroy(this: *mut InSequence) { InSequence::destroy(this) }
}

/// Base class for implementing expectations.
///
/// There are two reasons for having a type-agnostic base class for
/// Expectation:
///
///   1. We need to store collections of expectations of different
///   types (e.g. all pre-requisites of a particular expectation, all
///   expectations in a sequence).  Therefore these expectation objects
///   must share a common base class.
///
///   2. We can avoid binary code bloat by moving methods not depending
///   on the template argument of Expectation to the base class.
///
/// This class is internal and mustn't be used by user code directly.
/// class ExpectationBase
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectationBase {
    pub vptr: *const rt::Table,
    /// This group of fields are part of the spec and won't change after
    /// an EXPECT_CALL() statement finishes.
    /// The file that contains the expectation.
    pub file: *const i8,
    /// The line number of the expectation.
    pub line: i32,
    /// The EXPECT_CALL(...) source text.
    pub source_text: string,
    /// User-readable name for the expectation.
    pub description: string,
    /// True if and only if the cardinality is specified explicitly.
    pub cardinality_specified: bool,
    /// The cardinality of the expectation.
    pub cardinality: Cardinality,
    /// The immediate pre-requisites (i.e. expectations that must be
    /// satisfied before this expectation can be matched) of this
    /// expectation.  We use std::shared_ptr in the set because we want an
    /// Expectation object to be co-owned by its FunctionMocker and its
    /// successors.  This allows multiple mock objects to be deleted at
    /// different times.
    pub immediate_prerequisites: ExpectationSet,
    /// This group of fields are the current state of the expectation,
    /// and can change as the mock function is called.
    /// How many times this expectation has been invoked.
    pub call_count: i32,
    /// True if and only if this expectation has retired.
    pub retired: bool,
    pub untyped_actions: vector<*const rt::c_void, allocator<*const rt::c_void>>,
    pub extra_matcher_specified: bool,
    /// True if a will_repeatedly() was specified.
    pub repeated_action_specified: bool,
    pub retires_on_saturation: bool,
    pub last_clause: ExpectationBaseClause,
    /// Under mutex.
    pub action_count_checked: bool,
    /// Protects action_count_checked.
    pub mutex: Mutex,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExpectationBaseClause {
    /// Don't change the order of the enum members!
    None,
    With,
    Times,
    InSequence,
    After,
    WillOnce,
    WillRepeatedly,
    RetiresOnSaturation,
}

impl ExpectationBase {
    /// Where in the source file was the expectation spec defined?
    #[inline]
    pub unsafe fn file(this: *const Self) -> *const i8 { (*this).file }

    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 { (*this).line }

    #[inline]
    pub unsafe fn source_text(this: *const Self) -> *const i8 { string::c_str(&raw const (*this).source_text) }

    /// Returns the cardinality specified in the expectation spec.
    #[inline]
    pub unsafe fn cardinality(this: *const Self) -> *const Cardinality { &raw const (*this).cardinality }

    /// Describes the source file location of this expectation.
    #[inline]
    pub unsafe fn describe_location_to(this: *const Self, os: *mut ostream) {
        {
            rt::temp!(t, string);
            format_file_location(t.p(), Self::file(this), Self::line(this));
            print_str(print_string(os, t.live()), c" ".as_ptr());
        }
    }

    /// If this mock method has an extra matcher (i.e. .With(matcher)),
    /// describes it to the ostream.
    #[inline(always)]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut ostream) {
        ((**(this as *const *const ExpectationBaseVtable)).maybe_describe_extra_matcher_to)(this, os)
    }

    /// Expects that the EXPECT_CALL() statement has the given property.
    #[inline]
    pub unsafe fn expect_spec_property(this: *const Self, property: bool, failure_message: *const string) {
        expect(property, (*this).file, (*this).line, failure_message);
    }

    /// Returns true if and only if the user specified the cardinality
    /// explicitly using a .times().
    #[inline]
    pub unsafe fn cardinality_specified(this: *const Self) -> bool { (*this).cardinality_specified }

    /// Sets the cardinality of this expectation spec.
    #[inline]
    pub unsafe fn set_cardinality(this: *mut Self, a_cardinality: Cardinality) {
        Cardinality::assign(&raw mut (*this).cardinality, a_cardinality);
    }

    /// Returns true if and only if this expectation is retired.
    #[inline]
    pub unsafe fn is_retired(this: *const Self) -> bool {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        (*this).retired
    }

    /// Retires this expectation.
    #[inline]
    pub unsafe fn retire(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        (*this).retired = true;
    }

    /// Returns a human-readable description of this expectation.
    /// Do not rely on this for correctness. It is only for human readability.
    #[inline]
    pub unsafe fn get_description(this: *const Self) -> *const string { &raw const (*this).description }

    /// Returns true if and only if this expectation is satisfied.
    #[inline]
    pub unsafe fn is_satisfied(this: *const Self) -> bool {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        (*Self::cardinality(this)).is_satisfied_by_call_count((*this).call_count)
    }

    /// Returns true if and only if this expectation is saturated.
    #[inline]
    pub unsafe fn is_saturated(this: *const Self) -> bool {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        (*Self::cardinality(this)).is_saturated_by_call_count((*this).call_count)
    }

    /// Returns true if and only if this expectation is over-saturated.
    #[inline]
    pub unsafe fn is_over_saturated(this: *const Self) -> bool {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        Cardinality::is_over_saturated_by_call_count(Self::cardinality(this), (*this).call_count)
    }

    /// Returns the number this expectation has been invoked.
    #[inline]
    pub unsafe fn call_count(this: *const Self) -> i32 {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        (*this).call_count
    }

    /// Increments the number this expectation has been invoked.
    #[inline]
    pub unsafe fn increment_call_count(this: *mut Self) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        (*this).call_count = (*this).call_count.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectationBaseVtable {
    pub destroy: unsafe fn(*mut ExpectationBase),
    pub delete: unsafe fn(*mut ExpectationBase),
    pub maybe_describe_extra_matcher_to: unsafe fn(*mut ExpectationBase, *mut ostream),
    pub get_handle: unsafe fn(*mut Expectation, *mut ExpectationBase),
}

pub static EXPECTATION_BASE_VTABLE: rt::Const<(rt::VTable<ExpectationBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExpectationBaseVtable {
        destroy: ExpectationBase::destroy,
        delete: |p0| unsafe {
            ExpectationBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        maybe_describe_extra_matcher_to: |p0, p1| rt::pure_virtual(),
        get_handle: |p0, p1| rt::pure_virtual(),
    },
},));

/// Implements an expectation for the given function type.
/// class TypedExpectation
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedExpectation<T, U, V> {
    pub base: ExpectationBase,
    /// All the fields below won't change once the EXPECT_CALL()
    /// statement finishes.
    pub owner: *mut FunctionMocker,
    pub matchers: T,
    pub extra_matcher: Matcher<*const U, U>,
    pub repeated_action: Action<V>,
}

pub type TypedExpectation_2 =
    TypedExpectation<TupleMatcher<Matcher<*mut Isolate>>, tuple_1_2<*mut Isolate>, function_3<*mut Isolate>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_3 = TypedExpectation<
    TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>,
    TupleFnFunctionRef,
    function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>,
>;

pub type TypedExpectation_4 = TypedExpectation<tuple_0, tuple_0, function_2<optional<EmbedderStackState>>>;

pub type TypedExpectation_5 = TypedExpectation<tuple_0, tuple_0, function_2<optional<i32>>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_6 =
    TypedExpectation<TupleIsolateMatcherObject, TupleIsolateLocal<Local<Object>>, function_17>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_7 =
    TypedExpectation<TupleIsolateMatcherSharedArrayBuffer, TupleIsolateLocal<Local<SharedArrayBuffer>>, function_18>;

pub type TypedExpectation_8 = TypedExpectation<
    TupleMatcher<Matcher<*mut Isolate>>,
    tuple_1_2<*mut Isolate>,
    function_3<*mut Isolate, MaybeLocal<Object>>,
>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_9 = TypedExpectation<
    TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
    TupleIsolateU32,
    function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
>;

pub type TypedExpectation_10 =
    TypedExpectation<TupleMatcher<Matcher<*mut Node>>, tuple_1_2<*mut Node>, function_3<*mut Node, Reduction>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_11 = TypedExpectation<
    TupleMatcher<Matcher<EmbedderStackState>>,
    TupleEmbedderStackState,
    function<*const __policy_storage, i32>,
>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_12 =
    TypedExpectation<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_13 =
    TypedExpectation<TupleMatcher<Matcher<f64>>, TupleF64, function<*const __policy_storage, f64>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_14 =
    TypedExpectation<TupleIdleTask, TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>, function_29>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_15 = TypedExpectation<
    TupleTaskMatcherSourceLocation,
    TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
    function_30,
>;

pub type TypedExpectation_16 =
    TypedExpectation<TupleMatcher<Matcher<usize>>, tuple_1_4, function<*const __policy_storage, usize>>;

pub type TypedExpectation_17 = TypedExpectation<
    TupleMatcher<Matcher<*mut Node>>,
    tuple_1_2<*mut Node>,
    function<*const __policy_storage, *mut Node>,
>;

pub type TypedExpectation_18 = TypedExpectation<
    TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
    tuple_2<*mut Node, *mut Node>,
    function_5<*const __policy_storage, *mut Node, *mut Node>,
>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_19 =
    TypedExpectation<TupleNodeMatcherU32, tuple<*mut Node, *mut Node, u32>, function_7<*mut Node, *mut Node, u32>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_20 = TypedExpectation<
    TupleNodeMatcherNode,
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
>;

/// An adaptor that turns a OneAction<F> into something compatible with
/// Action<F>. Must be called at most once.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionAdaptor<T> {
    pub once_action: shared_ptr<OnceAction<T>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, U: Copy> ActionAdaptor<function_3<*mut T, U>> {
    #[inline]
    pub unsafe fn call(self, args: *mut T) -> U {
        OnceAction::<function_3<*mut T, U>>::call(self.once_action.deref(), args)
    }
}

impl<T: Copy, U: Copy> ActionAdaptor<function_4<*mut Isolate, T, U>> {
    #[inline]
    pub unsafe fn call<V: Copy>(self, args: *mut Isolate, args_2: V) -> U
    where
        OnceAction<function_4<*mut Isolate, T, U>>: Call<V, U>,
    {
        <OnceAction<function_4<*mut Isolate, T, U>> as Call<V, U>>::call(self.once_action.deref(), args, args_2)
    }
}

impl<T: Copy> rt::Destroy for ActionAdaptor<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ActionAdaptor<T>) { ActionAdaptor::<T>::destroy(this) }
}

impl<T: Copy, U: Copy, V: Copy> TypedExpectation<T, U, V> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TypedExpectationVtable<T, U, V>)).delete)(this) }

    /// Implements the .times() clause.
    #[inline]
    pub unsafe fn times(this: *mut Self, a_cardinality: *const Cardinality) -> *mut Self {
        ExpectationBase::untyped_times(this as *mut ExpectationBase, a_cardinality);
        this
    }

    /// Implements the .times() clause.
    #[inline]
    pub unsafe fn times_i32(this: *mut Self, n: i32) -> *mut Self { Self::times(this, &rt::scoped(exactly(n)).0) }

    /// Fallback overload: accept Action<F> objects and those actions that define
    /// `operator Action<F>` but not `operator OnceAction<F>`.
    ///
    /// This is templated in order to cause the overload above to be preferred
    /// when the input is convertible to either type.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn will_once_action(this: *mut Self, action: *mut Action<V>) -> *mut Self
    where
        V: NewWithZone<*mut V, (), false, (), (), false>,
    {
        ExpectationBase::expect_spec_property(
            this as *const ExpectationBase,
            (*this).base.last_clause as i32 <= ExpectationBaseClause::WillOnce as i32,
            &rt::scoped(string::with_s(
                c".WillOnce() cannot appear after .WillRepeatedly() or .RetiresOnSaturation().".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
        (*this).base.last_clause = ExpectationBaseClause::WillOnce;
        vector::<*const rt::c_void, allocator<*const rt::c_void>>::push_back_move(
            &raw mut (*this).base.untyped_actions,
            rt::new_at(rt::operator_new(size_of::<Action<V>>()) as *mut Action<V>, Action::<V>::new_move(action))
                as *const rt::c_void,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(exactly(vector::<*const rt::c_void, allocator<*const rt::c_void>>::size(
                    &raw const (*this).base.untyped_actions,
                ) as i32))
                .0,
            );
        }
        this
    }

    /// Implements the .will_repeatedly() clause.
    #[inline]
    pub unsafe fn will_repeatedly(this: *mut Self, action: *const Action<V>) -> *mut Self
    where
        V: AssignFn,
    {
        if matches!((*this).base.last_clause, ExpectationBaseClause::WillRepeatedly) {
            ExpectationBase::expect_spec_property(
                this as *const ExpectationBase,
                false,
                &rt::scoped(string::with_s(
                    c".WillRepeatedly() cannot appear more than once in an EXPECT_CALL().".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        } else {
            ExpectationBase::expect_spec_property(
                this as *const ExpectationBase,
                ((*this).base.last_clause as i32) < ExpectationBaseClause::WillRepeatedly as i32,
                &rt::scoped(string::with_s(
                    c".WillRepeatedly() cannot appear after .RetiresOnSaturation().".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        }
        (*this).base.last_clause = ExpectationBaseClause::WillRepeatedly;
        (*this).base.repeated_action_specified = true;
        Action::<V>::assign(&raw mut (*this).repeated_action, action);
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(at_least(vector::<*const rt::c_void, allocator<*const rt::c_void>>::size(
                    &raw const (*this).base.untyped_actions,
                ) as i32))
                .0,
            );
        }
        // Now that no more action clauses can be specified, we check
        // whether their count makes sense.
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        this
    }

    /// Returns the action specified by the .will_repeatedly() clause.
    #[inline]
    pub unsafe fn repeated_action(this: *const Self) -> *const Action<V> { &raw const (*this).repeated_action }

    /// If this mock method has an extra matcher (i.e. .With(matcher)),
    /// describes it to the ostream.
    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(this: *mut Self, os: *mut ostream) {
        if (*this).base.extra_matcher_specified {
            print_str(os, c"    Expected args: ".as_ptr());
            MatcherBase::<*const U, U>::describe_to(&raw const (*this).extra_matcher.base, os);
            print_str(os, c"\n".as_ptr());
        }
    }

    // The following methods will be called only after the EXPECT_CALL()
    // statement finishes and when the current thread holds
    // g_gmock_mutex.

    /// Returns true if and only if this expectation matches the given arguments.
    #[inline]
    pub unsafe fn matches<
        const N: usize,
        W: Copy,
        X: Copy,
        Y: Copy,
        const M: usize,
        Z: Copy,
        T2: Copy,
        const K: usize,
        const L: usize,
    >(
        this: *const Self,
        args: *const U,
    ) -> bool
    where
        TuplePrefix<N>: gmock_matchers::Matches<*const T, *const U, T, U, W, X, Y, M, Z, T2, K, L>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        tuple_matches::<*const T, *const U, TuplePrefix<N>, T, U, W, X, Y, M, Z, T2, K, L>(
            &raw const (*this).matchers,
            args,
        ) && MatcherBase::<*const U, U>::matches(&raw const (*this).extra_matcher.base, args)
    }

    /// Returns true if and only if this expectation should handle the given
    /// arguments.
    #[inline]
    pub unsafe fn should_handle_arguments<
        const N: usize,
        W: Copy,
        X: Copy,
        Y: Copy,
        const M: usize,
        Z: Copy,
        T2: Copy,
        const K: usize,
        const L: usize,
    >(
        this: *const Self,
        args: *const U,
    ) -> bool
    where
        TuplePrefix<N>: gmock_matchers::Matches<*const T, *const U, T, U, W, X, Y, M, Z, T2, K, L>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no will_repeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::all_prerequisites_are_satisfied(this as *const ExpectationBase)
            && Self::matches::<N, W, X, Y, M, Z, T2, K, L>(this, args)
    }

    /// Describes the result of matching the arguments against this
    /// expectation to the given ostream.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_result_to<
        const N: usize,
        W: Copy,
        X: Copy,
        Y: Copy,
        const M: usize,
        Z: Copy,
        T2: Copy,
        const K: usize,
        const L: usize,
    >(
        this: *const Self,
        args: *const U,
        os: *mut ostream,
    ) where
        TuplePrefix<N>:
            gmock_matchers::Matches<*const T, *const U, T, U, W, X, Y, M, Z, T2, K, L> + ExplainMatchFailuresTo<T, U>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            print_str(
                print_str(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::matches::<N, W, X, Y, M, Z, T2, K, L>(this, args) {
            if !tuple_matches::<*const T, *const U, TuplePrefix<N>, T, U, W, X, Y, M, Z, T2, K, L>(
                &raw const (*this).matchers,
                args,
            ) {
                explain_match_failure_tuple_to::<T, U, N>(&raw const (*this).matchers, args, os);
            }
            rt::object!(listener = StringMatchResultListener::construct());
            if !MatcherBase::<*const U, U>::match_and_explain(
                &raw const (*this).extra_matcher.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                print_str(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const U, U>::describe_to(&raw const (*this).extra_matcher.base, os);
                print_str(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), listener);
                    print_if_not_empty(t.live(), os);
                }
                print_str(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::all_prerequisites_are_satisfied(this as *const ExpectationBase) {
            print_str(
                print_str(
                    print_str(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::object!(unsatisfied_prereqs = ExpectationSet::construct());
            ExpectationBase::find_unsatisfied_prerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while ne_tree_const_iterator::<Expectation, __tree_node<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::describe_location_to(
                    (*Expectation::expectation_base(__tree_const_iterator::<
                        Expectation,
                        *mut __tree_node<Expectation, Expectation>,
                    >::arrow(&raw const it)))
                    .arrow(),
                    os,
                );
                print_str(ostream::shl_i32(print_str(os, c"pre-requisite #".as_ptr()), i), c"\n".as_ptr());
                i = i.wrapping_add(1);
                __tree_const_iterator::<Expectation, *mut __tree_node<Expectation, Expectation>>::inc(&raw mut it);
            }
            print_str(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            print_str(os, c"The call matches the expectation.\n".as_ptr());
        }
    }

    /// Returns the action that should be taken for the current invocation.
    #[inline]
    pub unsafe fn get_current_action(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const U,
    ) -> *const Action<V>
    where
        OnCallSpec<T, U, V>: Matches<U>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        assert_(
            count >= 1,
            c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
            1186,
            &rt::scoped(string::with_s(
                c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
        let action_count =
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::size(&raw const (*this).base.untyped_actions)
                as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified && count > action_count {
            // If there is at least one will_once() and no will_repeatedly(),
            // we warn the user when the will_once() clauses ran out.
            rt::object!(ss = stringstream::construct());
            ExpectationBase::describe_location_to(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            print_str(
                print_str(
                    print_str(
                        ostream::shl_i32(
                            print_str(
                                ostream::shl_i32(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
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
            FunctionMocker::describe_default_action_to_2::<U, T, V>(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t, string);
                stringstream::str(t.p(), ss);
                log(LogSeverity::Warning, t.live(), 1);
            }
        }
        if count <= action_count {
            *vector::<*const rt::c_void, allocator<*const rt::c_void>>::index(
                &raw const (*this).base.untyped_actions,
                count.wrapping_sub(1) as usize,
            ) as *const Action<V>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn get_current_action_4(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const U,
    ) -> *const Action<V>
    where
        OnCallSpec<T, U, V>: Matches<U>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        assert_(
            count >= 1,
            c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
            1186,
            &rt::scoped(string::with_s(
                c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
        let action_count =
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::size(&raw const (*this).base.untyped_actions)
                as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified && count > action_count {
            // If there is at least one will_once() and no will_repeatedly(),
            // we warn the user when the will_once() clauses ran out.
            rt::object!(ss = stringstream::construct());
            ExpectationBase::describe_location_to(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            print_str(
                print_str(
                    print_str(
                        ostream::shl_i32(
                            print_str(
                                ostream::shl_i32(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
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
            FunctionMocker::describe_default_action_to_2::<U, T, V>(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t, string);
                stringstream::str(t.p(), ss);
                log(LogSeverity::Warning, t.live(), 1);
            }
        }
        if count <= action_count {
            *vector::<*const rt::c_void, allocator<*const rt::c_void>>::index(
                &raw const (*this).base.untyped_actions,
                count.wrapping_sub(1) as usize,
            ) as *const Action<V>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn get_current_action_2(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const U,
    ) -> *const Action<V>
    where
        OnCallSpec<T, U, V>: Matches<U>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        assert_(
            count >= 1,
            c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
            1186,
            &rt::scoped(string::with_s(
                c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
        let action_count =
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::size(&raw const (*this).base.untyped_actions)
                as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified && count > action_count {
            // If there is at least one will_once() and no will_repeatedly(),
            // we warn the user when the will_once() clauses ran out.
            rt::object!(ss = stringstream::construct());
            ExpectationBase::describe_location_to(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            print_str(
                print_str(
                    print_str(
                        ostream::shl_i32(
                            print_str(
                                ostream::shl_i32(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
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
            FunctionMocker::describe_default_action_to::<U, T, V>(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t, string);
                stringstream::str(t.p(), ss);
                log(LogSeverity::Warning, t.live(), 1);
            }
        }
        if count <= action_count {
            *vector::<*const rt::c_void, allocator<*const rt::c_void>>::index(
                &raw const (*this).base.untyped_actions,
                count.wrapping_sub(1) as usize,
            ) as *const Action<V>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn get_current_action_3(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const U,
    ) -> *const Action<V>
    where
        OnCallSpec<T, U, V>: Matches<U>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        let count = ExpectationBase::call_count(this as *const ExpectationBase);
        assert_(
            count >= 1,
            c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
            1186,
            &rt::scoped(string::with_s(
                c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
        let action_count =
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::size(&raw const (*this).base.untyped_actions)
                as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified && count > action_count {
            // If there is at least one will_once() and no will_repeatedly(),
            // we warn the user when the will_once() clauses ran out.
            rt::object!(ss = stringstream::construct());
            ExpectationBase::describe_location_to(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            print_str(
                print_str(
                    print_str(
                        ostream::shl_i32(
                            print_str(
                                ostream::shl_i32(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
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
            FunctionMocker::describe_default_action_to::<U, T, V>(
                mocker,
                args,
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            );
            {
                rt::temp!(t, string);
                stringstream::str(t.p(), ss);
                log(LogSeverity::Warning, t.live(), 1);
            }
        }
        if count <= action_count {
            *vector::<*const rt::c_void, allocator<*const rt::c_void>>::index(
                &raw const (*this).base.untyped_actions,
                count.wrapping_sub(1) as usize,
            ) as *const Action<V>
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
    pub unsafe fn get_action_for_arguments(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const U,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<V>
    where
        OnCallSpec<T, U, V>: Matches<U>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        let expectation_description = ExpectationBase::get_description(this as *const ExpectationBase);
        if ExpectationBase::is_saturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::increment_call_count(this as *mut ExpectationBase);
            print_str(what, c"Mock function ".as_ptr());
            if !string::empty(expectation_description) {
                print_str(print_string(print_str(what, c"\"".as_ptr()), expectation_description), c"\" ".as_ptr());
            }
            print_str(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::describe_default_action_to_2::<U, T, V>(mocker, args, what);
            ExpectationBase::describe_call_count_to(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<V>>();
        }
        ExpectationBase::increment_call_count(this as *mut ExpectationBase);
        ExpectationBase::retire_all_pre_requisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation && ExpectationBase::is_saturated(this as *const ExpectationBase) {
            ExpectationBase::retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        print_str(what, c"Mock function ".as_ptr());
        if !string::empty(expectation_description) {
            print_str(print_string(print_str(what, c"\"".as_ptr()), expectation_description), c"\" ".as_ptr());
        }
        print_str(
            print_str(
                print_str(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::get_current_action(this, mocker, args)
    }

    #[inline]
    pub unsafe fn get_action_for_arguments_2(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const U,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<V>
    where
        OnCallSpec<T, U, V>: Matches<U>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        let expectation_description = ExpectationBase::get_description(this as *const ExpectationBase);
        if ExpectationBase::is_saturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::increment_call_count(this as *mut ExpectationBase);
            print_str(what, c"Mock function ".as_ptr());
            if !string::empty(expectation_description) {
                print_str(print_string(print_str(what, c"\"".as_ptr()), expectation_description), c"\" ".as_ptr());
            }
            print_str(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::describe_default_action_to_2::<U, T, V>(mocker, args, what);
            ExpectationBase::describe_call_count_to(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<V>>();
        }
        ExpectationBase::increment_call_count(this as *mut ExpectationBase);
        ExpectationBase::retire_all_pre_requisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation && ExpectationBase::is_saturated(this as *const ExpectationBase) {
            ExpectationBase::retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        print_str(what, c"Mock function ".as_ptr());
        if !string::empty(expectation_description) {
            print_str(print_string(print_str(what, c"\"".as_ptr()), expectation_description), c"\" ".as_ptr());
        }
        print_str(
            print_str(
                print_str(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::get_current_action_4(this, mocker, args)
    }

    #[inline]
    pub unsafe fn get_action_for_arguments_3(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const U,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<V>
    where
        OnCallSpec<T, U, V>: Matches<U>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        let expectation_description = ExpectationBase::get_description(this as *const ExpectationBase);
        if ExpectationBase::is_saturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::increment_call_count(this as *mut ExpectationBase);
            print_str(what, c"Mock function ".as_ptr());
            if !string::empty(expectation_description) {
                print_str(print_string(print_str(what, c"\"".as_ptr()), expectation_description), c"\" ".as_ptr());
            }
            print_str(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::describe_default_action_to::<U, T, V>(mocker, args, what);
            ExpectationBase::describe_call_count_to(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<V>>();
        }
        ExpectationBase::increment_call_count(this as *mut ExpectationBase);
        ExpectationBase::retire_all_pre_requisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation && ExpectationBase::is_saturated(this as *const ExpectationBase) {
            ExpectationBase::retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        print_str(what, c"Mock function ".as_ptr());
        if !string::empty(expectation_description) {
            print_str(print_string(print_str(what, c"\"".as_ptr()), expectation_description), c"\" ".as_ptr());
        }
        print_str(
            print_str(
                print_str(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::get_current_action_2(this, mocker, args)
    }

    #[inline]
    pub unsafe fn get_action_for_arguments_4(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const U,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<V>
    where
        OnCallSpec<T, U, V>: Matches<U>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        let expectation_description = ExpectationBase::get_description(this as *const ExpectationBase);
        if ExpectationBase::is_saturated(this as *const ExpectationBase) {
            // We have an excessive call.
            ExpectationBase::increment_call_count(this as *mut ExpectationBase);
            print_str(what, c"Mock function ".as_ptr());
            if !string::empty(expectation_description) {
                print_str(print_string(print_str(what, c"\"".as_ptr()), expectation_description), c"\" ".as_ptr());
            }
            print_str(what, c"called more times than expected - ".as_ptr());
            FunctionMocker::describe_default_action_to::<U, T, V>(mocker, args, what);
            ExpectationBase::describe_call_count_to(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<V>>();
        }
        ExpectationBase::increment_call_count(this as *mut ExpectationBase);
        ExpectationBase::retire_all_pre_requisites(this as *mut ExpectationBase);
        if (*this).base.retires_on_saturation && ExpectationBase::is_saturated(this as *const ExpectationBase) {
            ExpectationBase::retire(this as *mut ExpectationBase);
        }
        // Must be done after IncrementCount()!
        print_str(what, c"Mock function ".as_ptr());
        if !string::empty(expectation_description) {
            print_str(print_string(print_str(what, c"\"".as_ptr()), expectation_description), c"\" ".as_ptr());
        }
        print_str(
            print_str(
                print_str(what, c"call matches ".as_ptr()),
                ExpectationBase::source_text(this as *const ExpectationBase),
            ),
            c"...\n".as_ptr(),
        );
        Self::get_current_action_3(this, mocker, args)
    }
}

impl<T: Copy, U: Copy> TypedExpectation<TupleMatcher<Matcher<*mut T>>, tuple_1_2<*mut T>, function_3<*mut T, U>> {
    /// Preferred, type-safe overload: consume anything that can be directly
    /// converted to a OnceAction, except for Action<F> objects themselves.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn will_once(this: *mut Self, once_action: *mut OnceAction<function_3<*mut T, U>>) -> *mut Self
    where
        function_3<*mut T, U>: rt::Destroy,
        __allocation_guard<
            allocator<__shared_ptr_emplace<OnceAction<function_3<*mut T, U>>>>,
            __shared_ptr_emplace<OnceAction<function_3<*mut T, U>>>,
        >: rt::Destroy,
        Action<function_3<*mut T, U>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
            New_2 + ConstructTestBodyClosureStdFunctionAdaptor_2<ActionAdaptor<function_3<*mut T, U>>> + NewMove_2,
        __shared_ptr_emplace<OnceAction<function_3<*mut T, U>>>: ConstructWithAString<
                OnceAction<function_3<*mut T, U>>,
                *mut OnceAction<function_3<*mut T, U>>,
                OnceAction<function_3<*mut T, U>>,
            >,
    {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a will_once action will not be called more
        // than once.
        rt::temp!(t, ActionAdaptor<function_3<*mut T, U>>);
        rt::temp!(t_2, Action<function_3<*mut T, U>>);
        Action::<function_3<*mut T, U>>::construct_from_action_adaptor(t_2.p(), {
            *t.p() = ActionAdaptor::<function_3<*mut T, U>> {
                once_action: make_shared::<
                    *mut OnceAction<function_3<*mut T, U>>,
                    OnceAction<function_3<*mut T, U>>,
                    OnceAction<function_3<*mut T, U>>,
                >(once_action),
                _of: std::marker::PhantomData,
            };
            t.live()
        });
        Self::will_once_action(this, t_2.live())
    }
}

impl<T: Copy> TypedExpectation<tuple_0, tuple_0, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn will_once(this: *mut Self, once_action: *mut OnceAction<T>) -> *mut Self
    where
        __allocation_guard<allocator<__shared_ptr_emplace<OnceAction<T>>>, __shared_ptr_emplace<OnceAction<T>>>:
            rt::Destroy,
        Action<T>: rt::Destroy,
        T: gmock_actions::New
            + Assign<*mut ActionAdaptor<T>, ActionAdaptor<T>>
            + NewWithZone<*mut T, (), false, (), (), false>,
        __shared_ptr_emplace<OnceAction<T>>: ConstructWithAString<OnceAction<T>, *mut OnceAction<T>, OnceAction<T>>,
    {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a will_once action will not be called more
        // than once.
        rt::temp!(t, ActionAdaptor<T>);
        rt::temp!(t_2, Action<T>);
        Action::<T>::construct::<*mut ActionAdaptor<T>, ActionAdaptor<T>>(t_2.p(), {
            *t.p() = ActionAdaptor::<T> {
                once_action: make_shared::<*mut OnceAction<T>, OnceAction<T>, OnceAction<T>>(once_action),
                _of: std::marker::PhantomData,
            };
            t.live()
        });
        Self::will_once_action(this, t_2.live())
    }

    #[inline]
    pub unsafe fn matches_tuple(this: *const Self, args: *const tuple_0) -> bool {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        tuple_matches::<tuple_0, tuple_0, TuplePrefix0, tuple_0, tuple_0, (), (), (), 0, (), (), 0, 0>(
            (*this).matchers,
            *args,
        ) && MatcherBase::<*const tuple_0, tuple_0>::matches(&raw const (*this).extra_matcher.base, args)
    }

    #[inline]
    pub unsafe fn should_handle_arguments_tuple(this: *const Self, args: *const tuple_0) -> bool {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no will_repeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::all_prerequisites_are_satisfied(this as *const ExpectationBase)
            && Self::matches_tuple(this, args)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_result_to_tuple(this: *const Self, args: *const tuple_0, os: *mut ostream) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            print_str(
                print_str(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::matches_tuple(this, args) {
            if !tuple_matches::<tuple_0, tuple_0, TuplePrefix0, tuple_0, tuple_0, (), (), (), 0, (), (), 0, 0>(
                (*this).matchers,
                *args,
            ) {}
            rt::object!(listener = StringMatchResultListener::construct());
            if !MatcherBase::<*const tuple_0, tuple_0>::match_and_explain(
                &raw const (*this).extra_matcher.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                print_str(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const tuple_0, tuple_0>::describe_to(&raw const (*this).extra_matcher.base, os);
                print_str(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), listener);
                    print_if_not_empty(t.live(), os);
                }
                print_str(os, c"\n".as_ptr());
            }
        } else if !ExpectationBase::all_prerequisites_are_satisfied(this as *const ExpectationBase) {
            print_str(
                print_str(
                    print_str(os, c"         Expected: all pre-requisites are satisfied\n".as_ptr()),
                    c"           Actual: the following immediate pre-requisites ".as_ptr(),
                ),
                c"are not satisfied:\n".as_ptr(),
            );
            rt::object!(unsatisfied_prereqs = ExpectationSet::construct());
            ExpectationBase::find_unsatisfied_prerequisites(this as *const ExpectationBase, unsatisfied_prereqs);
            let mut i: i32 = 0;
            let mut it = ExpectationSet::begin(unsatisfied_prereqs);
            while ne_tree_const_iterator::<Expectation, __tree_node<Expectation, Expectation>>(
                it,
                ExpectationSet::end(unsatisfied_prereqs),
            ) {
                ExpectationBase::describe_location_to(
                    (*Expectation::expectation_base(__tree_const_iterator::<
                        Expectation,
                        *mut __tree_node<Expectation, Expectation>,
                    >::arrow(&raw const it)))
                    .arrow(),
                    os,
                );
                print_str(ostream::shl_i32(print_str(os, c"pre-requisite #".as_ptr()), i), c"\n".as_ptr());
                i = i.wrapping_add(1);
                __tree_const_iterator::<Expectation, *mut __tree_node<Expectation, Expectation>>::inc(&raw mut it);
            }
            print_str(os, c"                   (end of pre-requisites)\n".as_ptr());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            print_str(os, c"The call matches the expectation.\n".as_ptr());
        }
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    TypedExpectation<TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<T>>, U, function_4<*mut Isolate, V, W>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn will_once(this: *mut Self, once_action: *mut OnceAction<function_4<*mut Isolate, V, W>>) -> *mut Self
    where
        function_4<*mut Isolate, V, W>: rt::Destroy,
        __allocation_guard<
            allocator<__shared_ptr_emplace<OnceAction<function_4<*mut Isolate, V, W>>>>,
            __shared_ptr_emplace<OnceAction<function_4<*mut Isolate, V, W>>>,
        >: rt::Destroy,
        Action<function_4<*mut Isolate, V, W>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, V) -> W>:
            New_5
                + ConstructTestBodyClosureStdFunctionAdaptor<ActionAdaptor<function_4<*mut Isolate, V, W>>>
                + NewMove_4,
        __shared_ptr_emplace<OnceAction<function_4<*mut Isolate, V, W>>>: ConstructWithAString<
                OnceAction<function_4<*mut Isolate, V, W>>,
                *mut OnceAction<function_4<*mut Isolate, V, W>>,
                OnceAction<function_4<*mut Isolate, V, W>>,
            >,
    {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a will_once action will not be called more
        // than once.
        rt::temp!(t, ActionAdaptor<function_4<*mut Isolate, V, W>>);
        rt::temp!(t_2, Action<function_4<*mut Isolate, V, W>>);
        Action::<function_4<*mut Isolate, V, W>>::construct_from_action_adaptor(t_2.p(), {
            *t.p() = ActionAdaptor::<function_4<*mut Isolate, V, W>> {
                once_action: make_shared::<
                    *mut OnceAction<function_4<*mut Isolate, V, W>>,
                    OnceAction<function_4<*mut Isolate, V, W>>,
                    OnceAction<function_4<*mut Isolate, V, W>>,
                >(once_action),
                _of: std::marker::PhantomData,
            };
            t.live()
        });
        Self::will_once_action(this, t_2.live())
    }
}

impl<T: Copy> ActionAdaptor<T> {
    #[inline]
    pub unsafe fn new_copy(other: Self) -> Self {
        Self { once_action: <shared_ptr<OnceAction<T>>>::new_copy(other.once_action), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            once_action: <shared_ptr<OnceAction<T>>>::new_move(&raw mut (*other).once_action),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<OnceAction<T>>>::destroy(&raw mut (*this).once_action); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedExpectationVtable<T, U, V> {
    pub destroy: unsafe fn(*mut TypedExpectation<T, U, V>),
    pub delete: unsafe fn(*mut TypedExpectation<T, U, V>),
    pub maybe_describe_extra_matcher_to: unsafe fn(*mut TypedExpectation<T, U, V>, *mut ostream),
    pub get_handle: unsafe fn(*mut Expectation, *mut TypedExpectation<T, U, V>),
}

pub type TypedExpectationVtable_2 =
    TypedExpectationVtable<TupleMatcher<Matcher<*mut Isolate>>, tuple_1_2<*mut Isolate>, function_3<*mut Isolate>>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_3 =
    TypedExpectationVtable<TupleIsolateMatcherObject, TupleIsolateLocal<Local<Object>>, function_17>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_4 = TypedExpectationVtable<
    TupleIsolateMatcherSharedArrayBuffer,
    TupleIsolateLocal<Local<SharedArrayBuffer>>,
    function_18,
>;

pub type TypedExpectationVtable_5 = TypedExpectationVtable<
    TupleMatcher<Matcher<*mut Isolate>>,
    tuple_1_2<*mut Isolate>,
    function_3<*mut Isolate, MaybeLocal<Object>>,
>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_6 = TypedExpectationVtable<
    TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
    TupleIsolateU32,
    function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
>;

pub type TypedExpectationVtable_7 =
    TypedExpectationVtable<TupleMatcher<Matcher<*mut Node>>, tuple_1_2<*mut Node>, function_3<*mut Node, Reduction>>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_8 = TypedExpectationVtable<
    TupleMatcher<Matcher<GCConfig>>,
    TupleGCConfig,
    function<*const __policy_storage, *mut GCConfig>,
>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_9 =
    TypedExpectationVtable<TupleMatcher<Matcher<f64>>, TupleF64, function<*const __policy_storage, f64>>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_10 = TypedExpectationVtable<
    TupleTaskMatcherSourceLocation,
    TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
    function_30,
>;

pub type TypedExpectationVtable_11 =
    TypedExpectationVtable<TupleMatcher<Matcher<usize>>, tuple_1_4, function<*const __policy_storage, usize>>;

pub type TypedExpectationVtable_12 = TypedExpectationVtable<
    TupleMatcher<Matcher<*mut Node>>,
    tuple_1_2<*mut Node>,
    function<*const __policy_storage, *mut Node>,
>;

pub type TypedExpectationVtable_13 = TypedExpectationVtable<
    TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
    tuple_2<*mut Node, *mut Node>,
    function_5<*const __policy_storage, *mut Node, *mut Node>,
>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_14 = TypedExpectationVtable<
    TupleNodeMatcherNode,
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
>;

#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_2 as Construct<TupleMatcher<Matcher<*mut Isolate>>>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleMatcher<Matcher<*mut Isolate>>) = Self::construct_isolate);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation<tuple_0, tuple_0, function_2<usize>> as Construct<tuple_0>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const tuple_0) = TypedExpectation::<tuple_0, tuple_0, function_2<usize>>::construct_tuple);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_6 as Construct<TupleIsolateMatcherObject>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleIsolateMatcherObject) = Self::construct_isolate);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_7 as Construct<TupleIsolateMatcherSharedArrayBuffer>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleIsolateMatcherSharedArrayBuffer) = Self::construct_isolate);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_8 as Construct<TupleMatcher<Matcher<*mut Isolate>>>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleMatcher<Matcher<*mut Isolate>>) = Self::construct_isolate_2);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_9 as Construct<TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>) = Self::construct_isolate);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_10 as Construct<TupleMatcher<Matcher<*mut Node>>>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleMatcher<Matcher<*mut Node>>) = Self::construct_node);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation<tuple_0, tuple_0, function_6> as Construct<tuple_0>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const tuple_0) = TypedExpectation::<tuple_0, tuple_0, function_6>::construct_tuple);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_12 as Construct<TupleMatcher<Matcher<GCConfig>>>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleMatcher<Matcher<GCConfig>>) = Self::construct_gc_config);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_13 as Construct<TupleMatcher<Matcher<f64>>>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleMatcher<Matcher<f64>>) = Self::construct_f64);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_15 as Construct<TupleTaskMatcherSourceLocation>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleTaskMatcherSourceLocation) = Self::construct_task);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_16 as Construct<TupleMatcher<Matcher<usize>>>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleMatcher<Matcher<usize>>) = Self::construct_usize);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_17 as Construct<TupleMatcher<Matcher<*mut Node>>>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleMatcher<Matcher<*mut Node>>) = Self::construct_node);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_18 as Construct<TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>) = Self::construct_node);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_20 as Construct<TupleNodeMatcherNode>: construct(this: *mut Self, owner: *mut FunctionMocker, a_file: *const i8, a_line: i32, a_source_text: *const string, m: *const TupleNodeMatcherNode) = Self::construct_node);

impl<T: Copy, U: Copy, V: Copy> Delete<(), (), ()> for TypedExpectation<T, U, V> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { TypedExpectation::<T, U, V>::delete(this) }
}

pub type ActionAdaptor_2 = ActionAdaptor<function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>;

impl<T: Copy> NewCopyTestBodyClosure for ActionAdaptor<T> {
    #[inline(always)]
    unsafe fn new_copy(other: Self) -> Self { ActionAdaptor::<T>::new_copy(other) }
}

impl<T: Copy> NewMoveActionAdaptor<*mut ActionAdaptor<T>> for ActionAdaptor<T> {
    #[inline(always)]
    unsafe fn new_move(other: *mut Self) -> Self { ActionAdaptor::<T>::new_move(other) }
}

impl<T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for ActionAdaptor<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ActionAdaptor::<T>::destroy(this) }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(this: *mut Self, args: *mut Isolate, args_2: T) -> U;
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> ShouldHandleArguments<T> for TypedExpectation<TupleMatcher<Matcher<U>>, T, V>
where
    *const T: GetOperation<*const U, U>,
{
    #[inline(always)]
    unsafe fn should_handle_arguments(this: *const Self, args: *const T) -> bool {
        TypedExpectation::<TupleMatcher<Matcher<U>>, T, V>::should_handle_arguments::<1, (), (), (), 0, (), (), 0, 0>(
            this, args,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ShouldHandleArguments<T>
    for TypedExpectation<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T, X>
where
    *const T: gmock_matchers::Get<U, 0, U, V> + gmock_matchers::Get<W, 1, U, V>,
{
    #[inline(always)]
    unsafe fn should_handle_arguments(this: *const Self, args: *const T) -> bool {
        TypedExpectation::<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T, X>::should_handle_arguments::<
            2,
            TuplePrefix<1>,
            V,
            W,
            1,
            TuplePrefix0,
            U,
            0,
            0,
        >(this, args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ShouldHandleArguments<tuple<T, U, V>>
    for TypedExpectation<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, U, V>>
where
    TuplePrefix<3>: gmock_matchers::Matches<
            *const tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            *const tuple<T, U, V>,
            tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            tuple<T, U, V>,
            (),
            (),
            (),
            0,
            (),
            (),
            0,
            0,
        >,
{
    #[inline(always)]
    unsafe fn should_handle_arguments(this: *const Self, args: *const tuple<T, U, V>) -> bool {
        TypedExpectation::<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, U, V>>::should_handle_arguments::<3, (), (), (), 0, (), (), 0, 0>(this, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_20 as ShouldHandleArguments<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>: should_handle_arguments(this: *const Self, args: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>) -> bool = Self::should_handle_arguments::<4, TuplePrefix<3>, TuplePrefix<2>, TuplePrefix<1>, 3, TuplePrefix0, (), 2, 1>);

impl<T: Copy> ShouldHandleArguments<tuple_0> for TypedExpectation<tuple_0, tuple_0, T> {
    #[inline(always)]
    unsafe fn should_handle_arguments(this: *const Self, args: *const tuple_0) -> bool {
        TypedExpectation::<tuple_0, tuple_0, T>::should_handle_arguments_tuple(this, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> ExplainMatchResultTo<T> for TypedExpectation<TupleMatcher<Matcher<U>>, T, V>
where
    *const T: GetOperation<*const U, U>,
    TuplePrefix<1>: ExplainMatchFailuresTo<TupleMatcher<Matcher<U>>, T>,
{
    #[inline(always)]
    unsafe fn explain_match_result_to(this: *const Self, args: *const T, os: *mut ostream) {
        TypedExpectation::<TupleMatcher<Matcher<U>>, T, V>::explain_match_result_to::<1, (), (), (), 0, (), (), 0, 0>(
            this, args, os,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ExplainMatchResultTo<T>
    for TypedExpectation<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T, X>
where
    *const T: gmock_matchers::Get<U, 0, U, V> + gmock_matchers::Get<W, 1, U, V>,
    TuplePrefix<2>: ExplainMatchFailuresTo<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T>,
{
    #[inline(always)]
    unsafe fn explain_match_result_to(this: *const Self, args: *const T, os: *mut ostream) {
        TypedExpectation::<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T, X>::explain_match_result_to::<
            2,
            TuplePrefix<1>,
            V,
            W,
            1,
            TuplePrefix0,
            U,
            0,
            0,
        >(this, args, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ExplainMatchResultTo<tuple<T, U, V>>
    for TypedExpectation<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, U, V>>
where
    TuplePrefix<3>: gmock_matchers::Matches<
            *const tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            *const tuple<T, U, V>,
            tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            tuple<T, U, V>,
            (),
            (),
            (),
            0,
            (),
            (),
            0,
            0,
        > + ExplainMatchFailuresTo<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>>,
{
    #[inline(always)]
    unsafe fn explain_match_result_to(this: *const Self, args: *const tuple<T, U, V>, os: *mut ostream) {
        TypedExpectation::<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, U, V>>::explain_match_result_to::<3, (), (), (), 0, (), (), 0, 0>(this, args, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_20 as ExplainMatchResultTo<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>: explain_match_result_to(this: *const Self, args: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, os: *mut ostream) = Self::explain_match_result_to::<4, TuplePrefix<3>, TuplePrefix<2>, TuplePrefix<1>, 3, TuplePrefix0, (), 2, 1>);

#[cfg(feature = "unittests")]
impl<T: Copy> ExplainMatchResultTo<tuple_0> for TypedExpectation<tuple_0, tuple_0, T> {
    #[inline(always)]
    unsafe fn explain_match_result_to(this: *const Self, args: *const tuple_0, os: *mut ostream) {
        TypedExpectation::<tuple_0, tuple_0, T>::explain_match_result_to_tuple(this, args, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> GetActionForArguments<tuple_1_2<*mut T>, function_3<*mut T, U>>
    for TypedExpectation<TupleMatcher<Matcher<*mut T>>, tuple_1_2<*mut T>, function_3<*mut T, U>>
{
    #[inline(always)]
    unsafe fn get_action_for_arguments(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const tuple_1_2<*mut T>,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<function_3<*mut T, U>> {
        TypedExpectation::<TupleMatcher<Matcher<*mut T>>, tuple_1_2<*mut T>, function_3<*mut T, U>>::get_action_for_arguments(this, mocker, args, what, why)
    }
}

rt::forward!(TypedExpectation<tuple_0, tuple_0, function_2<*const i8>> as GetActionForArguments<tuple_0, function_2<*const i8>>: get_action_for_arguments(this: *mut Self, mocker: *const FunctionMocker, args: *const tuple_0, what: *mut ostream, why: *mut ostream) -> *const Action<function_2<*const i8>> = Self::get_action_for_arguments);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    GetActionForArguments<TupleIsolateLocal<Local<T>>, function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>
    for TypedExpectation<
        TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<Local<T>>>,
        TupleIsolateLocal<Local<T>>,
        function_4<*mut Isolate, *mut Local<T>, Maybe<U>>,
    >
{
    #[inline(always)]
    unsafe fn get_action_for_arguments(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const TupleIsolateLocal<Local<T>>,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>> {
        TypedExpectation::<
            TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<Local<T>>>,
            TupleIsolateLocal<Local<T>>,
            function_4<*mut Isolate, *mut Local<T>, Maybe<U>>,
        >::get_action_for_arguments(this, mocker, args, what, why)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_9 as GetActionForArguments<TupleIsolateU32, function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>: get_action_for_arguments(this: *mut Self, mocker: *const FunctionMocker, args: *const TupleIsolateU32, what: *mut ostream, why: *mut ostream) -> *const Action_2 = Self::get_action_for_arguments);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_3 as GetActionForArguments<TupleFnFunctionRef, function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>>: get_action_for_arguments(this: *mut Self, mocker: *const FunctionMocker, args: *const TupleFnFunctionRef, what: *mut ostream, why: *mut ostream) -> *const Action<function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>> = Self::get_action_for_arguments_2);

impl<T: Copy> GetActionForArguments<tuple_0, function_2<optional<T>>>
    for TypedExpectation<tuple_0, tuple_0, function_2<optional<T>>>
{
    #[inline(always)]
    unsafe fn get_action_for_arguments(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const tuple_0,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<function_2<optional<T>>> {
        TypedExpectation::<tuple_0, tuple_0, function_2<optional<T>>>::get_action_for_arguments_2(
            this, mocker, args, what, why,
        )
    }
}

rt::forward!(TypedExpectation<tuple_0, tuple_0, function_2<usize>> as GetActionForArguments<tuple_0, function_2<usize>>: get_action_for_arguments(this: *mut Self, mocker: *const FunctionMocker, args: *const tuple_0, what: *mut ostream, why: *mut ostream) -> *const Action<function_2<usize>> = Self::get_action_for_arguments_2);

/// class MockSpec
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockSpec<T> {
    /// The function mocker that owns this spec.
    pub function_mocker: *mut FunctionMocker,
    /// The argument matchers specified in the spec.
    pub matchers: T,
}

impl<T: Copy> MockSpec<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_3,
    {
        <T as Destroy_3>::destroy(&raw mut (*this).matchers);
    }

    /// Constructs a MockSpec object, given the function mocker object
    /// that the spec is associated with.
    #[inline]
    pub unsafe fn new(function_mocker: *mut FunctionMocker, matchers: *const T) -> Self
    where
        T: NewWithZone<*const T, (), false, (), (), false>,
    {
        Self { function_mocker, matchers: <T as NewWithZone<*const T, (), false, (), (), false>>::new(matchers) }
    }

    /// Adds a new default action spec to the function mocker and returns
    /// the newly created spec. .will_by_default() must be called on the returned
    /// object.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_default_action_set_at<U: Copy, V: Copy>(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut OnCallSpec<T, U, V>
    where
        T: NewWithZone<*const T, (), false, (), (), false>,
        Matcher<*const U, U>: gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>,
        V: gmock_actions::New,
    {
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_5, string);
            add_str_string(
                t_5.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_string(
                                        t_4.p(),
                                        {
                                            *t.p() = string::with_s(c"ON_CALL(".as_ptr(), rt::zeroed!(allocator<i8>));
                                            t.live()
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
            log_with_location(LogSeverity::Info, file, line, t_5.live());
        }
        FunctionMocker::add_new_on_call_spec::<T, U, V>(
            (*this).function_mocker,
            file,
            line,
            &raw const (*this).matchers,
        )
    }

    /// Adds a new expectation spec to the function mocker and returns
    /// the newly created spec.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_expected_at<U: Copy, V: Copy>(
        this: *mut Self,
        file: *const i8,
        line: i32,
        obj: *const i8,
        call: *const i8,
    ) -> *mut TypedExpectation<T, U, V>
    where
        unique_ptr<TypedExpectation<T, U, V>, default_delete<TypedExpectation<T, U, V>>>: rt::Destroy,
        TypedExpectation<T, U, V>: Construct<T>,
        __shared_ptr_pointer<
            *mut TypedExpectation<T, U, V>,
            shared_ptr_shared_ptr_default_delete<ExpectationBase, TypedExpectation<T, U, V>>,
            allocator<TypedExpectation<T, U, V>>,
        >: NewWithPMockTaskRunner<TypedExpectation<T, U, V>, ExpectationBase>,
    {
        let mut source_text = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            add_str_string(
                t_4.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    *t.p() = string::with_s(c"EXPECT_CALL(".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t.live()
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
            add_str_string(&raw mut source_text, t_4.live(), c")".as_ptr());
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t, string);
            add_copy_copy_str(t.p(), &raw const source_text, c" invoked".as_ptr());
            log_with_location(LogSeverity::Info, file, line, t.live());
        }
        FunctionMocker::add_new_expectation::<T, U, V>(
            (*this).function_mocker,
            file,
            line,
            &raw const source_text,
            &raw const (*this).matchers,
        )
    }

    /// This operator overload is used to swallow the superfluous parameter list
    /// introduced by the ON/EXPECT_CALL macros. See the macro comments for more
    /// explanation.
    #[inline]
    pub unsafe fn call(this: *mut Self, p1: WithoutMatchers, p2: *mut rt::c_void) -> *mut Self { this }
}

pub type MockSpec_2 = MockSpec<TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>>;

impl MockSpec<TupleMatcher<Matcher<*mut Node>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        TupleMatcher::<Matcher<*mut Node>>::destroy_node(&raw mut (*this).matchers);
    }
}

pub type MockSpec_3 = MockSpec<TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>>;

impl MockSpec<tuple_0> {
    #[inline]
    pub unsafe fn new_tuple(function_mocker: *mut FunctionMocker, matchers: tuple_0) -> Self {
        Self { function_mocker, matchers }
    }
}

/// Prints the held value as an action's result to os.
pub unsafe fn print_as_action_result<T: Copy>(result: *const T, os: *mut ostream) {
    print_str(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinter::print_2::<T>(result, os);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UninterestingCallCleanupHandler {
    pub reaction: CallReaction,
    pub ss: *mut stringstream,
}

impl UninterestingCallCleanupHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::temp!(t, string);
            report_uninteresting_call((*this).reaction, {
                stringstream::str(t.p(), (*this).ss);
                t.live()
            });
        }
    }
}

impl rt::Destroy for UninterestingCallCleanupHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UninterestingCallCleanupHandler) { UninterestingCallCleanupHandler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureCleanupHandler {
    pub ss: *mut stringstream,
    pub why: *mut stringstream,
    pub loc: *mut stringstream,
    pub untyped_expectation: *const ExpectationBase,
    pub found: bool,
    pub is_excessive: bool,
}

impl FailureCleanupHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::temp!(t, string);
            print_string(
                print_str(
                    ((*this).ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\n".as_ptr(),
                ),
                {
                    stringstream::str(t.p(), (*this).why);
                    t.live()
                },
            );
        }
        if !(*this).found {
            // No expectation matches this call - reports a failure.
            {
                rt::temp!(t, string);
                stringstream::str(t.p(), (*this).ss);
                expect(false, std::ptr::null::<i8>(), -1, t.live());
            }
        } else if (*this).is_excessive {
            // We had an upper-bound violation and the failure message is in ss.
            {
                rt::temp!(t, string);
                expect(
                    false,
                    ExpectationBase::file((*this).untyped_expectation),
                    ExpectationBase::line((*this).untyped_expectation),
                    {
                        stringstream::str(t.p(), (*this).ss);
                        t.live()
                    },
                );
            }
        } else {
            // We had an expected call and the matching expectation is
            // described in ss.
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                add(
                    t_3.p(),
                    {
                        stringstream::str(t.p(), (*this).loc);
                        t.live()
                    },
                    {
                        stringstream::str(t_2.p(), (*this).ss);
                        t_2.live()
                    },
                );
                log(LogSeverity::Info, t_3.live(), 2);
            }
        }
    }
}

impl rt::Destroy for FailureCleanupHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FailureCleanupHandler) { FailureCleanupHandler::destroy(this) }
}

/// class FunctionMocker
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionMocker {
    pub base: UntypedFunctionMockerBase,
}

impl FunctionMocker {
    /// The destructor verifies that all expectations on this mock
    /// function have been satisfied.  If not, it will report Google Test
    /// non-fatal failures for the violations.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy<T: Copy, U: Copy, V: Copy>(this: *mut Self)
    where
        OnCallSpec<T, U, V>: Destroy,
    {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            UntypedFunctionMockerBase::verify_and_clear_expectations_locked(this as *mut UntypedFunctionMockerBase);
            Mock::unregister_locked(this as *mut UntypedFunctionMockerBase);
            Self::clear_default_actions_locked::<T, U, V>(this);
        }
        UntypedFunctionMockerBase::destroy(this as *mut UntypedFunctionMockerBase);
    }

    /// Returns the ON_CALL spec that matches this mock function with the
    /// given arguments; returns NULL if no matching ON_CALL is found.
    /// L = *
    #[inline]
    pub unsafe fn find_on_call_spec<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
    ) -> *const OnCallSpec<U, T, V>
    where
        OnCallSpec<U, T, V>: Matches<T>,
    {
        let mut it = vector::<*const rt::c_void, allocator<*const rt::c_void>>::rbegin(
            &raw const (*this).base.untyped_on_call_specs,
        );
        while ne_wrap_iter::<*const *const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::rend(
                &raw const (*this).base.untyped_on_call_specs,
            ),
        ) {
            let spec_ = *it.deref() as *const OnCallSpec<U, T, V>;
            if <OnCallSpec<U, T, V> as Matches<T>>::matches(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::inc_2(&raw mut it);
        }
        std::ptr::null::<OnCallSpec<U, T, V>>()
    }

    /// Performs the default action of this mock function on the given
    /// arguments and returns the result. Asserts (or throws if
    /// exceptions are enabled) with a helpful call description if there
    /// is no valid return value. This method doesn't depend on the
    /// mutable state of this object, and thus can be called concurrently
    /// without locking.
    /// L = *
    #[inline]
    pub unsafe fn perform_default_action<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *const Self,
        args: *mut T,
        call_description: *const string,
    ) -> U
    where
        OnCallSpec<V, T, W>: Matches<T>,
        Action<W>: Perform<T, U>,
        DefaultValue<U>: IsSet + Get<U>,
        X: Exists,
    {
        let spec_ = Self::find_on_call_spec::<T, V, W>(this, args);
        if !spec_.is_null() {
            return <Action<W> as Perform<T, U>>::perform(OnCallSpec::<V, T, W>::get_action(spec_), *args);
        }
        let mut message = rt::room!(string);
        add_copy_copy_str(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        assert_(DefaultValue::<U>::exists::<X>(), rt::EMPTY.as_ptr(), -1, &raw const message);
        <DefaultValue<U> as Get<U>>::get()
    }

    #[inline]
    pub unsafe fn perform_default_action_tuple<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *mut T,
        call_description: *const string,
    ) where
        OnCallSpec<U, T, V>: Matches<T>,
        Action<V>: PerformF64<T>,
    {
        let spec_ = Self::find_on_call_spec::<T, U, V>(this, args);
        if !spec_.is_null() {
            <Action<V> as PerformF64<T>>::perform(OnCallSpec::<U, T, V>::get_action(spec_), *args);
            return;
        }
        let mut message = rt::room!(string);
        add_copy_copy_str(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        assert_(DefaultValueVoid::exists(), rt::EMPTY.as_ptr(), -1, &raw const message);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_default_action_unique_ptr<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *mut T,
        call_description: *const string,
    ) where
        T: rt::Destroy + NewWithZone<*mut T, (), false, (), (), false>,
        OnCallSpec<U, T, V>: Matches<T>,
        V: ToBool,
        *const V: Apply<T>,
    {
        let spec_ = Self::find_on_call_spec::<T, U, V>(this, args);
        if !spec_.is_null() {
            Action::<V>::perform_unique_ptr::<T>(
                OnCallSpec::<U, T, V>::get_action(spec_),
                <T as NewWithZone<*mut T, (), false, (), (), false>>::new(args),
            );
            return;
        }
        let mut message = rt::room!(string);
        add_copy_copy_str(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        assert_(DefaultValueVoid::exists(), rt::EMPTY.as_ptr(), -1, &raw const message);
    }

    /// Implements UntypedFunctionMockerBase::clear_default_actions_locked():
    /// clears the ON_CALL()s set on this mock function.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn clear_default_actions_locked<T: Copy, U: Copy, V: Copy>(this: *mut Self)
    where
        OnCallSpec<T, U, V>: Destroy,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(
            vector<*const rt::c_void, allocator<*const rt::c_void>>,
            specs_to_delete = vector::<*const rt::c_void, allocator<*const rt::c_void>>::new()
        );
        vector::<*const rt::c_void, allocator<*const rt::c_void>>::swap(
            &raw mut (*this).base.untyped_on_call_specs,
            &raw mut specs_to_delete,
        );
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        let mut it = __wrap_iter::<*const *const rt::c_void>::from_ptr(vector::<
            *const rt::c_void,
            allocator<*const rt::c_void>,
        >::begin_mut(&raw mut specs_to_delete));
        while !eq_wrap_iter_ptr::<*const rt::c_void>(
            it,
            vector::<*const rt::c_void, allocator<*const rt::c_void>>::end_mut(&raw mut specs_to_delete),
        ) {
            let p = *it.deref() as *mut OnCallSpec<T, U, V>;
            if !p.is_null() {
                <OnCallSpec<T, U, V> as Destroy>::destroy(p);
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
    pub unsafe fn invoke_3<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: T) -> U
    where
        Self: InvokeWithIsolate<V, U>,
        V: NewWithU<T, T>,
    {
        <Self as InvokeWithIsolate<V, U>>::invoke_with(this, &mut <V as NewWithU<T, T>>::new(args))
    }

    #[inline]
    pub unsafe fn invoke_2<T: Copy>(this: *mut Self) -> T
    where
        Self: InvokeWithTuple<T>,
    {
        <Self as InvokeWithTuple<T>>::invoke_with(this, &mut rt::zeroed!(tuple_0))
    }

    #[inline]
    pub unsafe fn invoke_isolate<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: *mut Isolate, args_2: T) -> U
    where
        Self: InvokeWithIsolate_2<V, U>,
        V: New<T>,
    {
        <Self as InvokeWithIsolate_2<V, U>>::invoke_with(this, &mut <V as New<T>>::new(args, args_2))
    }

    #[inline]
    pub unsafe fn invoke<T: Copy, U: Copy>(this: *mut Self, args: T)
    where
        Self: InvokeWith<U>,
        U: NewWithU<T, T>,
    {
        <Self as InvokeWith<U>>::invoke_with(this, &mut <U as NewWithU<T, T>>::new(args));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn invoke_unique_ptr<T: Copy>(
        this: *mut Self,
        mut args: unique_ptr<T, default_delete<T>>,
        args_2: *const SourceLocation,
    ) where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        TupleUniquePtr<unique_ptr<T, default_delete<T>>>: rt::Destroy,
        Self: InvokeWithIdleTask<T>,
    {
        let _args = rt::guard(&raw mut args);
        <Self as InvokeWithIdleTask<T>>::invoke_with(
            this,
            &mut rt::scoped(TupleUniquePtr::<unique_ptr<T, default_delete<T>>>::new(&raw mut args, args_2)).0,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with<T: Copy>(ret: *mut MockSpec<TupleMatcher<Matcher<T>>>, this: *mut Self, m: *mut Matcher<T>)
    where
        TupleMatcher<Matcher<T>>: rt::Destroy,
        Matcher<T>: NewWithZone<*mut Matcher<T>, (), false, (), (), false>
            + NewWithZone<*const Matcher<T>, (), false, (), (), false>,
    {
        *ret = {
            rt::temp!(t, TupleMatcher<Matcher<T>>);
            make_tuple_move::<TupleMatcher<Matcher<T>>, Matcher<T>>(t.p(), m);
            MockSpec::<TupleMatcher<Matcher<T>>>::new(this, t.live())
        };
    }

    #[inline]
    pub unsafe fn with_2(this: *mut Self) -> MockSpec<tuple_0> { MockSpec::<tuple_0>::new_tuple(this, make_tuple()) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_matcher<T: Copy, U: Copy, V: Copy>(
        ret: *mut MockSpec<TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>>,
        this: *mut Self,
        m: *mut Matcher<T>,
        m_2: *mut Matcher<U, V>,
    ) where
        TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>: rt::Destroy,
        Matcher<T>: NewWithZone<*mut Matcher<T>, (), false, (), (), false>
            + NewWithZone<*const Matcher<T>, (), false, (), (), false>,
        Matcher<U, V>: NewWithZone<*mut Matcher<U, V>, (), false, (), (), false>
            + NewWithZone<*const Matcher<U, V>, (), false, (), (), false>,
    {
        *ret = {
            rt::temp!(t, TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>);
            make_tuple_3::<
                TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
                *mut Matcher<T>,
                *mut Matcher<U, V>,
                Matcher<T>,
                Matcher<U, V>,
            >(t.p(), m, m_2);
            MockSpec::<TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>>::new(this, t.live())
        };
    }

    /// Adds and returns a default action spec for this mock function.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_new_on_call_spec<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        file: *const i8,
        line: i32,
        m: *const T,
    ) -> *mut OnCallSpec<T, U, V>
    where
        T: NewWithZone<*const T, (), false, (), (), false>,
        Matcher<*const U, U>: gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>,
        V: gmock_actions::New,
    {
        Mock::register_use_by_on_call_or_expect_call(
            UntypedFunctionMockerBase::mock_object(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let on_call_spec = rt::operator_new(size_of::<OnCallSpec<T, U, V>>()) as *mut OnCallSpec<T, U, V>;
        OnCallSpec::<T, U, V>::construct(on_call_spec, file, line, m);
        vector::<*const rt::c_void, allocator<*const rt::c_void>>::push_back_move(
            &raw mut (*this).base.untyped_on_call_specs,
            on_call_spec as *const rt::c_void,
        );
        on_call_spec
    }

    /// Adds and returns an expectation spec for this mock function.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_new_expectation<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        file: *const i8,
        line: i32,
        source_text: *const string,
        m: *const T,
    ) -> *mut TypedExpectation<T, U, V>
    where
        unique_ptr<TypedExpectation<T, U, V>, default_delete<TypedExpectation<T, U, V>>>: rt::Destroy,
        TypedExpectation<T, U, V>: Construct<T>,
        __shared_ptr_pointer<
            *mut TypedExpectation<T, U, V>,
            shared_ptr_shared_ptr_default_delete<ExpectationBase, TypedExpectation<T, U, V>>,
            allocator<TypedExpectation<T, U, V>>,
        >: NewWithPMockTaskRunner<TypedExpectation<T, U, V>, ExpectationBase>,
    {
        Mock::register_use_by_on_call_or_expect_call(
            UntypedFunctionMockerBase::mock_object(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let expectation = rt::operator_new(size_of::<TypedExpectation<T, U, V>>()) as *mut TypedExpectation<T, U, V>;
        <TypedExpectation<T, U, V> as Construct<T>>::construct(expectation, this, file, line, source_text, m);
        rt::scoped!(
            shared_ptr<ExpectationBase>,
            untyped_expectation = <shared_ptr<ExpectationBase>>::with_p_2::<TypedExpectation<T, U, V>>(expectation)
        );
        // See the definition of untyped_expectations for why access to
        // it is unprotected here.
        VectorExpectationBase::push_back_copy_8(
            &raw mut (*this).base.untyped_expectations,
            &raw const untyped_expectation,
        );
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *ThreadLocal::<*mut Sequence>::get::<DefaultValueHolderFactory<*mut Sequence>>(
            G_GMOCK_IMPLICIT_SEQUENCE.p(),
        );
        if !implicit_sequence.is_null() {
            {
                rt::temp!(t, Expectation);
                Expectation::construct_from_expectation_base(t.p(), &raw const untyped_expectation);
                Sequence::add_expectation(implicit_sequence, t.live());
            }
        }
        expectation
    }

    // Some utilities needed for implementing UntypedInvokeWith().

    /// Describes what default action will be performed for the given
    /// arguments.
    /// L = *
    #[inline]
    pub unsafe fn describe_default_action_to_2<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
        os: *mut ostream,
    ) where
        OnCallSpec<U, T, V>: Matches<T>,
    {
        let spec_ = Self::find_on_call_spec::<T, U, V>(this, args);
        if spec_.is_null() {
            print_str(os, c"returning default value.\n".as_ptr());
        } else {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(print_str(os, c"taking default action specified at:\n".as_ptr()), {
                        format_file_location(t.p(), (*spec_).base.file(), (*spec_).base.line());
                        t.live()
                    }),
                    c"\n".as_ptr(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn describe_default_action_to<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
        os: *mut ostream,
    ) where
        OnCallSpec<U, T, V>: Matches<T>,
    {
        let spec_ = Self::find_on_call_spec::<T, U, V>(this, args);
        if spec_.is_null() {
            print_str(os, c"returning directly.\n".as_ptr());
        } else {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(print_str(os, c"taking default action specified at:\n".as_ptr()), {
                        format_file_location(t.p(), (*spec_).base.file(), (*spec_).base.line());
                        t.live()
                    }),
                    c"\n".as_ptr(),
                );
            }
        }
    }

    /// Writes a message that the call is uninteresting (i.e. neither
    /// explicitly expected nor explicitly unexpected) to the given
    /// ostream.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_void<T: Copy, U: Copy>(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_1_2<*mut T>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<tuple_1_2<*mut T>, TupleMatcher<Matcher<*mut T>>, function_3<*mut T, U>>(
            this, args, os,
        );
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple::<tuple_1_2<*mut T>, 1, (), ()>(args, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call<T: Copy>(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const tuple_0;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<tuple_0, tuple_0, function_2<T>>(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        gtest_printers::universal_print_tuple(args, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_void_3<T: Copy, U: Copy>(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const TupleIsolateLocal<Local<T>>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<
            TupleIsolateLocal<Local<T>>,
            TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<Local<T>>>,
            function_4<*mut Isolate, *mut Local<T>, Maybe<U>>,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_isolate::<T>(args, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_void_4<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) where
        *const T: GetOperation<*const U, U>,
    {
        let args = untyped_args as *const T;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<T, TupleMatcher<Matcher<U>>, function<*const __policy_storage, V>>(
            this, args, os,
        );
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple_2::<T, U>(args, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_void_5<T: Copy>(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) {
        let args = untyped_args as *const TupleUniquePtr<unique_ptr<T, default_delete<T>>>;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<
            TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
            TupleMatcherMatcher<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<*const SourceLocation, SourceLocation>,
            >,
            function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>,
        >(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_unique_ptr::<T>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_void_2<T: Copy, U: Copy, V: Copy, const N: usize>(
        this: *const Self,
        untyped_args: *const rt::c_void,
        os: *mut ostream,
    ) where
        OnCallSpec<U, T, V>: Matches<T>,
        *const T: PrintTupleTo<N, (), ()>,
    {
        let args = untyped_args as *const T;
        print_str(os, c"Uninteresting mock function call - ".as_ptr());
        Self::describe_default_action_to::<T, U, V>(this, args, os);
        print_str(
            print_str(os, c"    Function call: ".as_ptr()),
            UntypedFunctionMockerBase::name(this as *const UntypedFunctionMockerBase),
        );
        universal_print_tuple::<T, N, (), ()>(args, os);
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
    pub unsafe fn untyped_find_matching_expectation<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase
    where
        TypedExpectation<U, T, V>: ShouldHandleArguments<T> + ExplainMatchResultTo<T> + GetActionForArguments<T, V>,
        OnCallSpec<U, T, V>: Matches<T>,
        V: ToBool,
    {
        let args = untyped_args as *const T;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<T, U, V>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked_2::<T, U, V>(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = <TypedExpectation<U, T, V> as GetActionForArguments<T, V>>::get_action_for_arguments(
            exp, this, args, what, why,
        );
        if !action.is_null() && Action::<V>::is_do_default(action) {
            action = std::ptr::null::<Action<V>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_2<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase
    where
        TypedExpectation<U, T, V>: ShouldHandleArguments<T> + ExplainMatchResultTo<T>,
        OnCallSpec<U, T, V>: Matches<T>,
        V: ToBool,
    {
        let args = untyped_args as *const T;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<T, U, V>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<T, U, V>(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation::<U, T, V>::get_action_for_arguments_3(exp, this, args, what, why);
        if !action.is_null() && Action::<V>::is_do_default(action) {
            action = std::ptr::null::<Action<V>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation_3<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        untyped_args: *const rt::c_void,
        untyped_action: *mut *const rt::c_void,
        is_excessive: *mut bool,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const ExpectationBase
    where
        TypedExpectation<U, T, V>: ShouldHandleArguments<T> + ExplainMatchResultTo<T>,
        OnCallSpec<U, T, V>: Matches<T>,
        V: ToBool,
    {
        let args = untyped_args as *const T;
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = Self::find_matching_expectation_locked::<T, U, V>(this, args);
        if exp.is_null() {
            // A match wasn't found.
            Self::format_unexpected_call_message_locked::<T, U, V>(this, args, what, why);
            return std::ptr::null::<ExpectationBase>();
        }
        // This line must be done before calling GetActionForArguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive = ExpectationBase::is_saturated(exp as *const ExpectationBase);
        let mut action = TypedExpectation::<U, T, V>::get_action_for_arguments_4(exp, this, args, what, why);
        if !action.is_null() && Action::<V>::is_do_default(action) {
            action = std::ptr::null::<Action<V>>(); // Normalize "do default" to NULL.
        }
        *untyped_action = action as *const rt::c_void;
        exp as *const ExpectationBase
    }

    /// Returns the expectation that matches the arguments, or NULL if no
    /// expectation matches them.
    #[inline]
    pub unsafe fn find_matching_expectation_locked<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
    ) -> *mut TypedExpectation<U, T, V>
    where
        TypedExpectation<U, T, V>: ShouldHandleArguments<T>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // See the definition of untyped_expectations for why access to
        // it is unprotected here.
        let mut it = VectorExpectationBase::rbegin(&raw const (*this).base.untyped_expectations);
        while ne_wrap_iter::<*const shared_ptr<ExpectationBase>>(
            it,
            VectorExpectationBase::rend(&raw const (*this).base.untyped_expectations),
        ) {
            let exp = (*it.arrow()).get() as *mut TypedExpectation<U, T, V>;
            if <TypedExpectation<U, T, V> as ShouldHandleArguments<T>>::should_handle_arguments(exp, args) {
                return exp;
            }
            reverse_iterator::<__wrap_iter<*const shared_ptr<ExpectationBase>>>::inc_2(&raw mut it);
        }
        std::ptr::null_mut::<TypedExpectation<U, T, V>>()
    }

    /// Returns a message that the arguments don't match any expectation.
    #[inline]
    pub unsafe fn format_unexpected_call_message_locked_2<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
        os: *mut ostream,
        why: *mut ostream,
    ) where
        OnCallSpec<U, T, V>: Matches<T>,
        TypedExpectation<U, T, V>: ExplainMatchResultTo<T>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        print_str(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<T, U, V>(this, args, os);
        Self::print_tried_expectations_locked::<T, U, V>(this, args, why);
    }

    #[inline]
    pub unsafe fn format_unexpected_call_message_locked<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
        os: *mut ostream,
        why: *mut ostream,
    ) where
        OnCallSpec<U, T, V>: Matches<T>,
        TypedExpectation<U, T, V>: ExplainMatchResultTo<T>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        print_str(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::describe_default_action_to::<T, U, V>(this, args, os);
        Self::print_tried_expectations_locked::<T, U, V>(this, args, why);
    }

    /// Prints a list of expectations that have been tried against the
    /// current mock function call.
    #[inline]
    pub unsafe fn print_tried_expectations_locked<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
        why: *mut ostream,
    ) where
        TypedExpectation<U, T, V>: ExplainMatchResultTo<T>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        let count = VectorExpectationBase::size(&raw const (*this).base.untyped_expectations);
        print_str(
            print_str(
                print_str(
                    ostream::shl_usize(print_str(why, c"Google Mock tried the following ".as_ptr()), count),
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
            let expectation = (*VectorExpectationBase::index(&raw const (*this).base.untyped_expectations, i)).get()
                as *mut TypedExpectation<U, T, V>;
            print_str(why, c"\n".as_ptr());
            ExpectationBase::describe_location_to(expectation as *const ExpectationBase, why);
            if count > 1 {
                print_str(ostream::shl_usize(print_str(why, c"tried expectation #".as_ptr()), i), c": ".as_ptr());
            }
            print_str(
                print_str(why, ExpectationBase::source_text(expectation as *const ExpectationBase)),
                c"...\n".as_ptr(),
            );
            <TypedExpectation<U, T, V> as ExplainMatchResultTo<T>>::explain_match_result_to(expectation, args, why);
            ExpectationBase::describe_call_count_to(expectation as *const ExpectationBase, why);
        }
    }

    /// Performs the given action (or the default if it's null) with the given
    /// arguments and returns the action's result.
    /// L = *
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_action_tuple<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut T,
        call_description: *const string,
    ) -> U
    where
        Action<W>: rt::Destroy + Perform<T, U>,
        OnCallSpec<V, T, W>: Matches<T>,
        DefaultValue<U>: IsSet + Get<U>,
        X: Exists,
        W: NewWithZone<*const W, (), false, (), (), false>,
    {
        if untyped_action.is_null() {
            return Self::perform_default_action::<T, U, V, W, X>(this, args, call_description);
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        rt::scoped!(Action<W>, action = Action::<W>::new_copy(untyped_action as *const Action<W>));
        <Action<W> as Perform<T, U>>::perform(&raw const action, *args)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_action<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut T,
        call_description: *const string,
    ) where
        Action<V>: rt::Destroy + PerformF64<T>,
        OnCallSpec<U, T, V>: Matches<T>,
        V: NewWithZone<*const V, (), false, (), (), false>,
    {
        if untyped_action.is_null() {
            Self::perform_default_action_tuple::<T, U, V>(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        rt::scoped!(Action<V>, action = Action::<V>::new_copy(untyped_action as *const Action<V>));
        <Action<V> as PerformF64<T>>::perform(&raw const action, *args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_action_unique_ptr<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut T,
        call_description: *const string,
    ) where
        T: rt::Destroy + NewWithZone<*mut T, (), false, (), (), false>,
        Action<V>: rt::Destroy,
        OnCallSpec<U, T, V>: Matches<T>,
        V: ToBool + NewWithZone<*const V, (), false, (), (), false>,
        *const V: Apply<T>,
    {
        if untyped_action.is_null() {
            Self::perform_default_action_unique_ptr::<T, U, V>(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        rt::scoped!(Action<V>, action = Action::<V>::new_copy(untyped_action as *const Action<V>));
        Action::<V>::perform_unique_ptr::<T>(
            &raw const action,
            <T as NewWithZone<*mut T, (), false, (), (), false>>::new(args),
        );
    }

    /// Perform the supplied action, printing the result to os.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_action_and_print_result_bool<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut T,
        call_description: *const string,
        os: *mut ostream,
    ) -> bool
    where
        Action<function_3<*mut V>>: rt::Destroy + Perform<T, bool>,
        *const T: GetOperation<*const U, U>,
        __policy_func<unsafe fn(*const __policy_storage, *mut V) -> bool>: NewCopy_3,
    {
        let result = Self::perform_action_tuple::<
            T,
            bool,
            TupleMatcher<Matcher<U>>,
            function_3<*mut V>,
            BuiltInDefaultValueBool,
        >(this, untyped_action, args, call_description);
        print_as_action_result_bool(&raw const result, os);
        result
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_action_and_print_result<T: Copy, T_2: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut T,
        call_description: *const string,
        os: *mut ostream,
    ) -> T_2
    where
        Action<V>: rt::Destroy + Perform<T, T_2>,
        OnCallSpec<U, T, V>: Matches<T>,
        DefaultValue<T_2>: IsSet + Get<T_2>,
        V: NewWithZone<*const V, (), false, (), (), false>,
    {
        let result = Self::perform_action_tuple::<T, T_2, U, V, BuiltInDefaultValue<T_2>>(
            this,
            untyped_action,
            args,
            call_description,
        );
        print_as_action_result::<T_2>(&raw const result, os);
        result
    }

    /// An overload for when it's not possible to print the result. In this case we
    /// simply perform the action.
    #[inline]
    pub unsafe fn perform_action_and_print_result_void<T: Copy>(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut T,
        call_description: *const string,
        p4: *mut ostream,
    ) where
        Self: PerformAction<T>,
    {
        <Self as PerformAction<T>>::perform_action(this, untyped_action, args, call_description);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionMockerVtable {
    pub destroy: unsafe fn(*mut FunctionMocker),
    pub delete: unsafe fn(*mut FunctionMocker),
    pub clear_default_actions_locked: unsafe fn(*mut FunctionMocker),
    pub untyped_describe_uninteresting_call: unsafe fn(*const FunctionMocker, *const rt::c_void, *mut ostream),
    pub untyped_find_matching_expectation: unsafe fn(
        *mut FunctionMocker,
        *const rt::c_void,
        *mut *const rt::c_void,
        *mut bool,
        *mut ostream,
        *mut ostream,
    ) -> *const ExpectationBase,
    pub untyped_print_args: unsafe fn(*const FunctionMocker, *const rt::c_void, *mut ostream),
}

pub trait Matches<T>: Sized {
    unsafe fn matches(this: *const Self, args: *const T) -> bool;
}

pub trait Get<T>: Sized {
    unsafe fn get() -> T;
}

pub trait Perform<T, U>: Sized {
    unsafe fn perform(this: *const Self, args: T) -> U;
}

pub trait PerformF64<T>: Sized {
    unsafe fn perform(this: *const Self, args: T);
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub trait InvokeWithIsolate<T, U>: Sized {
    unsafe fn invoke_with(this: *mut FunctionMocker, args: *mut T) -> U;
}

pub trait InvokeWithTuple<T>: Sized {
    unsafe fn invoke_with(this: *mut FunctionMocker, args: *mut tuple_0) -> T;
}

pub trait InvokeWithIsolate_2<T, U>: Sized {
    unsafe fn invoke_with(this: *mut FunctionMocker, args: *mut T) -> U;
}

pub trait InvokeWith<T>: Sized {
    unsafe fn invoke_with(this: *mut FunctionMocker, args: *mut T);
}

#[cfg(feature = "unittests")]
pub trait InvokeWithIdleTask<T>: Sized {
    unsafe fn invoke_with(this: *mut FunctionMocker, args: *mut TupleUniquePtr<unique_ptr<T, default_delete<T>>>);
}

pub trait New<_Tp1>: Sized {
    unsafe fn new(__u: *mut Isolate, __u_2: _Tp1) -> Self;
}

pub trait Construct<T>: Sized {
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const string,
        m: *const T,
    );
}

pub trait GetActionForArguments<T, U>: Sized {
    unsafe fn get_action_for_arguments(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const T,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<U>;
}

pub trait ShouldHandleArguments<T>: Sized {
    unsafe fn should_handle_arguments(this: *const Self, args: *const T) -> bool;
}

pub trait ExplainMatchResultTo<T>: Sized {
    unsafe fn explain_match_result_to(this: *const Self, args: *const T, os: *mut ostream);
}

#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<tuple_0>: perform_action(this: *const Self, untyped_action: *const rt::c_void, args: *mut tuple_0, call_description: *const string) = Self::perform_action::<tuple_0, tuple_0, function_6>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<TupleEmbedderStackState>: perform_action(this: *const Self, untyped_action: *const rt::c_void, args: *mut TupleEmbedderStackState, call_description: *const string) = Self::perform_action::<TupleEmbedderStackState, TupleMatcher<Matcher<EmbedderStackState>>, function<*const __policy_storage, i32>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<TupleGCConfig>: perform_action(this: *const Self, untyped_action: *const rt::c_void, args: *mut TupleGCConfig, call_description: *const string) = Self::perform_action::<TupleGCConfig, TupleMatcher<Matcher<GCConfig>>, function<*const __policy_storage, *mut GCConfig>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<TupleF64>: perform_action(this: *const Self, untyped_action: *const rt::c_void, args: *mut TupleF64, call_description: *const string) = Self::perform_action::<TupleF64, TupleMatcher<Matcher<f64>>, function<*const __policy_storage, f64>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<tuple_1_4>: perform_action(this: *const Self, untyped_action: *const rt::c_void, args: *mut tuple_1_4, call_description: *const string) = Self::perform_action::<tuple_1_4, TupleMatcher<Matcher<usize>>, function<*const __policy_storage, usize>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<tuple_1_2<*mut Node>>: perform_action(this: *const Self, untyped_action: *const rt::c_void, args: *mut tuple_1_2<*mut Node>, call_description: *const string) = Self::perform_action::<tuple_1_2<*mut Node>, TupleMatcher<Matcher<*mut Node>>, function<*const __policy_storage, *mut Node>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<tuple_2<*mut Node, *mut Node>>: perform_action(this: *const Self, untyped_action: *const rt::c_void, args: *mut tuple_2<*mut Node, *mut Node>, call_description: *const string) = Self::perform_action::<tuple_2<*mut Node, *mut Node>, TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<tuple<*mut Node, *mut Node, u32>>: perform_action(this: *const Self, untyped_action: *const rt::c_void, args: *mut tuple<*mut Node, *mut Node, u32>, call_description: *const string) = Self::perform_action::<tuple<*mut Node, *mut Node, u32>, TupleNodeMatcherU32, function_7<*mut Node, *mut Node, u32>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>: perform_action(this: *const Self, untyped_action: *const rt::c_void, args: *mut tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, call_description: *const string) = Self::perform_action::<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, TupleNodeMatcherNode, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>);

#[cfg(feature = "unittests")]
impl<T: Copy> PerformAction<TupleUniquePtr<unique_ptr<T, default_delete<T>>>> for FunctionMocker
where
    TupleUniquePtr<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    Action<function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>>:
        rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    __policy_func<unsafe fn(*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation)>:
        NewCopy_4,
{
    #[inline(always)]
    unsafe fn perform_action(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
        call_description: *const string,
    ) {
        FunctionMocker::perform_action_unique_ptr::<
            TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
            TupleMatcherMatcher<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<*const SourceLocation, SourceLocation>,
            >,
            function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>,
        >(this, untyped_action, args, call_description)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<TupleTask>: perform_action(this: *const Self, untyped_action: *const rt::c_void, args: *mut TupleTask, call_description: *const string) = Self::perform_action_unique_ptr::<TupleTask, TupleTaskMatcherF64, function_31>);

pub trait PerformAction<T>: Sized {
    unsafe fn perform_action(
        this: *const FunctionMocker,
        untyped_action: *const rt::c_void,
        args: *mut T,
        call_description: *const string,
    );
}

#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithIsolate<tuple_1_2<*mut Isolate>, bool>: invoke_with(this: *mut Self, args: *mut tuple_1_2<*mut Isolate>) -> bool = FunctionMocker::invoke_with_isolate);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithIsolate<TupleFnFunctionRef, bool>: invoke_with(this: *mut Self, args: *mut TupleFnFunctionRef) -> bool = FunctionMocker::invoke_with_fn);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithTuple<*const i8>: invoke_with(this: *mut Self, args: *mut tuple_0) -> *const i8 = FunctionMocker::invoke_with_tuple);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithTuple<optional<EmbedderStackState>>: invoke_with(this: *mut Self, args: *mut tuple_0) -> optional<EmbedderStackState> = FunctionMocker::invoke_with_tuple_2);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithTuple<optional<i32>>: invoke_with(this: *mut Self, args: *mut tuple_0) -> optional<i32> = FunctionMocker::invoke_with_tuple_3);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithTuple<usize>: invoke_with(this: *mut Self, args: *mut tuple_0) -> usize = FunctionMocker::invoke_with_tuple_4);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithIsolate_2<TupleIsolateLocal<Local<Object>>, Maybe<bool>>: invoke_with(this: *mut Self, args: *mut TupleIsolateLocal<Local<Object>>) -> Maybe<bool> = FunctionMocker::invoke_with_isolate_2);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithIsolate_2<TupleIsolateLocal<Local<SharedArrayBuffer>>, Maybe<u32>>: invoke_with(this: *mut Self, args: *mut TupleIsolateLocal<Local<SharedArrayBuffer>>) -> Maybe<u32> = FunctionMocker::invoke_with_isolate_3);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithIsolate<tuple_1_2<*mut Isolate>, MaybeLocal<Object>>: invoke_with(this: *mut Self, args: *mut tuple_1_2<*mut Isolate>) -> MaybeLocal<Object> = FunctionMocker::invoke_with_isolate_4);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithIsolate_2<TupleIsolateU32, MaybeLocal<SharedArrayBuffer>>: invoke_with(this: *mut Self, args: *mut TupleIsolateU32) -> MaybeLocal<SharedArrayBuffer> = FunctionMocker::invoke_with_isolate_5);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithIsolate<tuple_1_2<*mut Node>, Reduction>: invoke_with(this: *mut Self, args: *mut tuple_1_2<*mut Node>) -> Reduction = FunctionMocker::invoke_with_node);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWith<TupleEmbedderStackState>: invoke_with(this: *mut Self, args: *mut TupleEmbedderStackState) = FunctionMocker::invoke_with_embedder_stack_state);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWith<TupleGCConfig>: invoke_with(this: *mut Self, args: *mut TupleGCConfig) = FunctionMocker::invoke_with_gc_config);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWith<TupleF64>: invoke_with(this: *mut Self, args: *mut TupleF64) = FunctionMocker::invoke_with_f64);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithIdleTask<IdleTask>: invoke_with(this: *mut Self, args: *mut TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>) = FunctionMocker::invoke_with_idle_task);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWithIdleTask<Task>: invoke_with(this: *mut Self, args: *mut TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>) = FunctionMocker::invoke_with_task);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWith<tuple_1_4>: invoke_with(this: *mut Self, args: *mut tuple_1_4) = FunctionMocker::invoke_with_usize);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as InvokeWith<tuple_1_2<*mut Node>>: invoke_with(this: *mut Self, args: *mut tuple_1_2<*mut Node>) = FunctionMocker::invoke_with_node_2);
