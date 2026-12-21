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

use std::marker::PhantomData;
use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, NewWithZone};
use crate::include::v8_object::Object;
use crate::include::v8_platform::{IdleTask, Task};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{
    ConstructTestBodyClosureStdFunctionAdaptor, ConstructTestBodyClosureStdFunctionAdaptor_2, Destroy_6,
    NewCopyTestBodyClosure, NewCopy_2, NewCopy_3, NewCopy_4, NewCopy_5, NewMoveActionAdaptor, NewMove_2, NewMove_4,
    New_2, New_5, __policy_func, __policy_storage, function, function_2, function_3, function_4, function_5,
    function_6, function_7, function_9,
};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_ptr, ne_ptr___wrap_iter};
use crate::lib::memory::{
    ConstructWithValueString, NewWithMockTaskRunner, __allocation_guard, __shared_ptr_emplace, __shared_ptr_pointer,
    allocator, default_delete, eq_value, make_shared_with_arg, shared_ptr, shared_ptr_shared_ptr_default_delete,
    unique_ptr,
};
use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::SetExpectation;
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, add_string, add_string_copy, add_string_string, string};
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::tuple::{
    NewCopy, NewWithElementAccess, NewWithForwardArgs, TupleMatcher, TupleMatcherMatcher, __tuple_impl, __tuple_leaf,
    make_tuple, make_tuple_with_2_args_2, tuple, tuple_0, tuple_1, tuple_1_3, tuple_2, tuple_4,
};
use crate::lib::vector::{VectorExpectationBase, vector};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithScopesClosure;
use crate::third_party::googletest::src::googlemock::include::gmock::{gmock_actions, gmock_matchers};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, Apply, BuiltInDefaultValue, DefaultValue, DefaultValueVoid, Exists, Init, IsDoDefault, IsSet, NewMove,
    OnceAction,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::Cardinality;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, ConstructWithValue, ExplainMatchFailuresTo, TuplePrefix, TuplePrefix0,
    explain_match_failure_tuple_to, print_if_not_empty, tuple_matches,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    LogSeverity, WithoutMatchers, assert_, expect,
};
use crate::third_party::googletest::src::googlemock::src::gmock_cardinalities::{at_least, exactly};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::{log, log_is_visible};
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::{
    G_GMOCK_IMPLICIT_SEQUENCE, G_GMOCK_MUTEX, log_with_location, report_uninteresting_call,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, MatcherBase};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    PrintSmartPointer, UniversalPrinter, universal_print,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    DefaultValueHolderFactory, GTestMutexLock, Mutex,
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
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    print_as_action_result_embedder_stack_state, print_as_action_result_i32, print_as_action_result_usize,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{Action_2, Action_3};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{StringMatchResultListener, a};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Abstract base class of FunctionMocker.  This is the
/// type-agnostic part of the function mocker interface.  Its pure
/// virtual methods are implemented by FunctionMocker.
/// class UntypedFunctionMockerBase
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFunctionMockerBase {
    pub vptr: Ptr<rt::Table>,
    /// Address of the mock object this mock method belongs to.  Only
    /// valid after this mock method has been called or
    /// ON_CALL/EXPECT_CALL has been invoked on it.
    /// Protected by g_gmock_mutex.
    pub mock_obj: Ptr<rt::c_void>,
    /// Name of the function being mocked.  Only valid after this mock
    /// method has been called.
    /// Protected by g_gmock_mutex.
    pub name: Ptr<i8>,
    /// All default action specs for this function mocker.
    pub untyped_on_call_specs: vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>,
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
    pub unsafe fn clear_default_actions_locked(&self) {
        ((*self.p().cast::<Ptr<UntypedFunctionMockerBaseVtable>>()).clear_default_actions_locked)(self.p().raw())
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
        *mut Ptr<rt::c_void>,
        *mut bool,
        *mut ostream,
        *mut ostream,
    ) -> *const ExpectationBase,
    pub untyped_print_args: unsafe fn(*const UntypedFunctionMockerBase, *const rt::c_void, *mut ostream),
}

pub static UNTYPED_FUNCTION_MOCKER_BASE_VTABLE: rt::Const<(rt::VTable<UntypedFunctionMockerBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UntypedFunctionMockerBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub file: Ptr<i8>,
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
    pub unsafe fn new(a_file: Ptr<i8>, a_line: i32) -> Self {
        Self { file: a_file, line: a_line, last_clause: UntypedOnCallSpecBaseClause::None }
    }

    /// Where in the source file was the default action spec defined?
    #[inline]
    pub unsafe fn file(self) -> Ptr<i8> { self.file }

    #[inline]
    pub unsafe fn line(self) -> i32 { self.line }

    /// Asserts that the ON_CALL() statement has a certain property.
    #[inline]
    pub unsafe fn assert_spec_property(self, property: bool, failure_message: Ptr<string>) {
        assert_(property, self.file, self.line, failure_message);
    }

    /// Expects that the ON_CALL() statement has a certain property.
    #[inline]
    pub unsafe fn expect_spec_property(self, property: bool, failure_message: Ptr<string>) {
        expect(property, self.file, self.line, failure_message);
    }
}

pub trait Destroy_4: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_3: Sized {
    unsafe fn destroy(&self);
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
    ///       .with(multi-argument-matcher)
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
    pub extra_matcher: Matcher<Ptr<U>, U>,
    pub action: Action<V>,
}

rt::derives!([T: Copy, U: Copy, V: Copy] OnCallSpec<T, U, V>, base: UntypedOnCallSpecBase);

pub type OnCallSpec_2 =
    OnCallSpec<TupleMatcher<Matcher<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>, function_2<*mut Isolate>>;

impl<T: Copy, U: Copy, V: Copy> OnCallSpec<TupleMatcher<Matcher<T>>, U, V> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Action<V>: Destroy_4,
        MatcherBase<Ptr<U>, U>: gtest_matchers::Destroy,
        MatcherBase<T>: gtest_matchers::Destroy,
    {
        <Action<V> as Destroy_4>::destroy(&self.action);
        self.extra_matcher.destroy();
        self.matchers.destroy();
    }
}

#[cfg(feature = "unittests")]
pub type OnCallSpec_3 = OnCallSpec<
    TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>,
    TupleFnFunctionRef,
    function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>,
>;

impl<T: Copy> OnCallSpec<tuple_0, tuple_0, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Action<T>: Destroy_2,
    {
        <Action<T> as Destroy_2>::destroy(&self.action);
        self.extra_matcher.destroy();
    }

    /// Returns true if and only if the given arguments match the matchers.
    #[inline]
    pub unsafe fn matches_tuple(&self, args: Ptr<tuple_0>) -> bool {
        tuple_matches::<tuple_0, tuple_0, _, _, TuplePrefix0, _, _, _, _, _, _>(self.matchers, *args)
            && self.extra_matcher.matches(args)
    }
}

pub type OnCallSpec_4 = OnCallSpec<tuple_0, tuple_0, function_3<optional_2<EmbedderStackState>>>;

pub type OnCallSpec_5 = OnCallSpec<tuple_0, tuple_0, function_3<optional_2<i32>>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_6 = OnCallSpec<TupleIsolateMatcherObject, TupleIsolateLocal<Local<Object>>, function_17>;

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> OnCallSpec<TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>, W, X> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Action<X>: Destroy_3,
        MatcherBase<Ptr<W>, W>: gtest_matchers::Destroy,
        MatcherBase<U, V>: gtest_matchers::Destroy,
        MatcherBase<T>: gtest_matchers::Destroy,
    {
        <Action<X> as Destroy_3>::destroy(&self.action);
        self.extra_matcher.destroy();
        self.matchers.destroy();
    }
}

#[cfg(feature = "unittests")]
pub type OnCallSpec_7 =
    OnCallSpec<TupleIsolateMatcherSharedArrayBuffer, TupleIsolateLocal<Local<SharedArrayBuffer>>, function_18>;

pub type OnCallSpec_8 = OnCallSpec<
    TupleMatcher<Matcher<Ptr<Isolate>>>,
    tuple_1<Ptr<Isolate>>,
    function_2<*mut Isolate, MaybeLocal<Object>>,
>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_9 = OnCallSpec<
    TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>,
    TupleIsolateU32,
    function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
>;

pub type OnCallSpec_10 =
    OnCallSpec<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>;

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

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    OnCallSpec<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, Y, Z>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut X, Y, Z)>: Destroy_6,
        MatcherBase<Ptr<tuple<T, U, V>>, tuple<T, U, V>>: gtest_matchers::Destroy,
        MatcherBase<V, W>: gtest_matchers::Destroy,
        MatcherBase<U>: gtest_matchers::Destroy,
        MatcherBase<T>: gtest_matchers::Destroy,
    {
        self.action.destroy();
        self.extra_matcher.destroy();
        self.matchers.destroy();
    }
}

pub type OnCallSpec_16 = OnCallSpec<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>;

pub type OnCallSpec_17 =
    OnCallSpec<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>;

pub type OnCallSpec_18 = OnCallSpec<
    TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>,
    tuple_2<Ptr<Node>, Ptr<Node>>,
    function_5<*const __policy_storage, *mut Node, *mut Node>,
>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_19 =
    OnCallSpec<TupleNodeMatcherU32, tuple<Ptr<Node>, Ptr<Node>, u32>, function_7<*mut Node, *mut Node, u32>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_20 = OnCallSpec<
    TupleNodeMatcherNode,
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> Destroy for OnCallSpec<TupleMatcher<Matcher<T>>, U, V>
where
    Action<V>: Destroy_4,
    MatcherBase<Ptr<U>, U>: gtest_matchers::Destroy,
    MatcherBase<T>: gtest_matchers::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { OnCallSpec::<TupleMatcher<Matcher<T>>, U, V>::destroy(self) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Destroy for OnCallSpec<tuple_0, tuple_0, T>
where
    Action<T>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(&self) { OnCallSpec::<tuple_0, tuple_0, T>::destroy(self) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Destroy
    for OnCallSpec<TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>, W, X>
where
    Action<X>: Destroy_3,
    MatcherBase<Ptr<W>, W>: gtest_matchers::Destroy,
    MatcherBase<U, V>: gtest_matchers::Destroy,
    MatcherBase<T>: gtest_matchers::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { OnCallSpec::<TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>, W, X>::destroy(self) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> Destroy
    for OnCallSpec<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, Y, Z>>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut X, Y, Z)>: Destroy_6,
    MatcherBase<Ptr<tuple<T, U, V>>, tuple<T, U, V>>: gtest_matchers::Destroy,
    MatcherBase<V, W>: gtest_matchers::Destroy,
    MatcherBase<U>: gtest_matchers::Destroy,
    MatcherBase<T>: gtest_matchers::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        OnCallSpec::<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, Y, Z>>::destroy(
            self,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OnCallSpec_20 as Destroy: destroy(&self) = Self::destroy);

impl<T: Copy, U: Copy, V: Copy> OnCallSpec<T, U, V> {
    /// Constructs an OnCallSpec object from the information inside
    /// the parenthesis of an ON_CALL() statement.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(&self, a_file: Ptr<i8>, a_line: i32, matchers: Ptr<T>)
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
        Matcher<Ptr<U>, U>: ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>,
        V: gmock_actions::New,
    {
        *self.p().cast::<UntypedOnCallSpecBase>().m() = UntypedOnCallSpecBase::new(a_file, a_line);
        self.m().matchers = <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(matchers);
        a(self.extra_matcher.p());
        self.m().action = Action::<V>::new();
    }

    /// Implements the .will_by_default() clause.
    #[inline]
    pub unsafe fn will_by_default(&self, action: Ptr<Action<V>>) -> Ptr<Self>
    where
        Action<V>: IsDoDefault<()> + Assign,
    {
        {
            let a = (self.last_clause as i32) < UntypedOnCallSpecBaseClause::WillByDefault as i32;
            rt::scoped!(
                string,
                t = string::with_value(
                    c".WillByDefault() must appear exactly once in an ON_CALL().".p(),
                    rt::zeroed!(allocator<i8>)
                )
            );
            self.expect_spec_property(a, t.p());
        }
        self.m().last_clause = UntypedOnCallSpecBaseClause::WillByDefault;
        {
            let a = !<Action<V> as IsDoDefault<()>>::is_do_default(&action);
            rt::scoped!(
                string,
                t = string::with_value(c"DoDefault() cannot be used in ON_CALL().".p(), rt::zeroed!(allocator<i8>))
            );
            self.expect_spec_property(a, t.p());
        }
        <Action<V> as Assign>::assign(&self.action, action);
        self.p()
    }

    #[inline]
    pub unsafe fn matches<const N: usize, W: Copy, X: Copy, Y: Copy, const M: usize, Z: Copy, T2: Copy>(
        &self,
        args: Ptr<U>,
    ) -> bool
    where
        TuplePrefix<N>: gmock_matchers::Matches<Ptr<T>, Ptr<U>, T, U, W, X, Y, M, Z, T2>,
    {
        tuple_matches::<T, U, _, _, TuplePrefix<N>, W, X, Y, M, Z, T2>(self.matchers.p(), args)
            && self.extra_matcher.matches(args)
    }

    /// Returns the action specified by the user.
    #[inline]
    pub unsafe fn get_action(&self) -> Ptr<Action<V>> {
        {
            let a = matches!(self.last_clause, UntypedOnCallSpecBaseClause::WillByDefault);
            rt::scoped!(
                string,
                t = string::with_value(
                    c".WillByDefault() must appear exactly once in an ON_CALL().".p(),
                    rt::zeroed!(allocator<i8>)
                )
            );
            self.assert_spec_property(a, t.p());
        }
        self.action.p()
    }
}

pub trait Assign: Sized {
    unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>;
}

impl<T: Copy, U: Copy, V: Copy> Matches<T, (), (), (), 0, (), ()> for OnCallSpec<TupleMatcher<Matcher<U>>, T, V>
where
    TuplePrefix<1>: gmock_matchers::Matches<
            Ptr<TupleMatcher<Matcher<U>>>,
            Ptr<T>,
            TupleMatcher<Matcher<U>>,
            T,
            (),
            (),
            (),
            0,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn matches(&self, args: Ptr<T>) -> bool {
        OnCallSpec::<TupleMatcher<Matcher<U>>, T, V>::matches::<1, (), (), (), 0, (), ()>(self, args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, const N: usize, T2_2: Copy, T2_3: Copy>
    Matches<T, Y, Z, T2, N, T2_2, T2_3> for OnCallSpec<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T, X>
where
    TuplePrefix<2>: gmock_matchers::Matches<
            Ptr<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>>,
            Ptr<T>,
            TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>,
            T,
            Y,
            Z,
            T2,
            N,
            T2_2,
            T2_3,
        >,
{
    #[inline(always)]
    unsafe fn matches(&self, args: Ptr<T>) -> bool {
        OnCallSpec::<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T, X>::matches::<2, Y, Z, T2, N, T2_2, T2_3>(
            self, args,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> Matches<tuple<T, U, V>, (), (), (), 0, (), ()>
    for OnCallSpec<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, Y, Z>>
where
    TuplePrefix<3>: gmock_matchers::Matches<
            Ptr<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>>,
            Ptr<tuple<T, U, V>>,
            tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            tuple<T, U, V>,
            (),
            (),
            (),
            0,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn matches(&self, args: Ptr<tuple<T, U, V>>) -> bool {
        OnCallSpec::<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, Y, Z>>::matches::<
            3,
            (),
            (),
            (),
            0,
            (),
            (),
        >(self, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OnCallSpec_20 as Matches<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, (), (), (), 0, (), ()>: matches(&self, args: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>) -> bool = Self::matches::<4, (), (), (), 0, (), ()>);

impl<T: Copy> Matches<tuple_0, (), (), (), 0, (), ()> for OnCallSpec<tuple_0, tuple_0, T> {
    #[inline(always)]
    unsafe fn matches(&self, args: Ptr<tuple_0>) -> bool {
        OnCallSpec::<tuple_0, tuple_0, T>::matches_tuple(self, args)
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
    pub unsafe fn call(self, lhs: Ptr<Expectation>, rhs: Ptr<Expectation>) -> bool {
        lhs.expectation_base.get() < rhs.expectation_base.get()
    }
}

impl Expectation {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { expectation_base: shared_ptr::new_copy(other.expectation_base) }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.expectation_base.assign(other.expectation_base);
        self.p()
    }

    // The compiler-generated copy ctor and operator= work exactly as
    // intended, so we don't need to define our own.

    /// Returns true if and only if rhs references the same expectation as this
    /// object does.
    #[inline]
    pub unsafe fn eq(&self, rhs: Ptr<Self>) -> bool { eq_value(self.expectation_base, rhs.expectation_base) }

    #[inline]
    pub unsafe fn ne(&self, rhs: Ptr<Self>) -> bool { !self.eq(rhs) }

    /// Returns the expectation this object references.
    #[inline]
    pub unsafe fn expectation_base(&self) -> Ptr<shared_ptr<ExpectationBase>> { self.expectation_base.p() }
}

impl rt::Destroy for Expectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Expectation) { Expectation::destroy(&*this) }
}

rt::forward!(Expectation as NewWithZone<Ptr<Expectation>, false, (), (), (), false>: new(other: Ptr<Expectation>) -> Self = Self::new_copy);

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
    pub unsafe fn destroy(&self) { self.expectations.destroy_3(); }

    /// Constructs an empty set.
    #[inline]
    pub unsafe fn construct(&self) { self.expectations.construct(); }

    /// Implements the syntax
    ///   expectation_set += EXPECT_CALL(...);
    #[inline]
    pub unsafe fn add_assign(&self, e: Ptr<Expectation>) -> Ptr<Self> {
        self.expectations.insert_copy_3(e);
        self.p()
    }

    #[inline]
    pub unsafe fn begin(&self) -> __tree_const_iterator<Expectation, Ptr<__tree_node<Expectation, Expectation>>> {
        self.expectations.begin()
    }

    #[inline]
    pub unsafe fn end(&self) -> __tree_const_iterator<Expectation, Ptr<__tree_node<Expectation, Expectation>>> {
        self.expectations.end()
    }
}

impl rt::Destroy for ExpectationSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectationSet) { ExpectationSet::destroy(&*this) }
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
    pub unsafe fn destroy(&self) { self.last_expectation.destroy(); }

    /// Constructs an empty sequence.
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<Expectation>()).cast::<Expectation>();
        p.construct();
        Self {
            last_expectation: shared_ptr::with_ptr::<shared_ptr_shared_ptr_default_delete<Expectation, Expectation>>(p),
        }
    }
}

impl rt::Destroy for Sequence {
    #[inline(always)]
    unsafe fn destroy(this: *mut Sequence) { Sequence::destroy(&*this) }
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
    unsafe fn destroy(this: *mut InSequence) { InSequence::destroy(&*this) }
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
    pub vptr: Ptr<rt::Table>,
    /// This group of fields are part of the spec and won't change after
    /// an EXPECT_CALL() statement finishes.
    /// The file that contains the expectation.
    pub file: Ptr<i8>,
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
    pub untyped_actions: vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>,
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
    pub unsafe fn file(&self) -> Ptr<i8> { self.file }

    #[inline]
    pub unsafe fn line(&self) -> i32 { self.line }

    #[inline]
    pub unsafe fn source_text(&self) -> Ptr<i8> { self.source_text.c_str() }

    /// Returns the cardinality specified in the expectation spec.
    #[inline]
    pub unsafe fn cardinality(&self) -> Ptr<Cardinality> { self.cardinality.p() }

    /// Describes the source file location of this expectation.
    #[inline]
    pub unsafe fn describe_location_to(&self, os: Ptr<ostream>) {
        rt::object!(string, t = format_file_location(self.file(), self.line()));
        print_str(print_string(os, t), c" ".p());
    }

    /// If this mock method has an extra matcher (i.e. .with(matcher)),
    /// describes it to the ostream.
    #[inline(always)]
    pub unsafe fn maybe_describe_extra_matcher_to(&self, os: Ptr<ostream>) {
        ((*self.p().cast::<Ptr<ExpectationBaseVtable>>()).maybe_describe_extra_matcher_to)(self.p().raw(), os.raw())
    }

    /// Expects that the EXPECT_CALL() statement has the given property.
    #[inline]
    pub unsafe fn expect_spec_property(&self, property: bool, failure_message: Ptr<string>) {
        expect(property, self.file, self.line, failure_message);
    }

    /// Returns true if and only if the user specified the cardinality
    /// explicitly using a .times().
    #[inline]
    pub unsafe fn cardinality_specified(&self) -> bool { self.cardinality_specified }

    /// Sets the cardinality of this expectation spec.
    #[inline]
    pub unsafe fn set_cardinality(&self, a_cardinality: Cardinality) { self.cardinality.assign(a_cardinality); }

    /// Returns true if and only if this expectation is retired.
    #[inline]
    pub unsafe fn is_retired(&self) -> bool {
        G_GMOCK_MUTEX.p().assert_held();
        self.retired
    }

    /// Retires this expectation.
    #[inline]
    pub unsafe fn retire(&self) {
        G_GMOCK_MUTEX.p().assert_held();
        self.m().retired = true;
    }

    /// Returns a human-readable description of this expectation.
    /// Do not rely on this for correctness. It is only for human readability.
    #[inline]
    pub unsafe fn get_description(&self) -> Ptr<string> { self.description.p() }

    /// Returns true if and only if this expectation is satisfied.
    #[inline]
    pub unsafe fn is_satisfied(&self) -> bool {
        G_GMOCK_MUTEX.p().assert_held();
        self.cardinality().is_satisfied_by_call_count(self.call_count)
    }

    /// Returns true if and only if this expectation is saturated.
    #[inline]
    pub unsafe fn is_saturated(&self) -> bool {
        G_GMOCK_MUTEX.p().assert_held();
        self.cardinality().is_saturated_by_call_count(self.call_count)
    }

    /// Returns true if and only if this expectation is over-saturated.
    #[inline]
    pub unsafe fn is_over_saturated(&self) -> bool {
        G_GMOCK_MUTEX.p().assert_held();
        self.cardinality().is_over_saturated_by_call_count(self.call_count)
    }

    /// Returns the number this expectation has been invoked.
    #[inline]
    pub unsafe fn call_count(&self) -> i32 {
        G_GMOCK_MUTEX.p().assert_held();
        self.call_count
    }

    /// Increments the number this expectation has been invoked.
    #[inline]
    pub unsafe fn increment_call_count(&self) {
        G_GMOCK_MUTEX.p().assert_held();
        self.m().call_count = self.call_count.wrapping_add(1);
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
    type_info: ptr::null(),
    slots: ExpectationBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub owner: Ptr<FunctionMocker>,
    pub matchers: T,
    pub extra_matcher: Matcher<Ptr<U>, U>,
    pub repeated_action: Action<V>,
}

rt::derives!([T: Copy, U: Copy, V: Copy] TypedExpectation<T, U, V>, base: ExpectationBase);

pub type TypedExpectation_2 =
    TypedExpectation<TupleMatcher<Matcher<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>, function_2<*mut Isolate>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_3 = TypedExpectation<
    TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>,
    TupleFnFunctionRef,
    function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>,
>;

pub type TypedExpectation_4 = TypedExpectation<tuple_0, tuple_0, function_3<optional_2<EmbedderStackState>>>;

pub type TypedExpectation_5 = TypedExpectation<tuple_0, tuple_0, function_3<optional_2<i32>>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_6 =
    TypedExpectation<TupleIsolateMatcherObject, TupleIsolateLocal<Local<Object>>, function_17>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_7 =
    TypedExpectation<TupleIsolateMatcherSharedArrayBuffer, TupleIsolateLocal<Local<SharedArrayBuffer>>, function_18>;

pub type TypedExpectation_8 = TypedExpectation<
    TupleMatcher<Matcher<Ptr<Isolate>>>,
    tuple_1<Ptr<Isolate>>,
    function_2<*mut Isolate, MaybeLocal<Object>>,
>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_9 = TypedExpectation<
    TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>,
    TupleIsolateU32,
    function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
>;

pub type TypedExpectation_10 =
    TypedExpectation<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>;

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
    TypedExpectation<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>;

pub type TypedExpectation_17 = TypedExpectation<
    TupleMatcher<Matcher<Ptr<Node>>>,
    tuple_1<Ptr<Node>>,
    function<*const __policy_storage, *mut Node>,
>;

pub type TypedExpectation_18 = TypedExpectation<
    TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>,
    tuple_2<Ptr<Node>, Ptr<Node>>,
    function_5<*const __policy_storage, *mut Node, *mut Node>,
>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_19 =
    TypedExpectation<TupleNodeMatcherU32, tuple<Ptr<Node>, Ptr<Node>, u32>, function_7<*mut Node, *mut Node, u32>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_20 = TypedExpectation<
    TupleNodeMatcherNode,
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
>;

/// An adaptor that turns a OneAction<F> into something compatible with
/// Action<F>. Must be called at most once.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionAdaptor<T> {
    pub once_action: shared_ptr<OnceAction<T>>,
    pub _of: PhantomData<T>,
}

impl<T: Copy, U: Copy> ActionAdaptor<function_2<*mut T, U>> {
    #[inline]
    pub unsafe fn call(self, args: Ptr<T>) -> U { self.once_action.deref().call(args) }
}

impl<T: Copy, U: Copy> ActionAdaptor<function_4<*mut Isolate, T, U>> {
    #[inline]
    pub unsafe fn call<V: Copy>(self, args: Ptr<Isolate>, args_2: V) -> U
    where
        OnceAction<function_4<*mut Isolate, T, U>>: Call<V, U>,
    {
        <OnceAction<function_4<*mut Isolate, T, U>> as Call<V, U>>::call(&self.once_action.deref(), args, args_2)
    }
}

impl<T: Copy> rt::Destroy for ActionAdaptor<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ActionAdaptor<T>) { ActionAdaptor::<T>::destroy(&*this) }
}

impl<T: Copy, U: Copy, V: Copy> TypedExpectation<T, U, V> {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TypedExpectationVtable<T, U, V>>>()).delete)(self.p().raw()) }

    /// Implements the .times() clause.
    #[inline]
    pub unsafe fn times(&self, a_cardinality: Ptr<Cardinality>) -> Ptr<Self> {
        self.untyped_times(a_cardinality);
        self.p()
    }

    /// Implements the .times() clause.
    #[inline]
    pub unsafe fn times_i32(&self, n: i32) -> Ptr<Self> { self.times(Ptr::to(&mut rt::scoped(exactly(n)).0)) }

    /// Fallback overload: accept Action<F> objects and those actions that define
    /// `operator Action<F>` but not `operator OnceAction<F>`.
    ///
    /// This is templated in order to cause the overload above to be preferred
    /// when the input is convertible to either type.
    #[inline]
    pub unsafe fn will_once_action(&self, action: Ptr<Action<V>>) -> Ptr<Self>
    where
        V: NewMove,
    {
        self.expect_spec_property(
            self.last_clause as i32 <= ExpectationBaseClause::WillOnce as i32,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c".WillOnce() cannot appear after .WillRepeatedly() or .RetiresOnSaturation().".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        self.m().last_clause = ExpectationBaseClause::WillOnce;
        self.untyped_actions.push_back_move(
            rt::new_at(rt::operator_new(size_of::<Action<V>>()).cast::<Action<V>>(), Action::<V>::new_move(action))
                .cast(),
        );
        if !self.cardinality_specified() {
            self.set_cardinality(rt::scoped(exactly(self.untyped_actions.size() as i32)).0);
        }
        self.p()
    }

    /// Implements the .will_repeatedly() clause.
    #[inline]
    pub unsafe fn will_repeatedly(&self, action: Ptr<Action<V>>) -> Ptr<Self>
    where
        Action<V>: Assign,
    {
        if matches!(self.last_clause, ExpectationBaseClause::WillRepeatedly) {
            self.expect_spec_property(
                false,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c".WillRepeatedly() cannot appear more than once in an EXPECT_CALL().".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
        } else {
            self.expect_spec_property(
                (self.last_clause as i32) < ExpectationBaseClause::WillRepeatedly as i32,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c".WillRepeatedly() cannot appear after .RetiresOnSaturation().".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
        }
        self.m().last_clause = ExpectationBaseClause::WillRepeatedly;
        self.m().repeated_action_specified = true;
        <Action<V> as Assign>::assign(&self.repeated_action, action);
        if !self.cardinality_specified() {
            self.set_cardinality(rt::scoped(at_least(self.untyped_actions.size() as i32)).0);
        }
        // Now that no more action clauses can be specified, we check
        // whether their count makes sense.
        self.check_action_count_if_not_done();
        self.p()
    }

    /// Returns the action specified by the .will_repeatedly() clause.
    #[inline]
    pub unsafe fn repeated_action(&self) -> Ptr<Action<V>> { self.repeated_action.p() }

    /// If this mock method has an extra matcher (i.e. .with(matcher)),
    /// describes it to the ostream.
    #[inline]
    pub unsafe fn maybe_describe_extra_matcher_to(&self, os: Ptr<ostream>) {
        if self.extra_matcher_specified {
            print_str(os, c"    Expected args: ".p());
            self.extra_matcher.describe_to(os);
            print_str(os, c"\n".p());
        }
    }

    /// Returns an Expectation object that references and co-owns this
    /// expectation.
    #[inline]
    pub unsafe fn get_handle(&self, ret: Ptr<Expectation>) { self.owner.get_handle_of(ret, self.p().cast()); }

    // The following methods will be called only after the EXPECT_CALL()
    // statement finishes and when the current thread holds
    // g_gmock_mutex.

    /// Returns true if and only if this expectation matches the given arguments.
    #[inline]
    pub unsafe fn matches<const N: usize, W: Copy, X: Copy, Y: Copy, const M: usize, Z: Copy, T2: Copy>(
        &self,
        args: Ptr<U>,
    ) -> bool
    where
        TuplePrefix<N>: gmock_matchers::Matches<Ptr<T>, Ptr<U>, T, U, W, X, Y, M, Z, T2>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        tuple_matches::<T, U, _, _, TuplePrefix<N>, W, X, Y, M, Z, T2>(self.matchers.p(), args)
            && self.extra_matcher.matches(args)
    }

    /// Returns true if and only if this expectation should handle the given
    /// arguments.
    #[inline]
    pub unsafe fn should_handle_arguments<W: Copy, X: Copy, Y: Copy, const N: usize, Z: Copy, T2: Copy>(
        &self,
        args: Ptr<U>,
    ) -> bool
    where
        Self: Matches_2<U, W, X, Y, N, Z, T2>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no will_repeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        self.check_action_count_if_not_done();
        !self.is_retired()
            && self.all_prerequisites_are_satisfied()
            && <Self as Matches_2<U, W, X, Y, N, Z, T2>>::matches(self, args)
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
    >(
        &self,
        args: Ptr<U>,
        os: Ptr<ostream>,
    ) where
        TuplePrefix<N>: gmock_matchers::Matches<Ptr<T>, Ptr<U>, T, U, W, X, Y, M, Z, T2> + ExplainMatchFailuresTo<T, U>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        if self.is_retired() {
            print_str(
                print_str(os, c"         Expected: the expectation is active\n".p()),
                c"           Actual: it is retired\n".p(),
            );
        } else if !self.matches::<N, W, X, Y, M, Z, T2>(args) {
            if !tuple_matches::<T, U, _, _, TuplePrefix<N>, W, X, Y, M, Z, T2>(self.matchers.p(), args) {
                explain_match_failure_tuple_to::<_, _, N>(self.matchers.p(), args, os);
            }
            rt::object!(listener = StringMatchResultListener::construct());
            if !self.extra_matcher.match_and_explain(args, listener.cast()) {
                print_str(os, c"    Expected args: ".p());
                self.extra_matcher.describe_to(os);
                print_str(os, c"\n           Actual: don't match".p());
                {
                    rt::object!(string, t = listener.str());
                    print_if_not_empty(t, os);
                }
                print_str(os, c"\n".p());
            }
        } else if !self.all_prerequisites_are_satisfied() {
            print_str(
                print_str(
                    print_str(os, c"         Expected: all pre-requisites are satisfied\n".p()),
                    c"           Actual: the following immediate pre-requisites ".p(),
                ),
                c"are not satisfied:\n".p(),
            );
            rt::object!(unsatisfied_prereqs = ExpectationSet::construct());
            self.find_unsatisfied_prerequisites(unsatisfied_prereqs);
            let mut i: i32 = 0;
            let it = unsatisfied_prereqs.begin();
            while ne_tree_const_iterator(it, unsatisfied_prereqs.end()) {
                it.expectation_base().describe_location_to(os);
                print_str(print_str(os, c"pre-requisite #".p()).shl_i32(i), c"\n".p());
                i = i.wrapping_add(1);
                it.inc();
            }
            print_str(os, c"                   (end of pre-requisites)\n".p());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            print_str(os, c"The call matches the expectation.\n".p());
        }
    }

    /// Returns the action that should be taken for the current invocation.
    #[inline]
    pub unsafe fn get_current_action_3<W: Copy, X: Copy, Y: Copy, const N: usize, Z: Copy>(
        &self,
        mocker: Ptr<FunctionMocker>,
        args: Ptr<U>,
    ) -> Ptr<Action<V>>
    where
        OnCallSpec<T, U, V>: Matches<U, W, X, Y, N, Z, ()>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        let count = self.call_count();
        assert_(
            count >= 1,
            c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".p(),
            1186,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        let action_count = self.untyped_actions.size() as i32;
        if action_count > 0 && !self.repeated_action_specified && count > action_count {
            // If there is at least one will_once() and no will_repeatedly(),
            // we warn the user when the will_once() clauses ran out.
            rt::object!(ss = stringstream::construct());
            self.describe_location_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c"Actions ran out in ".p(),
                                        ),
                                        self.source_text(),
                                    ),
                                    c"...\n".p(),
                                ),
                                c"Called ".p(),
                            )
                            .shl_i32(count),
                            c" times, but only ".p(),
                        )
                        .shl_i32(action_count),
                        c" WillOnce()".p(),
                    ),
                    if action_count == 1 { c" is".p() } else { c"s are".p() },
                ),
                c" specified - ".p(),
            );
            mocker.describe_default_action_to_2::<_, T, V, W, X, Y, N, Z>(
                args,
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            );
            rt::object!(string, t = ss.str());
            log(LogSeverity::Warning, t, 1);
        }
        if count <= action_count {
            (*self.untyped_actions.index(count.wrapping_sub(1) as usize)).cast()
        } else {
            self.repeated_action()
        }
    }

    #[inline]
    pub unsafe fn get_current_action_4(&self, mocker: Ptr<FunctionMocker>, args: Ptr<U>) -> Ptr<Action<V>>
    where
        OnCallSpec<T, U, V>: Matches<U, (), (), (), 0, (), ()>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        let count = self.call_count();
        assert_(
            count >= 1,
            c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".p(),
            1186,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        let action_count = self.untyped_actions.size() as i32;
        if action_count > 0 && !self.repeated_action_specified && count > action_count {
            // If there is at least one will_once() and no will_repeatedly(),
            // we warn the user when the will_once() clauses ran out.
            rt::object!(ss = stringstream::construct());
            self.describe_location_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c"Actions ran out in ".p(),
                                        ),
                                        self.source_text(),
                                    ),
                                    c"...\n".p(),
                                ),
                                c"Called ".p(),
                            )
                            .shl_i32(count),
                            c" times, but only ".p(),
                        )
                        .shl_i32(action_count),
                        c" WillOnce()".p(),
                    ),
                    if action_count == 1 { c" is".p() } else { c"s are".p() },
                ),
                c" specified - ".p(),
            );
            mocker.describe_default_action_to_2::<_, T, V, (), (), (), 0, ()>(
                args,
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            );
            rt::object!(string, t = ss.str());
            log(LogSeverity::Warning, t, 1);
        }
        if count <= action_count {
            (*self.untyped_actions.index(count.wrapping_sub(1) as usize)).cast()
        } else {
            self.repeated_action()
        }
    }

    #[inline]
    pub unsafe fn get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<U>) -> Ptr<Action<V>>
    where
        OnCallSpec<T, U, V>: Matches<U, (), (), (), 0, (), ()>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        let count = self.call_count();
        assert_(
            count >= 1,
            c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".p(),
            1186,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        let action_count = self.untyped_actions.size() as i32;
        if action_count > 0 && !self.repeated_action_specified && count > action_count {
            // If there is at least one will_once() and no will_repeatedly(),
            // we warn the user when the will_once() clauses ran out.
            rt::object!(ss = stringstream::construct());
            self.describe_location_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c"Actions ran out in ".p(),
                                        ),
                                        self.source_text(),
                                    ),
                                    c"...\n".p(),
                                ),
                                c"Called ".p(),
                            )
                            .shl_i32(count),
                            c" times, but only ".p(),
                        )
                        .shl_i32(action_count),
                        c" WillOnce()".p(),
                    ),
                    if action_count == 1 { c" is".p() } else { c"s are".p() },
                ),
                c" specified - ".p(),
            );
            mocker.describe_default_action_to::<_, T, V, (), (), (), 0, (), ()>(
                args,
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            );
            rt::object!(string, t = ss.str());
            log(LogSeverity::Warning, t, 1);
        }
        if count <= action_count {
            (*self.untyped_actions.index(count.wrapping_sub(1) as usize)).cast()
        } else {
            self.repeated_action()
        }
    }

    #[inline]
    pub unsafe fn get_current_action_2<W: Copy, X: Copy, Y: Copy, const N: usize, Z: Copy, T2: Copy>(
        &self,
        mocker: Ptr<FunctionMocker>,
        args: Ptr<U>,
    ) -> Ptr<Action<V>>
    where
        OnCallSpec<T, U, V>: Matches<U, W, X, Y, N, Z, T2>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        let count = self.call_count();
        assert_(
            count >= 1,
            c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".p(),
            1186,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        let action_count = self.untyped_actions.size() as i32;
        if action_count > 0 && !self.repeated_action_specified && count > action_count {
            // If there is at least one will_once() and no will_repeatedly(),
            // we warn the user when the will_once() clauses ran out.
            rt::object!(ss = stringstream::construct());
            self.describe_location_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c"Actions ran out in ".p(),
                                        ),
                                        self.source_text(),
                                    ),
                                    c"...\n".p(),
                                ),
                                c"Called ".p(),
                            )
                            .shl_i32(count),
                            c" times, but only ".p(),
                        )
                        .shl_i32(action_count),
                        c" WillOnce()".p(),
                    ),
                    if action_count == 1 { c" is".p() } else { c"s are".p() },
                ),
                c" specified - ".p(),
            );
            mocker.describe_default_action_to::<_, T, V, W, X, Y, N, Z, T2>(
                args,
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            );
            rt::object!(string, t = ss.str());
            log(LogSeverity::Warning, t, 1);
        }
        if count <= action_count {
            (*self.untyped_actions.index(count.wrapping_sub(1) as usize)).cast()
        } else {
            self.repeated_action()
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
    pub unsafe fn get_action_for_arguments_2<W: Copy, X: Copy, Y: Copy, const N: usize, Z: Copy>(
        &self,
        mocker: Ptr<FunctionMocker>,
        args: Ptr<U>,
        what: Ptr<ostream>,
        why: Ptr<ostream>,
    ) -> Ptr<Action<V>>
    where
        OnCallSpec<T, U, V>: Matches<U, W, X, Y, N, Z, ()>,
        Self: GetCurrentActionIsolate<U, V>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        let expectation_description = self.get_description();
        if self.is_saturated() {
            // We have an excessive call.
            self.increment_call_count();
            print_str(what, c"Mock function ".p());
            if !expectation_description.empty() {
                print_str(print_string(print_str(what, c"\"".p()), expectation_description), c"\" ".p());
            }
            print_str(what, c"called more times than expected - ".p());
            mocker.describe_default_action_to_2::<_, T, V, W, X, Y, N, Z>(args, what);
            self.describe_call_count_to(why);
            return Ptr::null();
        }
        self.increment_call_count();
        self.retire_all_pre_requisites();
        if self.retires_on_saturation && self.is_saturated() {
            self.retire();
        }
        // Must be done after IncrementCount()!
        print_str(what, c"Mock function ".p());
        if !expectation_description.empty() {
            print_str(print_string(print_str(what, c"\"".p()), expectation_description), c"\" ".p());
        }
        print_str(print_str(print_str(what, c"call matches ".p()), self.source_text()), c"...\n".p());
        <Self as GetCurrentActionIsolate<U, V>>::get_current_action(self, mocker, args)
    }

    #[inline]
    pub unsafe fn get_action_for_arguments<W: Copy, X: Copy, Y: Copy, const N: usize, Z: Copy, T2: Copy>(
        &self,
        mocker: Ptr<FunctionMocker>,
        args: Ptr<U>,
        what: Ptr<ostream>,
        why: Ptr<ostream>,
    ) -> Ptr<Action<V>>
    where
        OnCallSpec<T, U, V>: Matches<U, W, X, Y, N, Z, T2>,
        Self: GetCurrentAction<U, V>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        let expectation_description = self.get_description();
        if self.is_saturated() {
            // We have an excessive call.
            self.increment_call_count();
            print_str(what, c"Mock function ".p());
            if !expectation_description.empty() {
                print_str(print_string(print_str(what, c"\"".p()), expectation_description), c"\" ".p());
            }
            print_str(what, c"called more times than expected - ".p());
            mocker.describe_default_action_to::<_, T, V, W, X, Y, N, Z, T2>(args, what);
            self.describe_call_count_to(why);
            return Ptr::null();
        }
        self.increment_call_count();
        self.retire_all_pre_requisites();
        if self.retires_on_saturation && self.is_saturated() {
            self.retire();
        }
        // Must be done after IncrementCount()!
        print_str(what, c"Mock function ".p());
        if !expectation_description.empty() {
            print_str(print_string(print_str(what, c"\"".p()), expectation_description), c"\" ".p());
        }
        print_str(print_str(print_str(what, c"call matches ".p()), self.source_text()), c"...\n".p());
        <Self as GetCurrentAction<U, V>>::get_current_action(self, mocker, args)
    }
}

impl<T: Copy, U: Copy> TypedExpectation<TupleMatcher<Matcher<Ptr<T>>>, tuple_1<Ptr<T>>, function_2<*mut T, U>> {
    /// Preferred, type-safe overload: consume anything that can be directly
    /// converted to a OnceAction, except for Action<F> objects themselves.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn will_once(&self, once_action: Ptr<OnceAction<function_2<*mut T, U>>>) -> Ptr<Self>
    where
        __allocation_guard<
            allocator<__shared_ptr_emplace<OnceAction<function_2<*mut T, U>>>>,
            __shared_ptr_emplace<OnceAction<function_2<*mut T, U>>>,
        >: rt::Destroy,
        function_2<*mut T, U>: rt::Destroy,
        Action<function_2<*mut T, U>>: rt::Destroy,
        __shared_ptr_emplace<OnceAction<function_2<*mut T, U>>>: ConstructWithValueString<
                OnceAction<function_2<*mut T, U>>,
                Ptr<OnceAction<function_2<*mut T, U>>>,
                OnceAction<function_2<*mut T, U>>,
            >,
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
            New_2 + ConstructTestBodyClosureStdFunctionAdaptor_2<ActionAdaptor<function_2<*mut T, U>>> + NewMove_2,
    {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a will_once action will not be called more
        // than once.
        rt::scoped!(
            ActionAdaptor<function_2<*mut T, U>>,
            t = ActionAdaptor::<function_2<*mut T, U>> {
                once_action: make_shared_with_arg::<
                    OnceAction<function_2<*mut T, U>>,
                    OnceAction<function_2<*mut T, U>>,
                    _,
                >(once_action),
                _of: PhantomData
            }
        );
        rt::object!(t_2 = Action::<function_2<*mut T, U>>::construct_from_action_adaptor(t.p()));
        self.will_once_action(t_2)
    }
}

impl<T: Copy> TypedExpectation<tuple_0, tuple_0, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn will_once(&self, once_action: Ptr<OnceAction<T>>) -> Ptr<Self>
    where
        __allocation_guard<allocator<__shared_ptr_emplace<OnceAction<T>>>, __shared_ptr_emplace<OnceAction<T>>>:
            rt::Destroy,
        Action<T>: rt::Destroy + Init<Ptr<ActionAdaptor<T>>, ActionAdaptor<T>>,
        __shared_ptr_emplace<OnceAction<T>>: ConstructWithValueString<OnceAction<T>, Ptr<OnceAction<T>>, OnceAction<T>>,
        T: gmock_actions::New + NewMove,
    {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a will_once action will not be called more
        // than once.
        rt::scoped!(
            ActionAdaptor<T>,
            t = ActionAdaptor::<T> {
                once_action: make_shared_with_arg::<OnceAction<T>, OnceAction<T>, _>(once_action),
                _of: PhantomData
            }
        );
        rt::object!(Action<T>, t_2 = Action::<T>::construct::<ActionAdaptor<T>, Ptr<ActionAdaptor<T>>>(t.p()));
        self.will_once_action(t_2)
    }

    #[inline]
    pub unsafe fn matches_tuple(&self, args: Ptr<tuple_0>) -> bool {
        G_GMOCK_MUTEX.p().assert_held();
        tuple_matches::<tuple_0, tuple_0, _, _, TuplePrefix0, _, _, _, _, _, _>(self.matchers, *args)
            && self.extra_matcher.matches(args)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_result_to_tuple(&self, args: Ptr<tuple_0>, os: Ptr<ostream>) {
        G_GMOCK_MUTEX.p().assert_held();
        if self.is_retired() {
            print_str(
                print_str(os, c"         Expected: the expectation is active\n".p()),
                c"           Actual: it is retired\n".p(),
            );
        } else if !self.matches_tuple(args) {
            if !tuple_matches::<tuple_0, tuple_0, _, _, TuplePrefix0, _, _, _, _, _, _>(self.matchers, *args) {}
            rt::object!(listener = StringMatchResultListener::construct());
            if !self.extra_matcher.match_and_explain(args, listener.cast()) {
                print_str(os, c"    Expected args: ".p());
                self.extra_matcher.describe_to(os);
                print_str(os, c"\n           Actual: don't match".p());
                {
                    rt::object!(string, t = listener.str());
                    print_if_not_empty(t, os);
                }
                print_str(os, c"\n".p());
            }
        } else if !self.all_prerequisites_are_satisfied() {
            print_str(
                print_str(
                    print_str(os, c"         Expected: all pre-requisites are satisfied\n".p()),
                    c"           Actual: the following immediate pre-requisites ".p(),
                ),
                c"are not satisfied:\n".p(),
            );
            rt::object!(unsatisfied_prereqs = ExpectationSet::construct());
            self.find_unsatisfied_prerequisites(unsatisfied_prereqs);
            let mut i: i32 = 0;
            let it = unsatisfied_prereqs.begin();
            while ne_tree_const_iterator(it, unsatisfied_prereqs.end()) {
                it.expectation_base().describe_location_to(os);
                print_str(print_str(os, c"pre-requisite #".p()).shl_i32(i), c"\n".p());
                i = i.wrapping_add(1);
                it.inc();
            }
            print_str(os, c"                   (end of pre-requisites)\n".p());
        } else {
            // This line is here just for completeness' sake.  It will never
            // be executed as currently the ExplainMatchResultTo() function
            // is called only when the mock function call does NOT match the
            // expectation.
            print_str(os, c"The call matches the expectation.\n".p());
        }
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    TypedExpectation<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<T>>, U, function_4<*mut Isolate, V, W>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn will_once(&self, once_action: Ptr<OnceAction<function_4<*mut Isolate, V, W>>>) -> Ptr<Self>
    where
        __allocation_guard<
            allocator<__shared_ptr_emplace<OnceAction<function_4<*mut Isolate, V, W>>>>,
            __shared_ptr_emplace<OnceAction<function_4<*mut Isolate, V, W>>>,
        >: rt::Destroy,
        function_4<*mut Isolate, V, W>: rt::Destroy,
        Action<function_4<*mut Isolate, V, W>>: rt::Destroy,
        __shared_ptr_emplace<OnceAction<function_4<*mut Isolate, V, W>>>: ConstructWithValueString<
                OnceAction<function_4<*mut Isolate, V, W>>,
                Ptr<OnceAction<function_4<*mut Isolate, V, W>>>,
                OnceAction<function_4<*mut Isolate, V, W>>,
            >,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, V) -> W>:
            New_5
                + ConstructTestBodyClosureStdFunctionAdaptor<ActionAdaptor<function_4<*mut Isolate, V, W>>>
                + NewMove_4,
    {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a will_once action will not be called more
        // than once.
        rt::scoped!(
            ActionAdaptor<function_4<*mut Isolate, V, W>>,
            t = ActionAdaptor::<function_4<*mut Isolate, V, W>> {
                once_action: make_shared_with_arg::<
                    OnceAction<function_4<*mut Isolate, V, W>>,
                    OnceAction<function_4<*mut Isolate, V, W>>,
                    _,
                >(once_action),
                _of: PhantomData
            }
        );
        rt::object!(t_2 = Action::<function_4<*mut Isolate, V, W>>::construct_from_action_adaptor(t.p()));
        self.will_once_action(t_2)
    }
}

impl<T: Copy> ActionAdaptor<T> {
    #[inline]
    pub unsafe fn new_copy(other: Self) -> Self {
        Self { once_action: shared_ptr::new_copy(other.once_action), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { once_action: shared_ptr::new_move(other.once_action.p()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.once_action.destroy(); }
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
    TypedExpectationVtable<TupleMatcher<Matcher<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>, function_2<*mut Isolate>>;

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
    TupleMatcher<Matcher<Ptr<Isolate>>>,
    tuple_1<Ptr<Isolate>>,
    function_2<*mut Isolate, MaybeLocal<Object>>,
>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_6 = TypedExpectationVtable<
    TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>,
    TupleIsolateU32,
    function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>,
>;

pub type TypedExpectationVtable_7 =
    TypedExpectationVtable<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>, function_2<*mut Node, Reduction>>;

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
    TypedExpectationVtable<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>;

pub type TypedExpectationVtable_12 = TypedExpectationVtable<
    TupleMatcher<Matcher<Ptr<Node>>>,
    tuple_1<Ptr<Node>>,
    function<*const __policy_storage, *mut Node>,
>;

pub type TypedExpectationVtable_13 = TypedExpectationVtable<
    TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>,
    tuple_2<Ptr<Node>, Ptr<Node>>,
    function_5<*const __policy_storage, *mut Node, *mut Node>,
>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_14 = TypedExpectationVtable<
    TupleNodeMatcherNode,
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    function_9<*mut Node, *mut Node, *mut Node, *mut Node>,
>;

#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_2 as Construct<TupleMatcher<Matcher<Ptr<Isolate>>>>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleMatcher<Matcher<Ptr<Isolate>>>>) = Self::construct_isolate);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation<tuple_0, tuple_0, function_3<usize>> as Construct<tuple_0>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<tuple_0>) = Self::construct_tuple);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_6 as Construct<TupleIsolateMatcherObject>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleIsolateMatcherObject>) = Self::construct_isolate);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_7 as Construct<TupleIsolateMatcherSharedArrayBuffer>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleIsolateMatcherSharedArrayBuffer>) = Self::construct_isolate);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_8 as Construct<TupleMatcher<Matcher<Ptr<Isolate>>>>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleMatcher<Matcher<Ptr<Isolate>>>>) = Self::construct_isolate_2);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_9 as Construct<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>>) = Self::construct_isolate);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_10 as Construct<TupleMatcher<Matcher<Ptr<Node>>>>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleMatcher<Matcher<Ptr<Node>>>>) = Self::construct_node);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation<tuple_0, tuple_0, function_6> as Construct<tuple_0>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<tuple_0>) = Self::construct_tuple);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_12 as Construct<TupleMatcher<Matcher<GCConfig>>>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleMatcher<Matcher<GCConfig>>>) = Self::construct_gc_config);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_13 as Construct<TupleMatcher<Matcher<f64>>>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleMatcher<Matcher<f64>>>) = Self::construct_f64);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_15 as Construct<TupleTaskMatcherSourceLocation>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleTaskMatcherSourceLocation>) = Self::construct_task);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_16 as Construct<TupleMatcher<Matcher<usize>>>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleMatcher<Matcher<usize>>>) = Self::construct_usize);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_17 as Construct<TupleMatcher<Matcher<Ptr<Node>>>>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleMatcher<Matcher<Ptr<Node>>>>) = Self::construct_node);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_18 as Construct<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>>) = Self::construct_node);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_20 as Construct<TupleNodeMatcherNode>: construct(&self, owner: Ptr<FunctionMocker>, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>, m: Ptr<TupleNodeMatcherNode>) = Self::construct_node);

pub type ActionAdaptor_2 = ActionAdaptor<function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>;

impl<T: Copy> NewCopyTestBodyClosure for ActionAdaptor<T> {
    #[inline(always)]
    unsafe fn new_copy(other: Self) -> Self { ActionAdaptor::<T>::new_copy(other) }
}

impl<T: Copy> NewMoveActionAdaptor<Ptr<ActionAdaptor<T>>> for ActionAdaptor<T> {
    #[inline(always)]
    unsafe fn new_move(other: Ptr<ActionAdaptor<T>>) -> Self { ActionAdaptor::<T>::new_move(other) }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(&self, args: Ptr<Isolate>, args_2: T) -> U;
}

impl<T: Copy, U: Copy, V: Copy> Matches_2<T, (), (), (), 0, (), ()> for TypedExpectation<TupleMatcher<Matcher<U>>, T, V>
where
    TuplePrefix<1>: gmock_matchers::Matches<
            Ptr<TupleMatcher<Matcher<U>>>,
            Ptr<T>,
            TupleMatcher<Matcher<U>>,
            T,
            (),
            (),
            (),
            0,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn matches(&self, args: Ptr<T>) -> bool {
        TypedExpectation::<TupleMatcher<Matcher<U>>, T, V>::matches::<1, (), (), (), 0, (), ()>(self, args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, const N: usize, T2_2: Copy, T2_3: Copy>
    Matches_2<T, Y, Z, T2, N, T2_2, T2_3> for TypedExpectation<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T, X>
where
    TuplePrefix<2>: gmock_matchers::Matches<
            Ptr<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>>,
            Ptr<T>,
            TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>,
            T,
            Y,
            Z,
            T2,
            N,
            T2_2,
            T2_3,
        >,
{
    #[inline(always)]
    unsafe fn matches(&self, args: Ptr<T>) -> bool {
        TypedExpectation::<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T, X>::matches::<2, Y, Z, T2, N, T2_2, T2_3>(
            self, args,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> Matches_2<tuple<T, U, V>, (), (), (), 0, (), ()>
    for TypedExpectation<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, Y, Z>>
where
    TuplePrefix<3>: gmock_matchers::Matches<
            Ptr<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>>,
            Ptr<tuple<T, U, V>>,
            tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            tuple<T, U, V>,
            (),
            (),
            (),
            0,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn matches(&self, args: Ptr<tuple<T, U, V>>) -> bool {
        TypedExpectation::<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, Y, Z>>::matches::<3, (), (), (), 0, (), ()>(self, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_20 as Matches_2<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, (), (), (), 0, (), ()>: matches(&self, args: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>) -> bool = Self::matches::<4, (), (), (), 0, (), ()>);

impl<T: Copy> Matches_2<tuple_0, (), (), (), 0, (), ()> for TypedExpectation<tuple_0, tuple_0, T> {
    #[inline(always)]
    unsafe fn matches(&self, args: Ptr<tuple_0>) -> bool {
        TypedExpectation::<tuple_0, tuple_0, T>::matches_tuple(self, args)
    }
}

pub trait Matches_2<T, U, V, W, const N: usize, X, Y>: Sized {
    unsafe fn matches(&self, args: Ptr<T>) -> bool;
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> ExplainMatchResultTo<T, (), (), (), 0, (), ()>
    for TypedExpectation<TupleMatcher<Matcher<U>>, T, V>
where
    TuplePrefix<1>: gmock_matchers::Matches<
            Ptr<TupleMatcher<Matcher<U>>>,
            Ptr<T>,
            TupleMatcher<Matcher<U>>,
            T,
            (),
            (),
            (),
            0,
            (),
            (),
        > + ExplainMatchFailuresTo<TupleMatcher<Matcher<U>>, T>,
{
    #[inline(always)]
    unsafe fn explain_match_result_to(&self, args: Ptr<T>, os: Ptr<ostream>) {
        TypedExpectation::<TupleMatcher<Matcher<U>>, T, V>::explain_match_result_to::<1, (), (), (), 0, (), ()>(
            self, args, os,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, const N: usize, T2_2: Copy, T2_3: Copy>
    ExplainMatchResultTo<T, Y, Z, T2, N, T2_2, T2_3>
    for TypedExpectation<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T, X>
where
    TuplePrefix<2>: gmock_matchers::Matches<
            Ptr<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>>,
            Ptr<T>,
            TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>,
            T,
            Y,
            Z,
            T2,
            N,
            T2_2,
            T2_3,
        > + ExplainMatchFailuresTo<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T>,
{
    #[inline(always)]
    unsafe fn explain_match_result_to(&self, args: Ptr<T>, os: Ptr<ostream>) {
        TypedExpectation::<TupleMatcherMatcher<Matcher<U>, Matcher<V, W>>, T, X>::explain_match_result_to::<
            2,
            Y,
            Z,
            T2,
            N,
            T2_2,
            T2_3,
        >(self, args, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    ExplainMatchResultTo<tuple<T, U, V>, (), (), (), 0, (), ()>
    for TypedExpectation<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, Y, Z>>
where
    TuplePrefix<3>: gmock_matchers::Matches<
            Ptr<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>>,
            Ptr<tuple<T, U, V>>,
            tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            tuple<T, U, V>,
            (),
            (),
            (),
            0,
            (),
            (),
        > + ExplainMatchFailuresTo<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>>,
{
    #[inline(always)]
    unsafe fn explain_match_result_to(&self, args: Ptr<tuple<T, U, V>>, os: Ptr<ostream>) {
        TypedExpectation::<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple<T, U, V>, function_7<*mut X, Y, Z>>::explain_match_result_to::<3, (), (), (), 0, (), ()>(self, args, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_20 as ExplainMatchResultTo<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, (), (), (), 0, (), ()>: explain_match_result_to(&self, args: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, os: Ptr<ostream>) = Self::explain_match_result_to::<4, (), (), (), 0, (), ()>);

#[cfg(feature = "unittests")]
impl<T: Copy> ExplainMatchResultTo<tuple_0, (), (), (), 0, (), ()> for TypedExpectation<tuple_0, tuple_0, T> {
    #[inline(always)]
    unsafe fn explain_match_result_to(&self, args: Ptr<tuple_0>, os: Ptr<ostream>) {
        TypedExpectation::<tuple_0, tuple_0, T>::explain_match_result_to_tuple(self, args, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> GetCurrentActionIsolate<tuple_1<Ptr<T>>, function_2<*mut T, U>>
    for TypedExpectation<TupleMatcher<Matcher<Ptr<T>>>, tuple_1<Ptr<T>>, function_2<*mut T, U>>
{
    #[inline(always)]
    unsafe fn get_current_action(
        &self,
        mocker: Ptr<FunctionMocker>,
        args: Ptr<tuple_1<Ptr<T>>>,
    ) -> Ptr<Action<function_2<*mut T, U>>> {
        TypedExpectation::<TupleMatcher<Matcher<Ptr<T>>>, tuple_1<Ptr<T>>, function_2<*mut T, U>>::get_current_action_3::<
            (),
            (),
            (),
            0,
            (),
        >(self, mocker, args)
    }
}

rt::forward!(TypedExpectation<tuple_0, tuple_0, function_3<*const i8>> as GetCurrentActionIsolate<tuple_0, function_3<*const i8>>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<tuple_0>) -> Ptr<Action<function_3<*const i8>>> = Self::get_current_action_3::<(), (), (), 0, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    GetCurrentActionIsolate<TupleIsolateLocal<Local<T>>, function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>
    for TypedExpectation<
        TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<Local<T>>>,
        TupleIsolateLocal<Local<T>>,
        function_4<*mut Isolate, *mut Local<T>, Maybe<U>>,
    >
{
    #[inline(always)]
    unsafe fn get_current_action(
        &self,
        mocker: Ptr<FunctionMocker>,
        args: Ptr<TupleIsolateLocal<Local<T>>>,
    ) -> Ptr<Action<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>> {
        TypedExpectation::<
            TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<Local<T>>>,
            TupleIsolateLocal<Local<T>>,
            function_4<*mut Isolate, *mut Local<T>, Maybe<U>>,
        >::get_current_action_3::<TuplePrefix<1>, Local<T>, TuplePrefix0, 1, Ptr<Isolate>>(self, mocker, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_9 as GetCurrentActionIsolate<TupleIsolateU32, function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<TupleIsolateU32>) -> Ptr<Action_2> = Self::get_current_action_3::<TuplePrefix<1>, u32, TuplePrefix0, 1, Ptr<Isolate>>);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_3 as GetCurrentActionIsolate<TupleFnFunctionRef, function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<TupleFnFunctionRef>) -> Ptr<Action<function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>>> = Self::get_current_action_4);

impl<T: Copy> GetCurrentActionIsolate<tuple_0, function_3<optional_2<T>>>
    for TypedExpectation<tuple_0, tuple_0, function_3<optional_2<T>>>
{
    #[inline(always)]
    unsafe fn get_current_action(
        &self,
        mocker: Ptr<FunctionMocker>,
        args: Ptr<tuple_0>,
    ) -> Ptr<Action<function_3<optional_2<T>>>> {
        TypedExpectation::<tuple_0, tuple_0, function_3<optional_2<T>>>::get_current_action_4(self, mocker, args)
    }
}

rt::forward!(TypedExpectation<tuple_0, tuple_0, function_3<usize>> as GetCurrentActionIsolate<tuple_0, function_3<usize>>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<tuple_0>) -> Ptr<Action<function_3<usize>>> = Self::get_current_action_4);
rt::forward!(TypedExpectation<tuple_0, tuple_0, function_6> as GetCurrentAction<tuple_0, function_6>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<tuple_0>) -> Ptr<Action<function_6>> = Self::get_current_action);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_13 as GetCurrentAction<TupleF64, function<*const __policy_storage, f64>>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<TupleF64>) -> Ptr<Action<function<*const __policy_storage, f64>>> = Self::get_current_action);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_17 as GetCurrentAction<tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<tuple_1<Ptr<Node>>>) -> Ptr<Action<function<*const __policy_storage, *mut Node>>> = Self::get_current_action);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_18 as GetCurrentAction<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>) -> Ptr<Action<function_5<*const __policy_storage, *mut Node, *mut Node>>> = Self::get_current_action);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_19 as GetCurrentAction<tuple<Ptr<Node>, Ptr<Node>, u32>, function_7<*mut Node, *mut Node, u32>>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>) -> Ptr<Action<function_7<*mut Node, *mut Node, u32>>> = Self::get_current_action);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_20 as GetCurrentAction<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>) -> Ptr<Action_3> = Self::get_current_action);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_11 as GetCurrentAction<TupleEmbedderStackState, function<*const __policy_storage, i32>>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<TupleEmbedderStackState>) -> Ptr<Action<function<*const __policy_storage, i32>>> = Self::get_current_action_2::<(), (), (), 0, (), ()>);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_12 as GetCurrentAction<TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<TupleGCConfig>) -> Ptr<Action<function<*const __policy_storage, *mut GCConfig>>> = Self::get_current_action_2::<(), (), (), 0, (), ()>);

#[cfg(feature = "unittests")]
impl<T: Copy>
    GetCurrentAction<
        TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
        function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    >
    for TypedExpectation<
        TupleMatcherMatcher<Matcher<unique_ptr<T, default_delete<T>>>, Matcher<Ptr<SourceLocation>, SourceLocation>>,
        TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
        function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    >
{
    #[inline(always)]
    unsafe fn get_current_action(
        &self,
        mocker: Ptr<FunctionMocker>,
        args: Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
    ) -> Ptr<Action<function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>>>
    {
        TypedExpectation::<
            TupleMatcherMatcher<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<Ptr<SourceLocation>, SourceLocation>,
            >,
            TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
            function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>,
        >::get_current_action_2::<
            TuplePrefix<1>,
            Ptr<SourceLocation>,
            SourceLocation,
            1,
            TuplePrefix0,
            unique_ptr<T, default_delete<T>>,
        >(self, mocker, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation<TupleTaskMatcherF64, TupleTask, function_31> as GetCurrentAction<TupleTask, function_31>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<TupleTask>) -> Ptr<Action<function_31>> = Self::get_current_action_2::<(), (), (), 0, (), ()>);
#[cfg(feature = "unittests")]
rt::forward!(TypedExpectation_16 as GetCurrentAction<tuple_1_3, function<*const __policy_storage, usize>>: get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<tuple_1_3>) -> Ptr<Action<function<*const __policy_storage, usize>>> = Self::get_current_action_2::<(), (), (), 0, (), ()>);

pub trait GetCurrentActionIsolate<T, U>: Sized {
    unsafe fn get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<T>) -> Ptr<Action<U>>;
}

pub trait GetCurrentAction<T, U>: Sized {
    unsafe fn get_current_action(&self, mocker: Ptr<FunctionMocker>, args: Ptr<T>) -> Ptr<Action<U>>;
}

/// class MockSpec
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockSpec<T> {
    /// The function mocker that owns this spec.
    pub function_mocker: Ptr<FunctionMocker>,
    /// The argument matchers specified in the spec.
    pub matchers: T,
}

impl<T: Copy> MockSpec<TupleMatcher<Matcher<T>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        MatcherBase<T>: gtest_matchers::Destroy,
    {
        self.matchers.destroy();
    }
}

impl<T: Copy, U: Copy, V: Copy> MockSpec<TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        MatcherBase<U, V>: gtest_matchers::Destroy,
        MatcherBase<T>: gtest_matchers::Destroy,
    {
        self.matchers.destroy();
    }
}

pub type MockSpec_2 = MockSpec<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>>;

pub type MockSpec_3 = MockSpec<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>>;

impl<T: Copy> MockSpec<T> {
    /// Constructs a MockSpec object, given the function mocker object
    /// that the spec is associated with.
    #[inline]
    pub unsafe fn new(function_mocker: Ptr<FunctionMocker>, matchers: Ptr<T>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self { function_mocker, matchers: <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(matchers) }
    }

    /// Adds a new default action spec to the function mocker and returns
    /// the newly created spec. .will_by_default() must be called on the returned
    /// object.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_default_action_set_at<U: Copy, V: Copy>(
        &self,
        file: Ptr<i8>,
        line: i32,
        obj: Ptr<i8>,
        call: Ptr<i8>,
    ) -> Ptr<OnCallSpec<T, U, V>>
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
        Matcher<Ptr<U>, U>: ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>,
        V: gmock_actions::New,
    {
        {
            rt::scoped!(string, t = string::with_value(c"ON_CALL(".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_4 = add_string(t.p(), obj));
            rt::object!(string, t_3 = add_string(t_4, c", ".p()));
            rt::object!(string, t_2 = add_string(t_3, call));
            rt::object!(string, t_5 = add_string(t_2, c") invoked".p()));
            log_with_location(LogSeverity::Info, file, line, t_5);
        }
        self.function_mocker.add_new_on_call_spec::<_, U, V>(file, line, self.matchers.p())
    }

    /// Adds a new expectation spec to the function mocker and returns
    /// the newly created spec.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_expected_at<U: Copy, V: Copy>(
        &self,
        file: Ptr<i8>,
        line: i32,
        obj: Ptr<i8>,
        call: Ptr<i8>,
    ) -> Ptr<TypedExpectation<T, U, V>>
    where
        unique_ptr<TypedExpectation<T, U, V>, default_delete<TypedExpectation<T, U, V>>>: rt::Destroy,
        TypedExpectation<T, U, V>: Construct<T>,
        __shared_ptr_pointer<
            Ptr<TypedExpectation<T, U, V>>,
            shared_ptr_shared_ptr_default_delete<ExpectationBase, TypedExpectation<T, U, V>>,
            allocator<TypedExpectation<T, U, V>>,
        >: NewWithMockTaskRunner<TypedExpectation<T, U, V>, ExpectationBase>,
    {
        let mut source_text = rt::room!(string);
        {
            rt::scoped!(string, t = string::with_value(c"EXPECT_CALL(".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = add_string(t.p(), obj));
            rt::object!(string, t_2 = add_string(t_3, c", ".p()));
            rt::object!(string, t_4 = add_string(t_2, call));
            add_string(source_text.p(), t_4, c")".p());
        }
        let _source_text = rt::guard(source_text.p());
        {
            rt::object!(string, t = add_string_copy(source_text.p(), c" invoked".p()));
            log_with_location(LogSeverity::Info, file, line, t);
        }
        self.function_mocker.add_new_expectation::<_, U, V>(file, line, source_text.p(), self.matchers.p())
    }

    /// This operator overload is used to swallow the superfluous parameter list
    /// introduced by the ON/EXPECT_CALL macros. See the macro comments for more
    /// explanation.
    #[inline]
    pub unsafe fn call(&self, p1: WithoutMatchers, p2: Ptr<rt::c_void>) -> Ptr<Self> { self.p() }
}

impl MockSpec<tuple_0> {
    #[inline]
    pub unsafe fn new_tuple(function_mocker: Ptr<FunctionMocker>, matchers: tuple_0) -> Self {
        Self { function_mocker, matchers }
    }
}

/// Prints the held value as an action's result to os.
pub unsafe fn print_as_action_result_2<T: Copy>(result: Ptr<T>, os: Ptr<ostream>)
where
    UniversalPrinter: Print<T>,
{
    print_str(os, c"\n          Returns: ".p());
    // T may be a reference type, so we don't use universal_print().
    <UniversalPrinter as Print<T>>::print(*result, os);
}

pub unsafe fn print_as_action_result<T: Copy>(result: Ptr<T>, os: Ptr<ostream>) {
    print_str(os, c"\n          Returns: ".p());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinter::print_3(result, os);
}

pub trait Print<T>: Sized {
    unsafe fn print(value: T, os: Ptr<ostream>);
}

rt::forward!(Ptr<bool> as PrintAsActionResult: print_as_action_result(result: Self, os: Ptr<ostream>) = print_as_action_result_2::<bool>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Ptr<i8>> as PrintAsActionResult: print_as_action_result(result: Self, os: Ptr<ostream>) = print_as_action_result_2::<Ptr<i8>>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<optional_2<EmbedderStackState>> as PrintAsActionResult: print_as_action_result(result: Self, os: Ptr<ostream>) = print_as_action_result_embedder_stack_state);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<optional_2<i32>> as PrintAsActionResult: print_as_action_result(result: Self, os: Ptr<ostream>) = print_as_action_result_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<usize> as PrintAsActionResult: print_as_action_result(result: Self, os: Ptr<ostream>) = print_as_action_result_usize);

impl<T: Copy> PrintAsActionResult for Ptr<Maybe<T>> {
    #[inline(always)]
    unsafe fn print_as_action_result(result: Self, os: Ptr<ostream>) { print_as_action_result::<Maybe<T>>(result, os) }
}

impl<T: Copy> PrintAsActionResult for Ptr<MaybeLocal<T>> {
    #[inline(always)]
    unsafe fn print_as_action_result(result: Self, os: Ptr<ostream>) {
        print_as_action_result::<MaybeLocal<T>>(result, os)
    }
}

rt::forward!(Ptr<Reduction> as PrintAsActionResult: print_as_action_result(result: Self, os: Ptr<ostream>) = print_as_action_result::<Reduction>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UninterestingCallCleanupHandler {
    pub reaction: CallReaction,
    pub ss: Ptr<stringstream>,
}

impl UninterestingCallCleanupHandler {
    #[inline]
    pub unsafe fn destroy(&self) {
        let reaction = self.reaction;
        rt::object!(string, t = self.ss.str());
        report_uninteresting_call(reaction, t);
    }
}

impl rt::Destroy for UninterestingCallCleanupHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UninterestingCallCleanupHandler) { UninterestingCallCleanupHandler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureCleanupHandler {
    pub ss: Ptr<stringstream>,
    pub why: Ptr<stringstream>,
    pub loc: Ptr<stringstream>,
    pub untyped_expectation: Ptr<ExpectationBase>,
    pub found: bool,
    pub is_excessive: bool,
}

impl FailureCleanupHandler {
    #[inline]
    pub unsafe fn destroy(&self) {
        {
            rt::temp!(t, string);
            print_string(print_str(self.ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p()), {
                self.why.str(t.p());
                t.live()
            });
        }
        if !self.found {
            // No expectation matches this call - reports a failure.
            rt::object!(string, t = self.ss.str());
            expect(false, Ptr::null(), -1, t);
        } else if self.is_excessive {
            // We had an upper-bound violation and the failure message is in ss.
            let a = self.untyped_expectation.file();
            let a_2 = self.untyped_expectation.line();
            rt::object!(string, t = self.ss.str());
            expect(false, a, a_2, t);
        } else {
            // We had an expected call and the matching expectation is
            // described in ss.
            rt::object!(string, t = self.loc.str());
            rt::object!(string, t_2 = self.ss.str());
            rt::object!(string, t_3 = add_string_string(t, t_2));
            log(LogSeverity::Info, t_3, 2);
        }
    }
}

impl rt::Destroy for FailureCleanupHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FailureCleanupHandler) { FailureCleanupHandler::destroy(&*this) }
}

/// class FunctionMocker
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionMocker {
    pub base: UntypedFunctionMockerBase,
}

rt::derives!(FunctionMocker, base: UntypedFunctionMockerBase);

impl FunctionMocker {
    /// The destructor verifies that all expectations on this mock
    /// function have been satisfied.  If not, it will report Google Test
    /// non-fatal failures for the violations.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy<T: Copy, U: Copy, V: Copy>(&self)
    where
        OnCallSpec<T, U, V>: Destroy,
    {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            self.verify_and_clear_expectations_locked();
            Mock::unregister_locked(self.p().cast());
            self.clear_default_actions_locked::<T, U, V>();
        }
        UntypedFunctionMockerBase::destroy(self);
    }

    /// Returns the ON_CALL spec that matches this mock function with the
    /// given arguments; returns NULL if no matching ON_CALL is found.
    /// L = *
    #[inline]
    pub unsafe fn find_on_call_spec<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
        T2: Copy,
    >(
        &self,
        args: Ptr<T>,
    ) -> Ptr<OnCallSpec<U, T, V>>
    where
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, T2>,
    {
        let it = self.untyped_on_call_specs.rbegin();
        while ne_ptr___wrap_iter(it, self.untyped_on_call_specs.rend()) {
            let spec_ = (*it.deref()).cast::<OnCallSpec<U, T, V>>();
            if <OnCallSpec<U, T, V> as Matches<T, W, X, Y, N, Z, T2>>::matches(&spec_, args) {
                return spec_;
            }
            it.inc();
        }
        Ptr::null()
    }

    /// Performs the default action of this mock function on the given
    /// arguments and returns the result. Asserts (or throws if
    /// exceptions are enabled) with a helpful call description if there
    /// is no valid return value. This method doesn't depend on the
    /// mutable state of this object, and thus can be called concurrently
    /// without locking.
    /// L = *
    #[inline]
    pub unsafe fn perform_default_action_tuple<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: usize,
        T2: Copy,
        T2_2: Copy,
    >(
        &self,
        args: Ptr<T>,
        call_description: Ptr<string>,
    ) -> U
    where
        OnCallSpec<V, T, W>: Matches<T, X, Y, Z, N, T2, ()>,
        Action<W>: Perform<T, U>,
        DefaultValue<U>: IsSet + Get<U>,
        T2_2: Exists,
    {
        let spec_ = self.find_on_call_spec::<_, V, W, X, Y, Z, N, T2, ()>(args);
        if !spec_.is_null() {
            return <Action<W> as Perform<T, U>>::perform(&spec_.get_action(), *args);
        }
        rt::object!(string, mut message = add_string_copy(call_description, c"\n    The mock function has no default action set, and its return type has no default value set.".p()));
        assert_(DefaultValue::<U>::exists::<T2_2>(), Ptr::new(rt::EMPTY.as_ptr()), -1, message.p());
        <DefaultValue<U> as Get<U>>::get()
    }

    #[inline]
    pub unsafe fn perform_default_action<T: Copy, U: Copy, V: Copy>(&self, args: Ptr<T>, call_description: Ptr<string>)
    where
        OnCallSpec<U, T, V>: Matches<T, (), (), (), 0, (), ()>,
        Action<V>: PerformF64<T>,
    {
        let spec_ = self.find_on_call_spec::<_, U, V, (), (), (), 0, (), ()>(args);
        if !spec_.is_null() {
            <Action<V> as PerformF64<T>>::perform(&spec_.get_action(), *args);
            return;
        }
        rt::object!(string, mut message = add_string_copy(call_description, c"\n    The mock function has no default action set, and its return type has no default value set.".p()));
        assert_(DefaultValueVoid::exists(), Ptr::new(rt::EMPTY.as_ptr()), -1, message.p());
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_default_action_unique_ptr<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
        T2: Copy,
    >(
        &self,
        args: Ptr<T>,
        call_description: Ptr<string>,
    ) where
        T: rt::Destroy + NewWithZone<Ptr<T>, false, (), (), (), false>,
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, T2>,
        Action<V>: IsDoDefault<()>,
        Ptr<V>: Apply<T>,
    {
        let spec_ = self.find_on_call_spec::<_, U, V, W, X, Y, N, Z, T2>(args);
        if !spec_.is_null() {
            spec_.get_action().perform_unique_ptr::<T>(<T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args));
            return;
        }
        rt::object!(string, mut message = add_string_copy(call_description, c"\n    The mock function has no default action set, and its return type has no default value set.".p()));
        assert_(DefaultValueVoid::exists(), Ptr::new(rt::EMPTY.as_ptr()), -1, message.p());
    }

    /// Implements UntypedFunctionMockerBase::clear_default_actions_locked():
    /// clears the ON_CALL()s set on this mock function.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn clear_default_actions_locked<T: Copy, U: Copy, V: Copy>(&self)
    where
        OnCallSpec<T, U, V>: Destroy,
    {
        G_GMOCK_MUTEX.p().assert_held();
        // Deleting our default actions may trigger other mock objects to be
        // deleted, for example if an action contains a reference counted smart
        // pointer to that mock object, and that is the last reference. So if we
        // delete our actions within the context of the global mutex we may deadlock
        // when this method is called again. Instead, make a copy of the set of
        // actions to delete, clear our set within the mutex, and then delete the
        // actions outside of the mutex.
        rt::scoped!(
            vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>,
            specs_to_delete = vector::<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>::new()
        );
        self.untyped_on_call_specs.swap(specs_to_delete.p());
        G_GMOCK_MUTEX.p().unlock();
        let it = __wrap_iter::from_ptr(specs_to_delete.begin_mut());
        while !eq_wrap_iter_ptr(it, specs_to_delete.end_mut()) {
            let p = (*it.deref()).cast::<OnCallSpec<T, U, V>>();
            if !p.is_null() {
                <OnCallSpec<T, U, V> as Destroy>::destroy(&p);
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            it.inc();
        }
        // Lock the mutex again, since the caller expects it to be locked when we
        // return.
        G_GMOCK_MUTEX.p().lock();
    }

    /// Returns the result of invoking this mock function with the given
    /// arguments.  This function can be safely called from multiple
    /// threads concurrently.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn invoke_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(&self, args: T) -> U
    where
        Action<function_2<*mut W, U>>: rt::Destroy + Perform<V, U>,
        TuplePrefix<1>: gmock_matchers::Matches<
                Ptr<TupleMatcher<Matcher<T>>>,
                Ptr<V>,
                TupleMatcher<Matcher<T>>,
                V,
                (),
                (),
                (),
                0,
                (),
                (),
            > + ExplainMatchFailuresTo<TupleMatcher<Matcher<T>>, V>,
        DefaultValue<U>: IsSet + Get<U>,
        X: Exists,
        UniversalPrinter: Print<Ptr<V>>,
        __policy_func<unsafe fn(*const __policy_storage, *mut W) -> U>: NewCopy_3,
        Ptr<U>: PrintAsActionResult,
        TypedExpectation<TupleMatcher<Matcher<T>>, V, function_2<*mut W, U>>:
            GetCurrentActionIsolate<V, function_2<*mut W, U>>,
        V: NewWithScopesClosure<T, T>,
    {
        self.invoke_with_2::<V, U, TupleMatcher<Matcher<T>>, function_2<*mut W, U>, (), (), (), 0, (), X, ()>(Ptr::to(
            &mut <V as NewWithScopesClosure<T, T>>::new(args),
        ))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn invoke_2<T: Copy, U: Copy, V: Copy>(&self) -> T
    where
        Action<function_3<U>>: rt::Destroy + Perform<tuple_0, T>,
        DefaultValue<T>: IsSet + Get<T>,
        V: Exists,
        __policy_func<unsafe fn(*const __policy_storage) -> U>: NewCopy_2,
        Ptr<T>: PrintAsActionResult,
        TypedExpectation<tuple_0, tuple_0, function_3<U>>: GetCurrentActionIsolate<tuple_0, function_3<U>>,
    {
        self.invoke_with_2::<tuple_0, T, tuple_0, function_3<U>, _, _, _, _, _, V, T>(Ptr::to(&mut rt::zeroed!(
            tuple_0
        )))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn invoke_isolate<T: Copy, U: Copy, V: Copy, W: Copy>(&self, args: Ptr<Isolate>, args_2: T) -> U
    where
        Action<function_4<*mut Isolate, W, U>>: rt::Destroy + Perform<V, U>,
        TuplePrefix<2>: gmock_matchers::Matches<
                Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<T>>>,
                Ptr<V>,
                TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<T>>,
                V,
                TuplePrefix<1>,
                T,
                TuplePrefix0,
                1,
                Ptr<Isolate>,
                (),
            > + ExplainMatchFailuresTo<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<T>>, V>,
        DefaultValue<U>: IsSet + Get<U>,
        UniversalPrinter: Print<Ptr<V>>,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, W) -> U>: NewCopy_4,
        Ptr<U>: PrintAsActionResult,
        TypedExpectation<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<T>>, V, function_4<*mut Isolate, W, U>>:
            GetCurrentActionIsolate<V, function_4<*mut Isolate, W, U>>,
        V: New<T>,
    {
        self.invoke_with_2::<V, U, TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<T>>, function_4<*mut Isolate, W, U>, TuplePrefix<1>, T, TuplePrefix0, 1, Ptr<Isolate>, BuiltInDefaultValue<U>, ()>(Ptr::to(&mut <V as New<T>>::new(args, args_2)))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn invoke<T: Copy, U: Copy, V: Copy>(&self, args: T)
    where
        Self: PerformDefaultAction<U> + PerformAction<U>,
        TuplePrefix<1>: gmock_matchers::Matches<
                Ptr<TupleMatcher<Matcher<T>>>,
                Ptr<U>,
                TupleMatcher<Matcher<T>>,
                U,
                (),
                (),
                (),
                0,
                (),
                (),
            > + ExplainMatchFailuresTo<TupleMatcher<Matcher<T>>, U>,
        UniversalPrinter: Print<Ptr<U>>,
        TypedExpectation<TupleMatcher<Matcher<T>>, U, function<*const __policy_storage, V>>:
            GetCurrentAction<U, function<*const __policy_storage, V>>,
        U: NewWithScopesClosure<T, T>,
    {
        self.invoke_with::<U, TupleMatcher<Matcher<T>>, function<*const __policy_storage, V>, (), (), (), 0, (), ()>(
            Ptr::to(&mut <U as NewWithScopesClosure<T, T>>::new(args)),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn invoke_unique_ptr<T: Copy>(
        &self,
        mut args: unique_ptr<T, default_delete<T>>,
        args_2: Ptr<SourceLocation>,
    ) where
        TupleUniquePtr<unique_ptr<T, default_delete<T>>>: rt::Destroy,
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        Action<function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>>:
            rt::Destroy,
        Matcher<unique_ptr<T, default_delete<T>>>:
            rt::Destroy + NewWithZone<Ptr<Matcher<unique_ptr<T, default_delete<T>>>>, false, (), (), (), false>,
        Ptr<unique_ptr<T, default_delete<T>>>: PrintSmartPointer,
        __policy_func<unsafe fn(*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation)>:
            NewCopy_5,
    {
        let _args = rt::guard(args.p());
        self.invoke_with::<_, TupleMatcherMatcher<Matcher<unique_ptr<T, default_delete<T>>>, Matcher<Ptr<SourceLocation>, SourceLocation>>, function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>, TuplePrefix<1>, Ptr<SourceLocation>, SourceLocation, 1, TuplePrefix0, unique_ptr<T, default_delete<T>>>(Ptr::to(&mut rt::scoped(TupleUniquePtr::new(args.p(), args_2)).0));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with<T: Copy>(&self, ret: Ptr<MockSpec<TupleMatcher<Matcher<T>>>>, m: Ptr<Matcher<T>>)
    where
        TupleMatcher<Matcher<T>>: rt::Destroy + NewWithElementAccess<Matcher<T>>,
        __tuple_leaf<0, Matcher<T>>: NewCopy,
    {
        *ret.m() = {
            rt::object!(TupleMatcher<Matcher<T>>, t = make_tuple::<Matcher<T>, TupleMatcher<Matcher<T>>>(m));
            MockSpec::new(self.p(), t)
        };
    }

    #[inline]
    pub unsafe fn with_2(&self) -> MockSpec<tuple_0> {
        MockSpec::new_tuple(self.p(), crate::src::copies::lib::tuple::make_tuple())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_matcher<T: Copy, U: Copy, V: Copy>(
        &self,
        ret: Ptr<MockSpec<TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>>>,
        m: Ptr<Matcher<T>>,
        m_2: Ptr<Matcher<U, V>>,
    ) where
        TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>: rt::Destroy,
        __tuple_impl<Matcher<T>, Matcher<U, V>>:
            NewWithForwardArgs<Matcher<T>, Matcher<U, V>, Matcher<T>, Matcher<U, V>>,
        __tuple_leaf<0, Matcher<T>>: NewCopy,
        __tuple_leaf<1, Matcher<U, V>>: NewCopy,
    {
        *ret.m() = {
            rt::object!(
                TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
                t = make_tuple_with_2_args_2::<
                    Matcher<T>,
                    Matcher<U, V>,
                    TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
                    Ptr<Matcher<T>>,
                    Ptr<Matcher<U, V>>,
                >(m, m_2)
            );
            MockSpec::new(self.p(), t)
        };
    }

    /// Adds and returns a default action spec for this mock function.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_new_on_call_spec<T: Copy, U: Copy, V: Copy>(
        &self,
        file: Ptr<i8>,
        line: i32,
        m: Ptr<T>,
    ) -> Ptr<OnCallSpec<T, U, V>>
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
        Matcher<Ptr<U>, U>: ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>,
        V: gmock_actions::New,
    {
        Mock::register_use_by_on_call_or_expect_call(self.mock_object(), file, line);
        let on_call_spec = rt::operator_new(size_of::<OnCallSpec<T, U, V>>()).cast::<OnCallSpec<T, U, V>>();
        on_call_spec.construct(file, line, m);
        self.untyped_on_call_specs.push_back_move(on_call_spec.cast());
        on_call_spec
    }

    /// Adds and returns an expectation spec for this mock function.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn add_new_expectation<T: Copy, U: Copy, V: Copy>(
        &self,
        file: Ptr<i8>,
        line: i32,
        source_text: Ptr<string>,
        m: Ptr<T>,
    ) -> Ptr<TypedExpectation<T, U, V>>
    where
        unique_ptr<TypedExpectation<T, U, V>, default_delete<TypedExpectation<T, U, V>>>: rt::Destroy,
        TypedExpectation<T, U, V>: Construct<T>,
        __shared_ptr_pointer<
            Ptr<TypedExpectation<T, U, V>>,
            shared_ptr_shared_ptr_default_delete<ExpectationBase, TypedExpectation<T, U, V>>,
            allocator<TypedExpectation<T, U, V>>,
        >: NewWithMockTaskRunner<TypedExpectation<T, U, V>, ExpectationBase>,
    {
        Mock::register_use_by_on_call_or_expect_call(self.mock_object(), file, line);
        let expectation = rt::operator_new(size_of::<TypedExpectation<T, U, V>>()).cast::<TypedExpectation<T, U, V>>();
        <TypedExpectation<T, U, V> as Construct<T>>::construct(&expectation, self.p(), file, line, source_text, m);
        rt::scoped!(
            shared_ptr<ExpectationBase>,
            untyped_expectation = <shared_ptr<ExpectationBase>>::with_ptr_2::<TypedExpectation<T, U, V>>(expectation)
        );
        // See the definition of untyped_expectations for why access to
        // it is unprotected here.
        self.untyped_expectations.push_back_copy_7(untyped_expectation.p());
        // Adds this expectation into the implicit sequence if there is one.
        let implicit_sequence = *G_GMOCK_IMPLICIT_SEQUENCE.p().get::<DefaultValueHolderFactory<Ptr<Sequence>>>();
        if !implicit_sequence.is_null() {
            rt::object!(t = Expectation::construct_from_expectation_base(untyped_expectation.p()));
            implicit_sequence.add_expectation(t);
        }
        expectation
    }

    // Some utilities needed for implementing UntypedInvokeWith().

    /// Describes what default action will be performed for the given
    /// arguments.
    /// L = *
    #[inline]
    pub unsafe fn describe_default_action_to_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
    >(
        &self,
        args: Ptr<T>,
        os: Ptr<ostream>,
    ) where
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, ()>,
    {
        let spec_ = self.find_on_call_spec::<_, U, V, W, X, Y, N, Z, ()>(args);
        if spec_.is_null() {
            print_str(os, c"returning default value.\n".p());
        } else {
            let a = print_str(os, c"taking default action specified at:\n".p());
            rt::object!(string, t = format_file_location(spec_.file(), spec_.line()));
            print_str(print_string(a, t), c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn describe_default_action_to<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
        T2: Copy,
    >(
        &self,
        args: Ptr<T>,
        os: Ptr<ostream>,
    ) where
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, T2>,
    {
        let spec_ = self.find_on_call_spec::<_, U, V, W, X, Y, N, Z, T2>(args);
        if spec_.is_null() {
            print_str(os, c"returning directly.\n".p());
        } else {
            let a = print_str(os, c"taking default action specified at:\n".p());
            rt::object!(string, t = format_file_location(spec_.file(), spec_.line()));
            print_str(print_string(a, t), c"\n".p());
        }
    }

    /// Writes a message that the call is uninteresting (i.e. neither
    /// explicitly expected nor explicitly unexpected) to the given
    /// ostream.
    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
    >(
        &self,
        untyped_args: Ptr<rt::c_void>,
        os: Ptr<ostream>,
    ) where
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, ()>,
        UniversalPrinter: Print<Ptr<T>>,
    {
        let args = untyped_args.cast::<T>();
        print_str(os, c"Uninteresting mock function call - ".p());
        self.describe_default_action_to_2::<_, U, V, W, X, Y, N, Z>(args, os);
        print_str(print_str(os, c"    Function call: ".p()), self.name());
        universal_print::<_, UniversalPrinter>(args, os);
    }

    #[inline]
    pub unsafe fn untyped_describe_uninteresting_call<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
        T2: Copy,
    >(
        &self,
        untyped_args: Ptr<rt::c_void>,
        os: Ptr<ostream>,
    ) where
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, T2>,
        UniversalPrinter: Print<Ptr<T>>,
    {
        let args = untyped_args.cast::<T>();
        print_str(os, c"Uninteresting mock function call - ".p());
        self.describe_default_action_to::<_, U, V, W, X, Y, N, Z, T2>(args, os);
        print_str(print_str(os, c"    Function call: ".p()), self.name());
        universal_print::<_, UniversalPrinter>(args, os);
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
    pub unsafe fn untyped_find_matching_expectation_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
        T2: Copy,
    >(
        &self,
        untyped_args: Ptr<rt::c_void>,
        untyped_action: Ptr<Ptr<rt::c_void>>,
        is_excessive: Ptr<bool>,
        what: Ptr<ostream>,
        why: Ptr<ostream>,
    ) -> Ptr<ExpectationBase>
    where
        TypedExpectation<U, T, V>: Matches_2<T, W, X, Y, N, Z, ()>
            + ExplainMatchResultTo<T, W, X, Y, N, Z, ()>
            + GetCurrentActionIsolate<T, V>,
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, ()>,
        Action<V>: IsDoDefault<T2>,
    {
        let args = untyped_args.cast::<T>();
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = self.find_matching_expectation_locked::<_, U, V, W, X, Y, N, Z, ()>(args);
        if exp.is_null() {
            // A match wasn't found.
            self.format_unexpected_call_message_locked_2::<_, U, V, W, X, Y, N, Z>(args, what, why);
            return Ptr::null();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive.m() = exp.is_saturated();
        let mut action = exp.get_action_for_arguments_2::<W, X, Y, N, Z>(self.p(), args, what, why);
        if !action.is_null() && <Action<V> as IsDoDefault<T2>>::is_do_default(&action) {
            action = Ptr::null(); // Normalize "do default" to NULL.
        }
        *untyped_action.m() = action.cast();
        exp.cast()
    }

    #[inline]
    pub unsafe fn untyped_find_matching_expectation<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
        T2: Copy,
    >(
        &self,
        untyped_args: Ptr<rt::c_void>,
        untyped_action: Ptr<Ptr<rt::c_void>>,
        is_excessive: Ptr<bool>,
        what: Ptr<ostream>,
        why: Ptr<ostream>,
    ) -> Ptr<ExpectationBase>
    where
        TypedExpectation<U, T, V>:
            Matches_2<T, W, X, Y, N, Z, T2> + ExplainMatchResultTo<T, W, X, Y, N, Z, T2> + GetCurrentAction<T, V>,
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, T2>,
        Action<V>: IsDoDefault<()>,
    {
        let args = untyped_args.cast::<T>();
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let exp = self.find_matching_expectation_locked::<_, U, V, W, X, Y, N, Z, T2>(args);
        if exp.is_null() {
            // A match wasn't found.
            self.format_unexpected_call_message_locked::<_, U, V, W, X, Y, N, Z, T2>(args, what, why);
            return Ptr::null();
        }
        // This line must be done before calling get_action_for_arguments(),
        // which will increment the call count for *exp and thus affect
        // its saturation status.
        *is_excessive.m() = exp.is_saturated();
        let mut action = exp.get_action_for_arguments::<W, X, Y, N, Z, T2>(self.p(), args, what, why);
        if !action.is_null() && <Action<V> as IsDoDefault<()>>::is_do_default(&action) {
            action = Ptr::null(); // Normalize "do default" to NULL.
        }
        *untyped_action.m() = action.cast();
        exp.cast()
    }

    /// Prints the given function arguments to the ostream.
    #[inline]
    pub unsafe fn untyped_print_args<T: Copy>(&self, untyped_args: Ptr<rt::c_void>, os: Ptr<ostream>)
    where
        UniversalPrinter: Print<Ptr<T>>,
    {
        let args = untyped_args.cast::<T>();
        universal_print::<_, UniversalPrinter>(args, os);
    }

    /// Returns the expectation that matches the arguments, or NULL if no
    /// expectation matches them.
    #[inline]
    pub unsafe fn find_matching_expectation_locked<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
        T2: Copy,
    >(
        &self,
        args: Ptr<T>,
    ) -> Ptr<TypedExpectation<U, T, V>>
    where
        TypedExpectation<U, T, V>: Matches_2<T, W, X, Y, N, Z, T2>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        // See the definition of untyped_expectations for why access to
        // it is unprotected here.
        let it = self.untyped_expectations.rbegin();
        while ne_ptr___wrap_iter(it, self.untyped_expectations.rend()) {
            let exp = it.arrow().get().cast::<TypedExpectation<U, T, V>>();
            if exp.should_handle_arguments::<W, X, Y, N, Z, T2>(args) {
                return exp;
            }
            it.inc();
        }
        Ptr::null()
    }

    /// Returns a message that the arguments don't match any expectation.
    #[inline]
    pub unsafe fn format_unexpected_call_message_locked_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
    >(
        &self,
        args: Ptr<T>,
        os: Ptr<ostream>,
        why: Ptr<ostream>,
    ) where
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, ()>,
        TypedExpectation<U, T, V>: ExplainMatchResultTo<T, W, X, Y, N, Z, ()>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        print_str(os, c"\nUnexpected mock function call - ".p());
        self.describe_default_action_to_2::<_, U, V, W, X, Y, N, Z>(args, os);
        self.print_tried_expectations_locked::<_, U, V, W, X, Y, N, Z, ()>(args, why);
    }

    #[inline]
    pub unsafe fn format_unexpected_call_message_locked<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
        T2: Copy,
    >(
        &self,
        args: Ptr<T>,
        os: Ptr<ostream>,
        why: Ptr<ostream>,
    ) where
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, T2>,
        TypedExpectation<U, T, V>: ExplainMatchResultTo<T, W, X, Y, N, Z, T2>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        print_str(os, c"\nUnexpected mock function call - ".p());
        self.describe_default_action_to::<_, U, V, W, X, Y, N, Z, T2>(args, os);
        self.print_tried_expectations_locked::<_, U, V, W, X, Y, N, Z, T2>(args, why);
    }

    /// Prints a list of expectations that have been tried against the
    /// current mock function call.
    #[inline]
    pub unsafe fn print_tried_expectations_locked<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
        T2: Copy,
    >(
        &self,
        args: Ptr<T>,
        why: Ptr<ostream>,
    ) where
        TypedExpectation<U, T, V>: ExplainMatchResultTo<T, W, X, Y, N, Z, T2>,
    {
        G_GMOCK_MUTEX.p().assert_held();
        let count = self.untyped_expectations.size();
        print_str(
            print_str(
                print_str(print_str(why, c"Google Mock tried the following ".p()).shl_usize(count), c" ".p()),
                if count == 1 {
                    c"expectation, but it didn't match".p()
                } else {
                    c"expectations, but none matched".p()
                },
            ),
            c":\n".p(),
        );
        for i in 0..count {
            let expectation = self.untyped_expectations.index(i).get().cast::<TypedExpectation<U, T, V>>();
            print_str(why, c"\n".p());
            expectation.describe_location_to(why);
            if count > 1 {
                print_str(print_str(why, c"tried expectation #".p()).shl_usize(i), c": ".p());
            }
            print_str(print_str(why, expectation.source_text()), c"...\n".p());
            <TypedExpectation<U, T, V> as ExplainMatchResultTo<T, W, X, Y, N, Z, T2>>::explain_match_result_to(
                &expectation,
                args,
                why,
            );
            expectation.describe_call_count_to(why);
        }
    }

    /// Performs the given action (or the default if it's null) with the given
    /// arguments and returns the action's result.
    /// L = *
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_action_tuple<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: usize,
        T2: Copy,
        T2_2: Copy,
    >(
        &self,
        untyped_action: Ptr<rt::c_void>,
        args: Ptr<T>,
        call_description: Ptr<string>,
    ) -> U
    where
        Action<W>: rt::Destroy + Perform<T, U>,
        OnCallSpec<V, T, W>: Matches<T, X, Y, Z, N, T2, ()>,
        DefaultValue<U>: IsSet + Get<U>,
        T2_2: Exists,
        W: NewWithZone<Ptr<W>, false, (), (), (), false>,
    {
        if untyped_action.is_null() {
            return self.perform_default_action_tuple::<_, U, V, W, X, Y, Z, N, T2, T2_2>(args, call_description);
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        rt::scoped!(Action<W>, action = Action::<W>::new_copy(untyped_action.cast()));
        <Action<W> as Perform<T, U>>::perform(&action, *args)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_action<T: Copy, U: Copy, V: Copy>(
        &self,
        untyped_action: Ptr<rt::c_void>,
        args: Ptr<T>,
        call_description: Ptr<string>,
    ) where
        Action<V>: rt::Destroy + PerformF64<T>,
        OnCallSpec<U, T, V>: Matches<T, (), (), (), 0, (), ()>,
        V: NewWithZone<Ptr<V>, false, (), (), (), false>,
    {
        if untyped_action.is_null() {
            self.perform_default_action::<_, U, V>(args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        rt::scoped!(Action<V>, action = Action::<V>::new_copy(untyped_action.cast()));
        <Action<V> as PerformF64<T>>::perform(&action, *args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_action_unique_ptr<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
        T2: Copy,
    >(
        &self,
        untyped_action: Ptr<rt::c_void>,
        args: Ptr<T>,
        call_description: Ptr<string>,
    ) where
        T: rt::Destroy + NewWithZone<Ptr<T>, false, (), (), (), false>,
        Action<V>: rt::Destroy + IsDoDefault<()>,
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, T2>,
        Ptr<V>: Apply<T>,
        V: NewWithZone<Ptr<V>, false, (), (), (), false>,
    {
        if untyped_action.is_null() {
            self.perform_default_action_unique_ptr::<_, U, V, W, X, Y, N, Z, T2>(args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        rt::scoped!(Action<V>, action = Action::<V>::new_copy(untyped_action.cast()));
        action.perform_unique_ptr::<T>(<T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(args));
    }

    /// Perform the supplied action, printing the result to os.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_action_and_print_result<
        T_2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        Z: Copy,
        T2: Copy,
    >(
        &self,
        untyped_action: Ptr<rt::c_void>,
        args: Ptr<T>,
        call_description: Ptr<string>,
        os: Ptr<ostream>,
    ) -> T_2
    where
        Action<V>: rt::Destroy + Perform<T, T_2>,
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, ()>,
        DefaultValue<T_2>: IsSet + Get<T_2>,
        T2: Exists,
        V: NewWithZone<Ptr<V>, false, (), (), (), false>,
        Ptr<T_2>: PrintAsActionResult,
    {
        let result =
            self.perform_action_tuple::<_, T_2, U, V, W, X, Y, N, Z, T2>(untyped_action, args, call_description);
        <Ptr<T_2> as PrintAsActionResult>::print_as_action_result(result.p(), os);
        result
    }

    /// An overload for when it's not possible to print the result. In this case we
    /// simply perform the action.
    #[inline]
    pub unsafe fn perform_action_and_print_result_void<T: Copy>(
        &self,
        untyped_action: Ptr<rt::c_void>,
        args: Ptr<T>,
        call_description: Ptr<string>,
        p4: Ptr<ostream>,
    ) where
        Self: PerformAction<T>,
    {
        <Self as PerformAction<T>>::perform_action(self, untyped_action, args, call_description);
    }

    /// Returns the result of invoking this mock function with the given
    /// arguments. This function can be safely called from multiple
    /// threads concurrently.
    /// Calculates the result of invoking this mock function with the given
    /// arguments, prints it, and returns it.
    #[cfg(feature = "unittests")]
    pub unsafe fn invoke_with_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: usize,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        &self,
        args: Ptr<T>,
    ) -> U
    where
        Action<W>: rt::Destroy + Perform<T, U> + IsDoDefault<T2_3>,
        OnCallSpec<V, T, W>: Matches<T, X, Y, Z, N, T2, ()>,
        DefaultValue<U>: IsSet + Get<U>,
        T2_2: Exists,
        UniversalPrinter: Print<Ptr<T>>,
        W: NewWithZone<Ptr<W>, false, (), (), (), false>,
        Ptr<U>: PrintAsActionResult,
        TypedExpectation<V, T, W>: Matches_2<T, X, Y, Z, N, T2, ()>
            + ExplainMatchResultTo<T, X, Y, Z, N, T2, ()>
            + GetCurrentActionIsolate<T, W>,
    {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if self.untyped_expectations.size() == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(self.mock_object());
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
                rt::scoped!(string, t = string::with_value(self.name(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = add_str(c"Function call: ".p(), t.p()));
                return self.perform_default_action_tuple::<_, U, V, W, X, Y, Z, N, T2, T2_2>(args, t_2);
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            self.untyped_describe_uninteresting_call_2::<T, V, W, X, Y, Z, N, T2>(
                args.cast(),
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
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
            rt::temp!(t, string);
            return self.perform_action_and_print_result::<U, _, V, W, X, Y, Z, N, T2, T2_2>(
                Ptr::null(),
                args,
                {
                    ss.str(t.p());
                    t.live()
                },
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            );
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: Ptr<rt::c_void> = Ptr::null();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = self.untyped_find_matching_expectation_2::<T, V, W, X, Y, Z, N, T2, T2_3>(
            args.cast(),
            untyped_action.p(),
            is_excessive.p(),
            ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            why.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            return self.perform_action_tuple::<_, U, V, W, X, Y, Z, N, T2, T2_2>(
                untyped_action,
                args,
                Ptr::to(
                    &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
                ),
            );
        }
        print_str(
            print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"    Function call: ".p()),
            self.name(),
        );
        self.untyped_print_args::<T>(args.cast(), ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            untyped_expectation.describe_location_to(loc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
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
        rt::temp!(t, string);
        self.perform_action_and_print_result::<U, _, V, W, X, Y, Z, N, T2, T2_2>(
            untyped_action,
            args,
            {
                ss.str(t.p());
                t.live()
            },
            ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
        )
    }

    pub unsafe fn invoke_with<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize, Z: Copy, T2: Copy>(
        &self,
        args: Ptr<T>,
    ) where
        Self: PerformDefaultAction<T> + PerformAction<T>,
        OnCallSpec<U, T, V>: Matches<T, W, X, Y, N, Z, T2>,
        UniversalPrinter: Print<Ptr<T>>,
        TypedExpectation<U, T, V>:
            Matches_2<T, W, X, Y, N, Z, T2> + ExplainMatchResultTo<T, W, X, Y, N, Z, T2> + GetCurrentAction<T, V>,
        Action<V>: IsDoDefault<()>,
    {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        if self.untyped_expectations.size() == 0 {
            // No expectation is set on this mock method - we have an
            // uninteresting call.

            // We must get Google Mock's reaction on uninteresting calls
            // made on this mock object BEFORE performing the action,
            // because the action may DELETE the mock object and make the
            // following expression meaningless.
            let reaction = Mock::get_reaction_on_uninteresting_calls(self.mock_object());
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
                    rt::scoped!(string, t = string::with_value(self.name(), rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_2 = add_str(c"Function call: ".p(), t.p()));
                    <Self as PerformDefaultAction<T>>::perform_default_action(self, args, t_2);
                }
                return;
            }
            // Warns about the uninteresting call.
            rt::object!(ss = stringstream::construct());
            self.untyped_describe_uninteresting_call::<T, U, V, W, X, Y, N, Z, T2>(
                args.cast(),
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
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
                rt::object!(string, t = ss.str());
                self.perform_action_and_print_result_void(
                    Ptr::null(),
                    args,
                    t,
                    ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                );
            }
            return;
        }
        let mut is_excessive = false;
        rt::object!(ss = stringstream::construct());
        rt::object!(why = stringstream::construct());
        rt::object!(loc = stringstream::construct());
        let mut untyped_action: Ptr<rt::c_void> = Ptr::null();
        // The untyped_find_matching_expectation() function acquires and
        // releases g_gmock_mutex.

        let untyped_expectation = self.untyped_find_matching_expectation::<T, U, V, W, X, Y, N, Z, T2>(
            args.cast(),
            untyped_action.p(),
            is_excessive.p(),
            ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            why.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
        );
        let found = !untyped_expectation.is_null();
        // True if and only if we need to print the call's arguments
        // and return value.
        // This definition must be kept in sync with the uses of expect()
        // and Log() in this function.
        let need_to_report_call = !found || is_excessive || log_is_visible(LogSeverity::Info);
        if !need_to_report_call {
            // Perform the action without printing the call information.
            <Self as PerformAction<T>>::perform_action(
                self,
                untyped_action,
                args,
                Ptr::to(
                    &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        print_str(
            print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"    Function call: ".p()),
            self.name(),
        );
        self.untyped_print_args::<T>(args.cast(), ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
        // In case the action deletes a piece of the expectation, we
        // generate the message beforehand.
        if found && !is_excessive {
            untyped_expectation.describe_location_to(loc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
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
        let untyped_action_2 = untyped_action;
        rt::object!(string, t = ss.str());
        self.perform_action_and_print_result_void(
            untyped_action_2,
            args,
            t,
            ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
        );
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
        *mut Ptr<rt::c_void>,
        *mut bool,
        *mut ostream,
        *mut ostream,
    ) -> *const ExpectationBase,
    pub untyped_print_args: unsafe fn(*const FunctionMocker, *const rt::c_void, *mut ostream),
}

pub trait Matches<T, U, V, W, const N: usize, X, Y>: Sized {
    unsafe fn matches(&self, args: Ptr<T>) -> bool;
}

pub trait Get<T>: Sized {
    unsafe fn get() -> T;
}

pub trait Perform<T, U>: Sized {
    unsafe fn perform(&self, args: T) -> U;
}

pub trait PerformF64<T>: Sized {
    unsafe fn perform(&self, args: T);
}

#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformDefaultAction<tuple_0>: perform_default_action(&self, args: Ptr<tuple_0>, call_description: Ptr<string>) = Self::perform_default_action::<tuple_0, tuple_0, function_6>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformDefaultAction<TupleEmbedderStackState>: perform_default_action(&self, args: Ptr<TupleEmbedderStackState>, call_description: Ptr<string>) = Self::perform_default_action::<TupleEmbedderStackState, TupleMatcher<Matcher<EmbedderStackState>>, function<*const __policy_storage, i32>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformDefaultAction<TupleGCConfig>: perform_default_action(&self, args: Ptr<TupleGCConfig>, call_description: Ptr<string>) = Self::perform_default_action::<TupleGCConfig, TupleMatcher<Matcher<GCConfig>>, function<*const __policy_storage, *mut GCConfig>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformDefaultAction<TupleF64>: perform_default_action(&self, args: Ptr<TupleF64>, call_description: Ptr<string>) = Self::perform_default_action::<TupleF64, TupleMatcher<Matcher<f64>>, function<*const __policy_storage, f64>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformDefaultAction<tuple_1_3>: perform_default_action(&self, args: Ptr<tuple_1_3>, call_description: Ptr<string>) = Self::perform_default_action::<tuple_1_3, TupleMatcher<Matcher<usize>>, function<*const __policy_storage, usize>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformDefaultAction<tuple_1<Ptr<Node>>>: perform_default_action(&self, args: Ptr<tuple_1<Ptr<Node>>>, call_description: Ptr<string>) = Self::perform_default_action::<tuple_1<Ptr<Node>>, TupleMatcher<Matcher<Ptr<Node>>>, function<*const __policy_storage, *mut Node>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformDefaultAction<tuple_2<Ptr<Node>, Ptr<Node>>>: perform_default_action(&self, args: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, call_description: Ptr<string>) = Self::perform_default_action::<tuple_2<Ptr<Node>, Ptr<Node>>, TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>, function_5<*const __policy_storage, *mut Node, *mut Node>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformDefaultAction<tuple<Ptr<Node>, Ptr<Node>, u32>>: perform_default_action(&self, args: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>, call_description: Ptr<string>) = Self::perform_default_action::<tuple<Ptr<Node>, Ptr<Node>, u32>, TupleNodeMatcherU32, function_7<*mut Node, *mut Node, u32>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformDefaultAction<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>: perform_default_action(&self, args: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, call_description: Ptr<string>) = Self::perform_default_action::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, TupleNodeMatcherNode, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>);

#[cfg(feature = "unittests")]
impl<T: Copy> PerformDefaultAction<TupleUniquePtr<unique_ptr<T, default_delete<T>>>> for FunctionMocker
where
    TupleUniquePtr<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn perform_default_action(
        &self,
        args: Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
        call_description: Ptr<string>,
    ) {
        FunctionMocker::perform_default_action_unique_ptr::<
            TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
            TupleMatcherMatcher<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<Ptr<SourceLocation>, SourceLocation>,
            >,
            function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>,
            TuplePrefix<1>,
            Ptr<SourceLocation>,
            SourceLocation,
            1,
            TuplePrefix0,
            unique_ptr<T, default_delete<T>>,
        >(self, args, call_description)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformDefaultAction<TupleTask>: perform_default_action(&self, args: Ptr<TupleTask>, call_description: Ptr<string>) = Self::perform_default_action_unique_ptr::<TupleTask, TupleTaskMatcherF64, function_31, (), (), (), 0, (), ()>);

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

pub trait New<_Tp1>: Sized {
    unsafe fn new(__u: Ptr<Isolate>, __u_2: _Tp1) -> Self;
}

pub trait Construct<T>: Sized {
    unsafe fn construct(
        &self,
        owner: Ptr<FunctionMocker>,
        a_file: Ptr<i8>,
        a_line: i32,
        a_source_text: Ptr<string>,
        m: Ptr<T>,
    );
}

pub trait ExplainMatchResultTo<T, U, V, W, const N: usize, X, Y>: Sized {
    unsafe fn explain_match_result_to(&self, args: Ptr<T>, os: Ptr<ostream>);
}

#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<tuple_0>: perform_action(&self, untyped_action: Ptr<rt::c_void>, args: Ptr<tuple_0>, call_description: Ptr<string>) = Self::perform_action::<tuple_0, tuple_0, function_6>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<TupleEmbedderStackState>: perform_action(&self, untyped_action: Ptr<rt::c_void>, args: Ptr<TupleEmbedderStackState>, call_description: Ptr<string>) = Self::perform_action::<TupleEmbedderStackState, TupleMatcher<Matcher<EmbedderStackState>>, function<*const __policy_storage, i32>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<TupleGCConfig>: perform_action(&self, untyped_action: Ptr<rt::c_void>, args: Ptr<TupleGCConfig>, call_description: Ptr<string>) = Self::perform_action::<TupleGCConfig, TupleMatcher<Matcher<GCConfig>>, function<*const __policy_storage, *mut GCConfig>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<TupleF64>: perform_action(&self, untyped_action: Ptr<rt::c_void>, args: Ptr<TupleF64>, call_description: Ptr<string>) = Self::perform_action::<TupleF64, TupleMatcher<Matcher<f64>>, function<*const __policy_storage, f64>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<tuple_1_3>: perform_action(&self, untyped_action: Ptr<rt::c_void>, args: Ptr<tuple_1_3>, call_description: Ptr<string>) = Self::perform_action::<tuple_1_3, TupleMatcher<Matcher<usize>>, function<*const __policy_storage, usize>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<tuple_1<Ptr<Node>>>: perform_action(&self, untyped_action: Ptr<rt::c_void>, args: Ptr<tuple_1<Ptr<Node>>>, call_description: Ptr<string>) = Self::perform_action::<tuple_1<Ptr<Node>>, TupleMatcher<Matcher<Ptr<Node>>>, function<*const __policy_storage, *mut Node>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<tuple_2<Ptr<Node>, Ptr<Node>>>: perform_action(&self, untyped_action: Ptr<rt::c_void>, args: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, call_description: Ptr<string>) = Self::perform_action::<tuple_2<Ptr<Node>, Ptr<Node>>, TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>, function_5<*const __policy_storage, *mut Node, *mut Node>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<tuple<Ptr<Node>, Ptr<Node>, u32>>: perform_action(&self, untyped_action: Ptr<rt::c_void>, args: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>, call_description: Ptr<string>) = Self::perform_action::<tuple<Ptr<Node>, Ptr<Node>, u32>, TupleNodeMatcherU32, function_7<*mut Node, *mut Node, u32>>);
#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>: perform_action(&self, untyped_action: Ptr<rt::c_void>, args: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, call_description: Ptr<string>) = Self::perform_action::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, TupleNodeMatcherNode, function_9<*mut Node, *mut Node, *mut Node, *mut Node>>);

#[cfg(feature = "unittests")]
impl<T: Copy> PerformAction<TupleUniquePtr<unique_ptr<T, default_delete<T>>>> for FunctionMocker
where
    TupleUniquePtr<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    Action<function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>>:
        rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    __policy_func<unsafe fn(*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation)>:
        NewCopy_5,
{
    #[inline(always)]
    unsafe fn perform_action(
        &self,
        untyped_action: Ptr<rt::c_void>,
        args: Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
        call_description: Ptr<string>,
    ) {
        FunctionMocker::perform_action_unique_ptr::<
            TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
            TupleMatcherMatcher<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<Ptr<SourceLocation>, SourceLocation>,
            >,
            function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>,
            TuplePrefix<1>,
            Ptr<SourceLocation>,
            SourceLocation,
            1,
            TuplePrefix0,
            unique_ptr<T, default_delete<T>>,
        >(self, untyped_action, args, call_description)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(FunctionMocker as PerformAction<TupleTask>: perform_action(&self, untyped_action: Ptr<rt::c_void>, args: Ptr<TupleTask>, call_description: Ptr<string>) = Self::perform_action_unique_ptr::<TupleTask, TupleTaskMatcherF64, function_31, (), (), (), 0, (), ()>);

pub trait PrintAsActionResult: Sized {
    unsafe fn print_as_action_result(result: Self, os: Ptr<ostream>);
}

pub trait PerformAction<T>: Sized {
    unsafe fn perform_action(&self, untyped_action: Ptr<rt::c_void>, args: Ptr<T>, call_description: Ptr<string>);
}

pub trait PerformDefaultAction<T>: Sized {
    unsafe fn perform_default_action(&self, args: Ptr<T>, call_description: Ptr<string>);
}

#[cfg(feature = "unittests")]
macro_rules! expect_call {
    ($task:expr, $n:literal) => {
        Ptr::to(&mut $task.gmock_die()).call(crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers::get(), Ptr::null()).internal_expected_at::<crate::lib::tuple::tuple_0, crate::lib::functional::function_6>(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), $n, c"*task".p(), c"Die()".p())
    };
    ($merge:expr, $editor:expr, $n:literal) => {
        {
            rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>);
            t.p().construct_from_value($merge);
            rt::temp!(t_2, crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::MockSpec<crate::lib::tuple::TupleMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>>);
            $editor.gmock_revisit(t_2.p(), t.live());
            t_2.live().call(crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers::get(), Ptr::null()).internal_expected_at::<crate::lib::tuple::tuple_1<Ptr<crate::src::compiler::node::Node>>, crate::lib::functional::function<*const crate::lib::functional::__policy_storage, *mut crate::src::compiler::node::Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), $n, c"editor".p(), c"Revisit(merge)".p());
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_call;

#[cfg(feature = "unittests")]
macro_rules! expect_call_2 {
    ($gc:expr, $text:literal, $n:literal) => {
        {
            rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::FieldMatcher>);
            rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<crate::src::heap::cppgc_internal::heap_config::GCConfig>);
            rt::temp!(t_3, crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::MockSpec<crate::lib::tuple::TupleMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<crate::src::heap::cppgc_internal::heap_config::GCConfig>>>);
            ({
                    crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::field(t.p(), offset_of!(crate::src::heap::cppgc_internal::heap_config::GCConfig, stack_state) as isize, crate::include::cppgc::common::EmbedderStackState::MayContainHeapPointers);
                    t.live().to_matcher::<crate::src::heap::cppgc_internal::heap_config::GCConfig, crate::src::heap::cppgc_internal::heap_config::GCConfig>(t_2.p());
                    $gc.gmock_collect_garbage(t_3.p(), t_2.live());
                    t_3.live()
            }).call(crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers::get(), Ptr::null()).internal_expected_at::<crate::test_::unittests::copies::lib::tuple::TupleGCConfig, crate::lib::functional::function<*const crate::lib::functional::__policy_storage, *mut crate::src::heap::cppgc_internal::heap_config::GCConfig>>($text.p(), $n, c"gc".p(), c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))".p());
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_call_2;
