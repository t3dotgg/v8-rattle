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

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_platform::{IdleTask, Task};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional;
use crate::lib::functional::{
    Assign_2, Assign_3, Construct_10, Construct_9, NewCopy_3, NewCopy_4, NewMove_2, NewMove_4, New_2, New_4, New_6,
    ToBool, __policy_func, __policy_storage, function, function_2, function_3, function_4, function_5, function_6,
    function_7,
};
use crate::lib::iterator::{__wrap_iter, ne_ptr___wrap_iter, reverse_iterator};
use crate::lib::memory::{
    Construct_4, New_5, SharedPtrEmplaceVtable, SharedPtrPointerVtable, UniquePtrExpectation,
    UniquePtrExpectationTreeNode, UniquePtrIdleTask, UniquePtrTask, __allocation_guard, allocator, default_delete,
    eq_shared_ptr, make_shared, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::set::SetExpectation;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{add_move_move, add_move_str, add_str_string, basic_string};
use crate::lib::tree::{TreeConstIteratorExpectation, __tree_node, ne_tree_const_iterator};
use crate::lib::tuple::{make_tuple_move, tuple, tuple_2, tuple_3, tuple_5};
use crate::lib::vector::{VectorExpectationBaseSharedPtrAllocator, VectorVoidPtrAllocator};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::copies::lib::tuple::make_tuple;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::Cardinality;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, ExplainMatchFailuresTo, StringMatchResultListener, TupleMatches, TuplePrefix, TuplePrefix0, a,
    explain_match_failure_tuple_to, print_if_not_empty, tuple_matches,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Apply, LogSeverity, WithoutMatchers, assert_, expect,
};
use crate::third_party::googletest::src::googlemock::src::gmock_cardinalities::{at_least, exactly};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::log;
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::{
    G_GMOCK_IMPLICIT_SEQUENCE, G_GMOCK_MUTEX, log_with_location, report_uninteresting_call,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    DescribeTo_2, MatchResultListener, Matcher, MatcherBase, MatcherFn,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrinter;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    DefaultValueHolderFactory, Mutex, MutexBase, ThreadLocal,
};
use crate::third_party::googletest::src::googletest::src::gtest_port::format_file_location;
#[cfg(feature = "unittests")]
use crate::lib::functional::{
    function_111, function_112, function_113, function_15, function_41, function_42, function_43, function_44,
    function_76, function_77, function_78,
};
#[cfg(feature = "unittests")]
use crate::lib::iterator::ReverseIteratorExpectationBase;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleF64Matcher, TupleF64Task, TupleFn, TupleNodePtrMatcher, TupleNodePtrMatcherNode, TupleNodePtrMatcherU32,
    TupleNodePtrNodeNode_3, TupleNodePtrNodeU32, TupleObjectLocal, TupleObjectLocalMatcher,
    TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocalMatcher, TupleSourceLocationIdleTask,
    TupleSourceLocationTask, TupleU32Matcher, make_tuple_matcher,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::print_as_action_result_bool;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, BuiltInDefaultValue, BuiltInDefaultValueBool, Call, DefaultValue, DefaultValueVoid, Exists, Get, IsSet,
    NewCopy, NewMove, OnceAction, Perform, Perform_2,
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
    pub untyped_on_call_specs: VectorVoidPtrAllocator,
    /// All expectations for this function mocker.
    ///
    /// It's undefined behavior to interleave expectations (EXPECT_CALLs
    /// or ON_CALLs) and mock function calls.  Also, the order of
    /// expectations is important.  Therefore it's a logic race condition
    /// to read/write untyped_expectations concurrently.  In order for
    /// tools like tsan to catch concurrent read/write accesses to
    /// untyped_expectations, we deliberately leave accesses to it
    /// unprotected.
    pub untyped_expectations: VectorExpectationBaseSharedPtrAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFunctionMockerBaseVtable {
    pub destroy: unsafe fn(*mut UntypedFunctionMockerBase),
    pub delete: unsafe fn(*mut UntypedFunctionMockerBase),
    pub clear_default_actions_locked: unsafe fn(*mut UntypedFunctionMockerBase),
    pub untyped_describe_uninteresting_call:
        unsafe fn(*const UntypedFunctionMockerBase, *const rt::c_void, *mut basic_ostream),
    pub untyped_find_matching_expectation: unsafe fn(
        *mut UntypedFunctionMockerBase,
        *const rt::c_void,
        *mut *const rt::c_void,
        *mut bool,
        *mut basic_ostream,
        *mut basic_ostream,
    ) -> *const ExpectationBase,
    pub untyped_print_args: unsafe fn(*const UntypedFunctionMockerBase, *const rt::c_void, *mut basic_ostream),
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
    pub unsafe fn assert_spec_property(self, property: bool, failure_message: *const basic_string<i8>) {
        assert_(property, self.file, self.line, failure_message);
    }

    /// Expects that the ON_CALL() statement has a certain property.
    #[inline]
    pub unsafe fn expect_spec_property(self, property: bool, failure_message: *const basic_string<i8>) {
        expect(property, self.file, self.line, failure_message);
    }
}

/// This template class implements an ON_CALL spec.
/// class OnCallSpec
#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub type OnCallSpec_2 = OnCallSpec<tuple<Matcher<*mut Isolate>>, tuple<*mut Isolate>, function_3<*mut Isolate>>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> OnCallSpec<T, U, V> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        V: Destroy<(), (), (), 0, 0, 0>,
        Matcher<*const U, U>: gtest_matchers::Destroy,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Action::<V>::destroy(&raw mut (*this).action);
        <Matcher<*const U, U> as gtest_matchers::Destroy>::destroy(&raw mut (*this).extra_matcher);
        <T as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).matchers);
    }

    /// Constructs an OnCallSpec object from the information inside
    /// the parenthesis of an ON_CALL() statement.
    #[inline]
    pub unsafe fn construct(this: *mut Self, a_file: *const i8, a_line: i32, matchers: *const T)
    where
        T: New<*const T, false, (), (), (), false>,
        Matcher<*const U, U>: gtest_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>,
        V: New_4,
    {
        *(this as *mut UntypedOnCallSpecBase) = UntypedOnCallSpecBase::new(a_file, a_line);
        (*this).matchers = <T as New<*const T, false, (), (), (), false>>::new(matchers);
        a::<*const U, U>(&raw mut (*this).extra_matcher);
        (*this).action = Action::<V>::new();
    }

    /// Implements the .will_by_default() clause.
    #[inline]
    pub unsafe fn will_by_default(this: *mut Self, action: *const Action<V>) -> *mut Self
    where
        V: ToBool + Assign_3,
    {
        {
            rt::temp!(t, basic_string<i8>);
            let a = ((*this).base.last_clause as i32) < UntypedOnCallSpecBaseClause::WillByDefault as i32;
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c".WillByDefault() must appear exactly once in an ON_CALL().".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let a_2 = t.live() as *const basic_string<i8>;
            (*this).base.expect_spec_property(a, a_2);
        }
        (*this).base.last_clause = UntypedOnCallSpecBaseClause::WillByDefault;
        {
            rt::temp!(t, basic_string<i8>);
            let a = !Action::<V>::is_do_default(action);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"DoDefault() cannot be used in ON_CALL().".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let a_2 = t.live() as *const basic_string<i8>;
            (*this).base.expect_spec_property(a, a_2);
        }
        Action::<V>::assign(&raw mut (*this).action, action);
        this
    }

    /// Returns true if and only if the given arguments match the matchers.
    #[inline]
    pub unsafe fn matches(this: *const Self, args: *const U) -> bool
    where
        *const T: TupleMatches<*const U, T, U>,
    {
        <*const T as TupleMatches<*const U, T, U>>::tuple_matches(&raw const (*this).matchers, args)
            && MatcherBase::<*const U, U>::matches(&raw const (*this).extra_matcher.base, args)
    }

    /// Returns the action specified by the user.
    #[inline]
    pub unsafe fn get_action(this: *const Self) -> *const Action<V> {
        {
            rt::temp!(t, basic_string<i8>);
            let a = matches!((*this).base.last_clause, UntypedOnCallSpecBaseClause::WillByDefault);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c".WillByDefault() must appear exactly once in an ON_CALL().".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let a_2 = t.live() as *const basic_string<i8>;
            (*this).base.assert_spec_property(a, a_2);
        }
        &raw const (*this).action
    }
}

#[cfg(feature = "unittests")]
pub type OnCallSpec_3 = OnCallSpec<tuple<MatcherFn>, TupleFn, function_15>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_4 = OnCallSpec<tuple_5, tuple_5, function_2<*const i8>>;

#[cfg(feature = "unittests")]
impl<T: Copy> OnCallSpec<tuple_5, tuple_5, T> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Action::<T>::destroy(&raw mut (*this).action);
        Matcher::<*const tuple_5, tuple_5>::destroy_tuple(&raw mut (*this).extra_matcher);
    }

    #[inline]
    pub unsafe fn matches_tuple(this: *const Self, args: *const tuple_5) -> bool {
        tuple_matches::<tuple_5, tuple_5, TuplePrefix0, tuple_5, tuple_5, (), (), 0, (), (), 0, (), (), 0>(
            (*this).matchers,
            *args,
        ) && MatcherBase::<*const tuple_5, tuple_5>::matches(&raw const (*this).extra_matcher.base, args)
    }
}

#[cfg(feature = "unittests")]
pub type OnCallSpec_5 = OnCallSpec<tuple_5, tuple_5, function_2<optional<EmbedderStackState>>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_6 = OnCallSpec<tuple_5, tuple_5, function_2<optional<i32>>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_7 = OnCallSpec<tuple_5, tuple_5, function_2<usize>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_8 = OnCallSpec<TupleObjectLocalMatcher, TupleObjectLocal, function_41>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_9 = OnCallSpec<TupleSharedArrayBufferLocalMatcher, TupleSharedArrayBufferLocal, function_42>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_10 = OnCallSpec<tuple<Matcher<*mut Isolate>>, tuple<*mut Isolate>, function_43>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_11 = OnCallSpec<TupleU32Matcher, tuple_2<*mut Isolate, u32>, function_44>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_12 = OnCallSpec<tuple<Matcher<*mut Node>>, tuple<*mut Node>, function_3<*mut Node, Reduction>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_13 = OnCallSpec<tuple_5, tuple_5, function_6>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_14 =
    OnCallSpec<tuple<Matcher<EmbedderStackState>>, tuple<EmbedderStackState>, function<*const __policy_storage, i32>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_15 =
    OnCallSpec<tuple<Matcher<GCConfig>>, tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_16 = OnCallSpec<tuple<Matcher<f64>>, tuple<f64>, function<*const __policy_storage, f64>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_17 =
    OnCallSpec<TupleSourceLocationIdleTask, tuple_2<UniquePtrIdleTask, *const SourceLocation>, function_76>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_18 =
    OnCallSpec<TupleSourceLocationTask, tuple_2<UniquePtrTask, *const SourceLocation>, function_77>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_19 = OnCallSpec<TupleF64Matcher, TupleF64Task, function_78>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_20 = OnCallSpec<tuple<Matcher<usize>>, tuple<usize>, function<*const __policy_storage, usize>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_21 =
    OnCallSpec<tuple<Matcher<*mut Node>>, tuple<*mut Node>, function<*const __policy_storage, *mut Node>>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_22 = OnCallSpec<TupleNodePtrMatcher, tuple_2<*mut Node, *mut Node>, function_111>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_23 = OnCallSpec<TupleNodePtrMatcherU32, TupleNodePtrNodeU32, function_112>;

#[cfg(feature = "unittests")]
pub type OnCallSpec_24 = OnCallSpec<TupleNodePtrMatcherNode, TupleNodePtrNodeNode_3, function_113>;

pub trait Matches<T>: Sized {
    unsafe fn matches(this: *const Self, args: *const T) -> bool;
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Matches<tuple<T>> for OnCallSpec<tuple<Matcher<T>>, tuple<T>, U> {
    #[inline(always)]
    unsafe fn matches(this: *const Self, args: *const tuple<T>) -> bool {
        OnCallSpec::<tuple<Matcher<T>>, tuple<T>, U>::matches(this, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> Matches<tuple_2<T, U>>
    for OnCallSpec<tuple_2<Matcher<T>, Matcher<U, V>>, tuple_2<T, U>, W>
where
    *const tuple_2<Matcher<T>, Matcher<U, V>>:
        TupleMatches<*const tuple_2<T, U>, tuple_2<Matcher<T>, Matcher<U, V>>, tuple_2<T, U>>,
{
    #[inline(always)]
    unsafe fn matches(this: *const Self, args: *const tuple_2<T, U>) -> bool {
        OnCallSpec::<tuple_2<Matcher<T>, Matcher<U, V>>, tuple_2<T, U>, W>::matches(this, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Matches<tuple_3<T, U, V>>
    for OnCallSpec<tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple_3<T, U, V>, function_7<*mut X, U, V>>
where
    *const tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>:
        TupleMatches<*const tuple_3<T, U, V>, tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple_3<T, U, V>>,
{
    #[inline(always)]
    unsafe fn matches(this: *const Self, args: *const tuple_3<T, U, V>) -> bool {
        OnCallSpec::<tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple_3<T, U, V>, function_7<*mut X, U, V>>::matches(this, args)
    }
}

#[cfg(feature = "unittests")]
impl Matches<TupleNodePtrNodeNode_3> for OnCallSpec_24 {
    #[inline(always)]
    unsafe fn matches(this: *const Self, args: *const TupleNodePtrNodeNode_3) -> bool {
        OnCallSpec_24::matches(this, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Matches<tuple_5> for OnCallSpec<tuple_5, tuple_5, T> {
    #[inline(always)]
    unsafe fn matches(this: *const Self, args: *const tuple_5) -> bool {
        OnCallSpec::<tuple_5, tuple_5, T>::matches_tuple(this, args)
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
    pub const fn call_reaction(number: u32) -> Self {
        if !matches!(number, 0..=2) {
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
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self { expectation_base: <shared_ptr<ExpectationBase>>::new_copy((*p1).expectation_base) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <shared_ptr<ExpectationBase>>::assign(&raw mut (*this).expectation_base, (*p1).expectation_base);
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

impl New<*const Expectation, false, (), (), (), false> for Expectation {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { Expectation::new_copy(p1) }
}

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
        SetExpectation::insert::<__tree_node<Expectation, Expectation>, Expectation, (), UniquePtrExpectationTreeNode>(
            &raw mut (*this).expectations,
            e,
        );
        this
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> TreeConstIteratorExpectation {
        SetExpectation::begin_const(&raw const (*this).expectations)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> TreeConstIteratorExpectation {
        SetExpectation::end_const(&raw const (*this).expectations)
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
                UniquePtrExpectation,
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
    pub source_text: basic_string<i8>,
    /// User-readable name for the expectation.
    pub description: basic_string<i8>,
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
    pub untyped_actions: VectorVoidPtrAllocator,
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
    pub unsafe fn source_text(this: *const Self) -> *const i8 {
        <basic_string<i8>>::c_str(&raw const (*this).source_text)
    }

    /// Returns the cardinality specified in the expectation spec.
    #[inline]
    pub unsafe fn cardinality(this: *const Self) -> *const Cardinality { &raw const (*this).cardinality }

    /// Describes the source file location of this expectation.
    #[inline]
    pub unsafe fn describe_location_to(this: *const Self, os: *mut basic_ostream) {
        {
            rt::temp!(t, basic_string<i8>);
            format_file_location(t.p(), Self::file(this), Self::line(this));
            print_str(print_string(os, t.live()), c" ".as_ptr());
        }
    }

    /// Expects that the EXPECT_CALL() statement has the given property.
    #[inline]
    pub unsafe fn expect_spec_property(this: *const Self, property: bool, failure_message: *const basic_string<i8>) {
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
    pub unsafe fn get_description(this: *const Self) -> *const basic_string<i8> { &raw const (*this).description }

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
    pub maybe_describe_extra_matcher_to: unsafe fn(*mut ExpectationBase, *mut basic_ostream),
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
#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub type TypedExpectation_3 =
    TypedExpectation<tuple<Matcher<*mut Isolate>>, tuple<*mut Isolate>, function_3<*mut Isolate>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_4 = TypedExpectation<tuple<MatcherFn>, TupleFn, function_15>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_5 = TypedExpectation<tuple_5, tuple_5, function_2<*const i8>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_6 = TypedExpectation<tuple_5, tuple_5, function_2<optional<EmbedderStackState>>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_7 = TypedExpectation<tuple_5, tuple_5, function_2<optional<i32>>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_8 = TypedExpectation<tuple_5, tuple_5, function_2<usize>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_9 = TypedExpectation<TupleObjectLocalMatcher, TupleObjectLocal, function_41>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_10 =
    TypedExpectation<TupleSharedArrayBufferLocalMatcher, TupleSharedArrayBufferLocal, function_42>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_11 = TypedExpectation<tuple<Matcher<*mut Isolate>>, tuple<*mut Isolate>, function_43>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_12 = TypedExpectation<TupleU32Matcher, tuple_2<*mut Isolate, u32>, function_44>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_13 =
    TypedExpectation<tuple<Matcher<*mut Node>>, tuple<*mut Node>, function_3<*mut Node, Reduction>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_14 = TypedExpectation<tuple_5, tuple_5, function_6>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_15 = TypedExpectation<
    tuple<Matcher<EmbedderStackState>>,
    tuple<EmbedderStackState>,
    function<*const __policy_storage, i32>,
>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_16 =
    TypedExpectation<tuple<Matcher<GCConfig>>, tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_17 =
    TypedExpectation<tuple<Matcher<f64>>, tuple<f64>, function<*const __policy_storage, f64>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_18 =
    TypedExpectation<TupleSourceLocationIdleTask, tuple_2<UniquePtrIdleTask, *const SourceLocation>, function_76>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_19 =
    TypedExpectation<TupleSourceLocationTask, tuple_2<UniquePtrTask, *const SourceLocation>, function_77>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_20 = TypedExpectation<TupleF64Matcher, TupleF64Task, function_78>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_21 =
    TypedExpectation<tuple<Matcher<usize>>, tuple<usize>, function<*const __policy_storage, usize>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_22 =
    TypedExpectation<tuple<Matcher<*mut Node>>, tuple<*mut Node>, function<*const __policy_storage, *mut Node>>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_23 = TypedExpectation<TupleNodePtrMatcher, tuple_2<*mut Node, *mut Node>, function_111>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_24 = TypedExpectation<TupleNodePtrMatcherU32, TupleNodePtrNodeU32, function_112>;

#[cfg(feature = "unittests")]
pub type TypedExpectation_25 = TypedExpectation<TupleNodePtrMatcherNode, TupleNodePtrNodeNode_3, function_113>;

/// An adaptor that turns a OneAction<F> into something compatible with
/// Action<F>. Must be called at most once.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedExpectationActionAdaptor<T> {
    pub once_action: shared_ptr<OnceAction<T>>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> TypedExpectationActionAdaptor<function_3<*mut T, U>> {
    #[inline]
    pub unsafe fn call(self, args: *mut T) -> U {
        OnceAction::<function_3<*mut T, U>>::call(self.once_action.deref(), args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> TypedExpectationActionAdaptor<function_4<*mut Isolate, T, U>> {
    #[inline]
    pub unsafe fn call_isolate<V: Copy>(self, args: *mut Isolate, args_2: V) -> U
    where
        OnceAction<function_4<*mut Isolate, T, U>>: Call<V, U>,
    {
        <OnceAction<function_4<*mut Isolate, T, U>> as Call<V, U>>::call(self.once_action.deref(), args, args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> rt::Destroy for TypedExpectationActionAdaptor<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedExpectationActionAdaptor<T>) { TypedExpectationActionAdaptor::<T>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> TypedExpectation<T, U, V> {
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
    #[inline]
    pub unsafe fn will_once_action(this: *mut Self, action: *mut Action<V>) -> *mut Self
    where
        V: New<*mut V, false, (), (), (), false>,
    {
        {
            rt::temp!(t, basic_string<i8>);
            ExpectationBase::expect_spec_property(
                this as *const ExpectationBase,
                (*this).base.last_clause as i32 <= ExpectationBaseClause::WillOnce as i32,
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c".WillOnce() cannot appear after .WillRepeatedly() or .RetiresOnSaturation().".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
            );
        }
        (*this).base.last_clause = ExpectationBaseClause::WillOnce;
        VectorVoidPtrAllocator::push_back_move_move(
            &raw mut (*this).base.untyped_actions,
            rt::new_at(rt::operator_new(size_of::<Action<V>>()) as *mut Action<V>, Action::<V>::new_move(action))
                as *const rt::c_void,
        );
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(exactly(VectorVoidPtrAllocator::size(&raw const (*this).base.untyped_actions) as i32)).0,
            );
        }
        this
    }

    /// Implements the .will_repeatedly() clause.
    #[inline]
    pub unsafe fn will_repeatedly(this: *mut Self, action: *const Action<V>) -> *mut Self
    where
        V: Assign_3,
    {
        if matches!((*this).base.last_clause, ExpectationBaseClause::WillRepeatedly) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c".WillRepeatedly() cannot appear more than once in an EXPECT_CALL().".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                ExpectationBase::expect_spec_property(this as *const ExpectationBase, false, t.live());
            }
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                ExpectationBase::expect_spec_property(
                    this as *const ExpectationBase,
                    ((*this).base.last_clause as i32) < ExpectationBaseClause::WillRepeatedly as i32,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c".WillRepeatedly() cannot appear after .RetiresOnSaturation().".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                );
            }
        }
        (*this).base.last_clause = ExpectationBaseClause::WillRepeatedly;
        (*this).base.repeated_action_specified = true;
        Action::<V>::assign(&raw mut (*this).repeated_action, action);
        if !ExpectationBase::cardinality_specified(this as *const ExpectationBase) {
            ExpectationBase::set_cardinality(
                this as *mut ExpectationBase,
                rt::scoped(at_least(VectorVoidPtrAllocator::size(&raw const (*this).base.untyped_actions) as i32)).0,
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

    // The following methods will be called only after the EXPECT_CALL()
    // statement finishes and when the current thread holds
    // g_gmock_mutex.

    /// Returns true if and only if this expectation matches the given arguments.
    #[inline]
    pub unsafe fn matches(this: *const Self, args: *const U) -> bool
    where
        *const T: TupleMatches<*const U, T, U>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        <*const T as TupleMatches<*const U, T, U>>::tuple_matches(&raw const (*this).matchers, args)
            && MatcherBase::<*const U, U>::matches(&raw const (*this).extra_matcher.base, args)
    }

    /// Returns true if and only if this expectation should handle the given
    /// arguments.
    #[inline]
    pub unsafe fn should_handle_arguments(this: *const Self, args: *const U) -> bool
    where
        *const T: TupleMatches<*const U, T, U>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no will_repeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::check_action_count_if_not_done(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::all_prerequisites_are_satisfied(this as *const ExpectationBase)
            && Self::matches(this, args)
    }

    /// Describes the result of matching the arguments against this
    /// expectation to the given ostream.
    #[inline]
    pub unsafe fn explain_match_result_to<const N: usize>(this: *const Self, args: *const U, os: *mut basic_ostream)
    where
        *const T: TupleMatches<*const U, T, U>,
        TuplePrefix<N>: ExplainMatchFailuresTo<T, U>,
        MatcherBase<*const U, U>: DescribeTo_2,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            print_str(
                print_str(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::matches(this, args) {
            if !<*const T as TupleMatches<*const U, T, U>>::tuple_matches(&raw const (*this).matchers, args) {
                explain_match_failure_tuple_to::<T, U, N>(&raw const (*this).matchers, args, os);
            }
            rt::object!(listener = StringMatchResultListener::construct());
            if !MatcherBase::<*const U, U>::match_and_explain(
                &raw const (*this).extra_matcher.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                print_str(os, c"    Expected args: ".as_ptr());
                <MatcherBase<*const U, U> as DescribeTo_2>::describe_to(&raw const (*this).extra_matcher.base, os);
                print_str(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t, basic_string<i8>);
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
                    (*Expectation::expectation_base(TreeConstIteratorExpectation::arrow(&raw const it))).arrow(),
                    os,
                );
                print_str(basic_ostream::shl_i32(print_str(os, c"pre-requisite #".as_ptr()), i), c"\n".as_ptr());
                i = i.wrapping_add(1);
                TreeConstIteratorExpectation::inc(&raw mut it);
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
        {
            rt::temp!(t, basic_string<i8>);
            assert_(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
            );
        }
        let action_count = VectorVoidPtrAllocator::size(&raw const (*this).base.untyped_actions) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified && count > action_count {
            // If there is at least one will_once() and no will_repeatedly(),
            // we warn the user when the will_once() clauses ran out.
            rt::object!(ss = basic_stringstream::construct());
            ExpectationBase::describe_location_to(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
            print_str(
                print_str(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(
                                basic_ostream::shl_i32(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                        as *mut basic_ostream,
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
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
            {
                rt::temp!(t, basic_string<i8>);
                basic_stringstream::str(t.p(), ss);
                log(LogSeverity::Warning, t.live(), 1);
            }
        }
        if count <= action_count {
            *VectorVoidPtrAllocator::index_const(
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
        {
            rt::temp!(t, basic_string<i8>);
            assert_(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
            );
        }
        let action_count = VectorVoidPtrAllocator::size(&raw const (*this).base.untyped_actions) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified && count > action_count {
            // If there is at least one will_once() and no will_repeatedly(),
            // we warn the user when the will_once() clauses ran out.
            rt::object!(ss = basic_stringstream::construct());
            ExpectationBase::describe_location_to(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
            print_str(
                print_str(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(
                                basic_ostream::shl_i32(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                        as *mut basic_ostream,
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
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
            {
                rt::temp!(t, basic_string<i8>);
                basic_stringstream::str(t.p(), ss);
                log(LogSeverity::Warning, t.live(), 1);
            }
        }
        if count <= action_count {
            *VectorVoidPtrAllocator::index_const(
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
        {
            rt::temp!(t, basic_string<i8>);
            assert_(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
            );
        }
        let action_count = VectorVoidPtrAllocator::size(&raw const (*this).base.untyped_actions) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified && count > action_count {
            // If there is at least one will_once() and no will_repeatedly(),
            // we warn the user when the will_once() clauses ran out.
            rt::object!(ss = basic_stringstream::construct());
            ExpectationBase::describe_location_to(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
            print_str(
                print_str(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(
                                basic_ostream::shl_i32(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                        as *mut basic_ostream,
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
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
            {
                rt::temp!(t, basic_string<i8>);
                basic_stringstream::str(t.p(), ss);
                log(LogSeverity::Warning, t.live(), 1);
            }
        }
        if count <= action_count {
            *VectorVoidPtrAllocator::index_const(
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
        {
            rt::temp!(t, basic_string<i8>);
            assert_(
                count >= 1,
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-spec-builders.h".as_ptr(),
                1186,
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"call_count() is <= 0 when GetCurrentAction() is called - this should never happen.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
            );
        }
        let action_count = VectorVoidPtrAllocator::size(&raw const (*this).base.untyped_actions) as i32;
        if action_count > 0 && !(*this).base.repeated_action_specified && count > action_count {
            // If there is at least one will_once() and no will_repeatedly(),
            // we warn the user when the will_once() clauses ran out.
            rt::object!(ss = basic_stringstream::construct());
            ExpectationBase::describe_location_to(
                this as *const ExpectationBase,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
            print_str(
                print_str(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(
                                basic_ostream::shl_i32(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                        as *mut basic_ostream,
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
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
            {
                rt::temp!(t, basic_string<i8>);
                basic_stringstream::str(t.p(), ss);
                log(LogSeverity::Warning, t.live(), 1);
            }
        }
        if count <= action_count {
            *VectorVoidPtrAllocator::index_const(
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
        what: *mut basic_ostream,
        why: *mut basic_ostream,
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
            if !<basic_string<i8>>::empty(expectation_description) {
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
        if !<basic_string<i8>>::empty(expectation_description) {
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
        what: *mut basic_ostream,
        why: *mut basic_ostream,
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
            if !<basic_string<i8>>::empty(expectation_description) {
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
        if !<basic_string<i8>>::empty(expectation_description) {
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
    pub unsafe fn get_action_for_arguments_3(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const U,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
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
            if !<basic_string<i8>>::empty(expectation_description) {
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
        if !<basic_string<i8>>::empty(expectation_description) {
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

    #[inline]
    pub unsafe fn get_action_for_arguments_4(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const U,
        what: *mut basic_ostream,
        why: *mut basic_ostream,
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
            if !<basic_string<i8>>::empty(expectation_description) {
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
        if !<basic_string<i8>>::empty(expectation_description) {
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
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> TypedExpectation<tuple<Matcher<*mut T>>, tuple<*mut T>, function_3<*mut T, U>> {
    /// Preferred, type-safe overload: consume anything that can be directly
    /// converted to a OnceAction, except for Action<F> objects themselves.
    #[inline]
    pub unsafe fn will_once(this: *mut Self, once_action: *mut OnceAction<function_3<*mut T, U>>) -> *mut Self
    where
        function_3<*mut T, U>: rt::Destroy,
        __allocation_guard<
            allocator<SharedPtrEmplaceVtable<OnceAction<function_3<*mut T, U>>>>,
            SharedPtrEmplaceVtable<OnceAction<function_3<*mut T, U>>>,
        >: rt::Destroy,
        Action<function_3<*mut T, U>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
            New_2 + Construct_10<TypedExpectationActionAdaptor<function_3<*mut T, U>>> + NewMove_2,
        SharedPtrEmplaceVtable<OnceAction<function_3<*mut T, U>>>: Construct_4<
                OnceAction<function_3<*mut T, U>>,
                *mut OnceAction<function_3<*mut T, U>>,
                OnceAction<function_3<*mut T, U>>,
            >,
    {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a will_once action will not be called more
        // than once.
        rt::temp!(t, TypedExpectationActionAdaptor<function_3<*mut T, U>>);
        rt::temp!(t_2, Action<function_3<*mut T, U>>);
        Action::<function_3<*mut T, U>>::construct_from_action_adaptor(t_2.p(), {
            *t.p() = TypedExpectationActionAdaptor::<function_3<*mut T, U>> {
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

#[cfg(feature = "unittests")]
impl<T: Copy> TypedExpectation<tuple_5, tuple_5, T> {
    #[inline]
    pub unsafe fn will_once_2(this: *mut Self, once_action: *mut OnceAction<T>) -> *mut Self
    where
        __allocation_guard<allocator<SharedPtrEmplaceVtable<OnceAction<T>>>, SharedPtrEmplaceVtable<OnceAction<T>>>:
            rt::Destroy,
        Action<T>: rt::Destroy,
        T: New_4
            + Assign_2<*mut TypedExpectationActionAdaptor<T>, TypedExpectationActionAdaptor<T>>
            + New<*mut T, false, (), (), (), false>,
        SharedPtrEmplaceVtable<OnceAction<T>>: Construct_4<OnceAction<T>, *mut OnceAction<T>, OnceAction<T>>,
    {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a will_once action will not be called more
        // than once.
        rt::temp!(t, TypedExpectationActionAdaptor<T>);
        rt::temp!(t_2, Action<T>);
        Action::<T>::construct::<*mut TypedExpectationActionAdaptor<T>, TypedExpectationActionAdaptor<T>>(t_2.p(), {
            *t.p() = TypedExpectationActionAdaptor::<T> {
                once_action: make_shared::<*mut OnceAction<T>, OnceAction<T>, OnceAction<T>>(once_action),
                _of: std::marker::PhantomData,
            };
            t.live()
        });
        Self::will_once_action(this, t_2.live())
    }

    #[inline]
    pub unsafe fn matches_tuple(this: *const Self, args: *const tuple_5) -> bool {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        tuple_matches::<tuple_5, tuple_5, TuplePrefix0, tuple_5, tuple_5, (), (), 0, (), (), 0, (), (), 0>(
            (*this).matchers,
            *args,
        ) && MatcherBase::<*const tuple_5, tuple_5>::matches(&raw const (*this).extra_matcher.base, args)
    }

    #[inline]
    pub unsafe fn should_handle_arguments_tuple(this: *const Self, args: *const tuple_5) -> bool {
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

    #[inline]
    pub unsafe fn explain_match_result_to_tuple(this: *const Self, args: *const tuple_5, os: *mut basic_ostream) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            print_str(
                print_str(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::matches_tuple(this, args) {
            if !tuple_matches::<tuple_5, tuple_5, TuplePrefix0, tuple_5, tuple_5, (), (), 0, (), (), 0, (), (), 0>(
                (*this).matchers,
                *args,
            ) {}
            rt::object!(listener = StringMatchResultListener::construct());
            if !MatcherBase::<*const tuple_5, tuple_5>::match_and_explain(
                &raw const (*this).extra_matcher.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                print_str(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const tuple_5, tuple_5>::describe_to(&raw const (*this).extra_matcher.base, os);
                print_str(os, c"\n           Actual: don't match".as_ptr());
                {
                    rt::temp!(t, basic_string<i8>);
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
                    (*Expectation::expectation_base(TreeConstIteratorExpectation::arrow(&raw const it))).arrow(),
                    os,
                );
                print_str(basic_ostream::shl_i32(print_str(os, c"pre-requisite #".as_ptr()), i), c"\n".as_ptr());
                i = i.wrapping_add(1);
                TreeConstIteratorExpectation::inc(&raw mut it);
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

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    TypedExpectation<
        tuple_2<Matcher<*mut Isolate>, Matcher<T>>,
        tuple_2<*mut Isolate, T>,
        function_4<*mut Isolate, U, V>,
    >
{
    #[inline]
    pub unsafe fn will_once_3(
        this: *mut Self,
        once_action: *mut OnceAction<function_4<*mut Isolate, U, V>>,
    ) -> *mut Self
    where
        function_4<*mut Isolate, U, V>: rt::Destroy,
        __allocation_guard<
            allocator<SharedPtrEmplaceVtable<OnceAction<function_4<*mut Isolate, U, V>>>>,
            SharedPtrEmplaceVtable<OnceAction<function_4<*mut Isolate, U, V>>>,
        >: rt::Destroy,
        Action<function_4<*mut Isolate, U, V>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, U) -> V>:
            New_6 + Construct_9<TypedExpectationActionAdaptor<function_4<*mut Isolate, U, V>>> + NewMove_4,
        SharedPtrEmplaceVtable<OnceAction<function_4<*mut Isolate, U, V>>>: Construct_4<
                OnceAction<function_4<*mut Isolate, U, V>>,
                *mut OnceAction<function_4<*mut Isolate, U, V>>,
                OnceAction<function_4<*mut Isolate, U, V>>,
            >,
    {
        // Call the overload below, smuggling the OnceAction as a copyable callable.
        // We know this is safe because a will_once action will not be called more
        // than once.
        rt::temp!(t, TypedExpectationActionAdaptor<function_4<*mut Isolate, U, V>>);
        rt::temp!(t_2, Action<function_4<*mut Isolate, U, V>>);
        Action::<function_4<*mut Isolate, U, V>>::construct_from_action_adaptor_2(t_2.p(), {
            *t.p() = TypedExpectationActionAdaptor::<function_4<*mut Isolate, U, V>> {
                once_action: make_shared::<
                    *mut OnceAction<function_4<*mut Isolate, U, V>>,
                    OnceAction<function_4<*mut Isolate, U, V>>,
                    OnceAction<function_4<*mut Isolate, U, V>>,
                >(once_action),
                _of: std::marker::PhantomData,
            };
            t.live()
        });
        Self::will_once_action(this, t_2.live())
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> TypedExpectationActionAdaptor<T> {
    #[inline]
    pub unsafe fn new_copy(p1: Self) -> Self {
        Self { once_action: <shared_ptr<OnceAction<T>>>::new_copy(p1.once_action), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            once_action: <shared_ptr<OnceAction<T>>>::new_move(&raw mut (*p1).once_action),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<OnceAction<T>>>::destroy(&raw mut (*this).once_action); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedExpectation_2<T, U, V> {
    pub destroy: unsafe fn(*mut TypedExpectation<T, U, V>),
    pub delete: unsafe fn(*mut TypedExpectation<T, U, V>),
    pub maybe_describe_extra_matcher_to: unsafe fn(*mut TypedExpectation<T, U, V>, *mut basic_ostream),
    pub get_handle: unsafe fn(*mut Expectation, *mut TypedExpectation<T, U, V>),
}

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable =
    TypedExpectation_2<tuple<Matcher<*mut Isolate>>, tuple<*mut Isolate>, function_3<*mut Isolate>>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_2 = TypedExpectation_2<tuple_5, tuple_5, function_2<usize>>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_3 = TypedExpectation_2<TupleObjectLocalMatcher, TupleObjectLocal, function_41>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_4 =
    TypedExpectation_2<TupleSharedArrayBufferLocalMatcher, TupleSharedArrayBufferLocal, function_42>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_5 = TypedExpectation_2<tuple<Matcher<*mut Isolate>>, tuple<*mut Isolate>, function_43>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_6 = TypedExpectation_2<TupleU32Matcher, tuple_2<*mut Isolate, u32>, function_44>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_7 =
    TypedExpectation_2<tuple<Matcher<*mut Node>>, tuple<*mut Node>, function_3<*mut Node, Reduction>>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_8 = TypedExpectation_2<tuple_5, tuple_5, function_6>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_9 =
    TypedExpectation_2<tuple<Matcher<GCConfig>>, tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_10 =
    TypedExpectation_2<tuple<Matcher<f64>>, tuple<f64>, function<*const __policy_storage, f64>>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_11 =
    TypedExpectation_2<TupleSourceLocationTask, tuple_2<UniquePtrTask, *const SourceLocation>, function_77>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_12 =
    TypedExpectation_2<tuple<Matcher<usize>>, tuple<usize>, function<*const __policy_storage, usize>>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_13 =
    TypedExpectation_2<tuple<Matcher<*mut Node>>, tuple<*mut Node>, function<*const __policy_storage, *mut Node>>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_14 =
    TypedExpectation_2<TupleNodePtrMatcher, tuple_2<*mut Node, *mut Node>, function_111>;

#[cfg(feature = "unittests")]
pub type TypedExpectationVtable_15 = TypedExpectation_2<TupleNodePtrMatcherNode, TupleNodePtrNodeNode_3, function_113>;

pub trait Construct<T>: Sized {
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const T,
    );
}

#[cfg(feature = "unittests")]
impl Construct<tuple<Matcher<*mut Isolate>>> for TypedExpectation_3 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<*mut Isolate>>,
    ) {
        TypedExpectation_3::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<tuple_5> for TypedExpectation_8 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple_5,
    ) {
        TypedExpectation_8::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<TupleObjectLocalMatcher> for TypedExpectation_9 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const TupleObjectLocalMatcher,
    ) {
        TypedExpectation_9::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<TupleSharedArrayBufferLocalMatcher> for TypedExpectation_10 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const TupleSharedArrayBufferLocalMatcher,
    ) {
        TypedExpectation_10::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<tuple<Matcher<*mut Isolate>>> for TypedExpectation_11 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<*mut Isolate>>,
    ) {
        TypedExpectation_11::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<TupleU32Matcher> for TypedExpectation_12 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const TupleU32Matcher,
    ) {
        TypedExpectation_12::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<tuple<Matcher<*mut Node>>> for TypedExpectation_13 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<*mut Node>>,
    ) {
        TypedExpectation_13::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<tuple_5> for TypedExpectation_14 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple_5,
    ) {
        TypedExpectation_14::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<tuple<Matcher<GCConfig>>> for TypedExpectation_16 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<GCConfig>>,
    ) {
        TypedExpectation_16::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<tuple<Matcher<f64>>> for TypedExpectation_17 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<f64>>,
    ) {
        TypedExpectation_17::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<TupleSourceLocationTask> for TypedExpectation_19 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const TupleSourceLocationTask,
    ) {
        TypedExpectation_19::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<tuple<Matcher<usize>>> for TypedExpectation_21 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<usize>>,
    ) {
        TypedExpectation_21::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<tuple<Matcher<*mut Node>>> for TypedExpectation_22 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const tuple<Matcher<*mut Node>>,
    ) {
        TypedExpectation_22::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<TupleNodePtrMatcher> for TypedExpectation_23 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const TupleNodePtrMatcher,
    ) {
        TypedExpectation_23::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<TupleNodePtrMatcherNode> for TypedExpectation_25 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        owner: *mut FunctionMocker,
        a_file: *const i8,
        a_line: i32,
        a_source_text: *const basic_string<i8>,
        m: *const TupleNodePtrMatcherNode,
    ) {
        TypedExpectation_25::construct(this, owner, a_file, a_line, a_source_text, m)
    }
}

#[cfg(feature = "unittests")]
pub type TypedExpectationActionAdaptor_2 = TypedExpectationActionAdaptor<function_3<*mut Node, Reduction>>;

#[cfg(feature = "unittests")]
impl<T: Copy> NewCopy for TypedExpectationActionAdaptor<T> {
    #[inline(always)]
    unsafe fn new_copy(p1: Self) -> Self { TypedExpectationActionAdaptor::<T>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> NewMove<*mut TypedExpectationActionAdaptor<T>> for TypedExpectationActionAdaptor<T> {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { TypedExpectationActionAdaptor::<T>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for TypedExpectationActionAdaptor<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TypedExpectationActionAdaptor::<T>::destroy(this) }
}

pub trait ShouldHandleArguments<T>: Sized {
    unsafe fn should_handle_arguments(this: *const Self, args: *const T) -> bool;
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ShouldHandleArguments<tuple<T>> for TypedExpectation<tuple<Matcher<T>>, tuple<T>, U> {
    #[inline(always)]
    unsafe fn should_handle_arguments(this: *const Self, args: *const tuple<T>) -> bool {
        TypedExpectation::<tuple<Matcher<T>>, tuple<T>, U>::should_handle_arguments(this, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> ShouldHandleArguments<tuple_2<T, U>>
    for TypedExpectation<tuple_2<Matcher<T>, Matcher<U, V>>, tuple_2<T, U>, W>
where
    *const tuple_2<Matcher<T>, Matcher<U, V>>:
        TupleMatches<*const tuple_2<T, U>, tuple_2<Matcher<T>, Matcher<U, V>>, tuple_2<T, U>>,
{
    #[inline(always)]
    unsafe fn should_handle_arguments(this: *const Self, args: *const tuple_2<T, U>) -> bool {
        TypedExpectation::<tuple_2<Matcher<T>, Matcher<U, V>>, tuple_2<T, U>, W>::should_handle_arguments(this, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ShouldHandleArguments<tuple_3<T, U, V>>
    for TypedExpectation<tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple_3<T, U, V>, function_7<*mut X, U, V>>
where
    *const tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>:
        TupleMatches<*const tuple_3<T, U, V>, tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple_3<T, U, V>>,
{
    #[inline(always)]
    unsafe fn should_handle_arguments(this: *const Self, args: *const tuple_3<T, U, V>) -> bool {
        TypedExpectation::<tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple_3<T, U, V>, function_7<*mut X, U, V>>::should_handle_arguments(this, args)
    }
}

#[cfg(feature = "unittests")]
impl ShouldHandleArguments<TupleNodePtrNodeNode_3> for TypedExpectation_25 {
    #[inline(always)]
    unsafe fn should_handle_arguments(this: *const Self, args: *const TupleNodePtrNodeNode_3) -> bool {
        TypedExpectation_25::should_handle_arguments(this, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ShouldHandleArguments<tuple_5> for TypedExpectation<tuple_5, tuple_5, T> {
    #[inline(always)]
    unsafe fn should_handle_arguments(this: *const Self, args: *const tuple_5) -> bool {
        TypedExpectation::<tuple_5, tuple_5, T>::should_handle_arguments_tuple(this, args)
    }
}

pub trait ExplainMatchResultTo<T>: Sized {
    unsafe fn explain_match_result_to(this: *const Self, args: *const T, os: *mut basic_ostream);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ExplainMatchResultTo<tuple<T>> for TypedExpectation<tuple<Matcher<T>>, tuple<T>, U>
where
    TuplePrefix<1>: ExplainMatchFailuresTo<tuple<Matcher<T>>, tuple<T>>,
    MatcherBase<*const tuple<T>, tuple<T>>: DescribeTo_2,
{
    #[inline(always)]
    unsafe fn explain_match_result_to(this: *const Self, args: *const tuple<T>, os: *mut basic_ostream) {
        TypedExpectation::<tuple<Matcher<T>>, tuple<T>, U>::explain_match_result_to::<1>(this, args, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> ExplainMatchResultTo<tuple_2<T, U>>
    for TypedExpectation<tuple_2<Matcher<T>, Matcher<U, V>>, tuple_2<T, U>, W>
where
    *const tuple_2<Matcher<T>, Matcher<U, V>>:
        TupleMatches<*const tuple_2<T, U>, tuple_2<Matcher<T>, Matcher<U, V>>, tuple_2<T, U>>,
    TuplePrefix<2>: ExplainMatchFailuresTo<tuple_2<Matcher<T>, Matcher<U, V>>, tuple_2<T, U>>,
    MatcherBase<*const tuple_2<T, U>, tuple_2<T, U>>: DescribeTo_2,
{
    #[inline(always)]
    unsafe fn explain_match_result_to(this: *const Self, args: *const tuple_2<T, U>, os: *mut basic_ostream) {
        TypedExpectation::<tuple_2<Matcher<T>, Matcher<U, V>>, tuple_2<T, U>, W>::explain_match_result_to::<2>(
            this, args, os,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ExplainMatchResultTo<tuple_3<T, U, V>>
    for TypedExpectation<tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple_3<T, U, V>, function_7<*mut X, U, V>>
where
    *const tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>:
        TupleMatches<*const tuple_3<T, U, V>, tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple_3<T, U, V>>,
    TuplePrefix<3>: ExplainMatchFailuresTo<tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple_3<T, U, V>>,
    MatcherBase<*const tuple_3<T, U, V>, tuple_3<T, U, V>>: DescribeTo_2,
{
    #[inline(always)]
    unsafe fn explain_match_result_to(this: *const Self, args: *const tuple_3<T, U, V>, os: *mut basic_ostream) {
        TypedExpectation::<tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>, tuple_3<T, U, V>, function_7<*mut X, U, V>>::explain_match_result_to::<3>(this, args, os)
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchResultTo<TupleNodePtrNodeNode_3> for TypedExpectation_25 {
    #[inline(always)]
    unsafe fn explain_match_result_to(this: *const Self, args: *const TupleNodePtrNodeNode_3, os: *mut basic_ostream) {
        TypedExpectation_25::explain_match_result_to::<4>(this, args, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ExplainMatchResultTo<tuple_5> for TypedExpectation<tuple_5, tuple_5, T> {
    #[inline(always)]
    unsafe fn explain_match_result_to(this: *const Self, args: *const tuple_5, os: *mut basic_ostream) {
        TypedExpectation::<tuple_5, tuple_5, T>::explain_match_result_to_tuple(this, args, os)
    }
}

/// class MockSpec
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockSpec<T> {
    /// The function mocker that owns this spec.
    pub function_mocker: *mut FunctionMocker,
    /// The argument matchers specified in the spec.
    pub matchers: T,
}

pub type MockSpec_2 = MockSpec<tuple<Matcher<*mut Isolate>>>;

impl<T: Copy> MockSpec<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        <T as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).matchers);
    }

    /// Constructs a MockSpec object, given the function mocker object
    /// that the spec is associated with.
    #[inline]
    pub unsafe fn new(function_mocker: *mut FunctionMocker, matchers: *const T) -> Self
    where
        T: New<*const T, false, (), (), (), false>,
    {
        Self { function_mocker, matchers: <T as New<*const T, false, (), (), (), false>>::new(matchers) }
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
        T: New<*const T, false, (), (), (), false>,
        Matcher<*const U, U>: gtest_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>,
        V: New_4,
    {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            add_move_str(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                c"ON_CALL(".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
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
        SharedPtrPointerVtable<
            *mut TypedExpectation<T, U, V>,
            shared_ptr_shared_ptr_default_delete<ExpectationBase, TypedExpectation<T, U, V>>,
            allocator<TypedExpectation<T, U, V>>,
        >: New_5<TypedExpectation<T, U, V>, ExpectationBase>,
    {
        let mut source_text = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_move_str(
                t_4.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"EXPECT_CALL(".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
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
            add_move_str(&raw mut source_text, t_4.live(), c")".as_ptr());
        }
        let _source_text = rt::guard(&raw mut source_text);
        {
            rt::temp!(t, basic_string<i8>);
            add_str_string(t.p(), &raw const source_text, c" invoked".as_ptr());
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

pub type MockSpec_3 = MockSpec<tuple<Matcher<*mut Node>>>;

pub type MockSpec_4 = MockSpec<tuple<Matcher<GCConfig>>>;

pub type MockSpec_5 = MockSpec<tuple<Matcher<f64>>>;

pub type MockSpec_6 = MockSpec<tuple<Matcher<usize>>>;

impl MockSpec<tuple_5> {
    #[inline]
    pub unsafe fn new_tuple(function_mocker: *mut FunctionMocker, matchers: tuple_5) -> Self {
        Self { function_mocker, matchers }
    }
}

impl<T: Copy> rt::Destroy for MockSpec<T>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut MockSpec<T>) { MockSpec::<T>::destroy(this) }
}

/// Prints the held value as an action's result to os.
pub unsafe fn print_as_action_result<T: Copy>(result: *const T, os: *mut basic_ostream) {
    print_str(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use universal_print().
    UniversalPrinter::print_2::<T>(result, os);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UninterestingCallCleanupHandler {
    pub reaction: CallReaction,
    pub ss: *mut basic_stringstream,
}

impl UninterestingCallCleanupHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            report_uninteresting_call((*this).reaction, {
                basic_stringstream::str(t.p(), (*this).ss);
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
    pub ss: *mut basic_stringstream,
    pub why: *mut basic_stringstream,
    pub loc: *mut basic_stringstream,
    pub untyped_expectation: *const ExpectationBase,
    pub found: bool,
    pub is_excessive: bool,
}

impl FailureCleanupHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            print_string(
                print_str(
                    ((*this).ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\n".as_ptr(),
                ),
                {
                    basic_stringstream::str(t.p(), (*this).why);
                    t.live()
                },
            );
        }
        if !(*this).found {
            // No expectation matches this call - reports a failure.
            {
                rt::temp!(t, basic_string<i8>);
                basic_stringstream::str(t.p(), (*this).ss);
                expect(false, std::ptr::null::<i8>(), -1, t.live());
            }
        } else if (*this).is_excessive {
            // We had an upper-bound violation and the failure message is in ss.
            {
                rt::temp!(t, basic_string<i8>);
                expect(
                    false,
                    ExpectationBase::file((*this).untyped_expectation),
                    ExpectationBase::line((*this).untyped_expectation),
                    {
                        basic_stringstream::str(t.p(), (*this).ss);
                        t.live()
                    },
                );
            }
        } else {
            // We had an expected call and the matching expectation is
            // described in ss.
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move_move(
                    t_3.p(),
                    {
                        basic_stringstream::str(t.p(), (*this).loc);
                        t.live()
                    },
                    {
                        basic_stringstream::str(t_2.p(), (*this).ss);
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
    /// Returns the ON_CALL spec that matches this mock function with the
    /// given arguments; returns NULL if no matching ON_CALL is found.
    /// L = *
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn find_on_call_spec<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
    ) -> *const OnCallSpec<U, T, V>
    where
        OnCallSpec<U, T, V>: Matches<T>,
    {
        let mut it = VectorVoidPtrAllocator::rbegin_const(&raw const (*this).base.untyped_on_call_specs);
        while ne_ptr___wrap_iter::<*const *const rt::c_void>(
            it,
            VectorVoidPtrAllocator::rend_const(&raw const (*this).base.untyped_on_call_specs),
        ) {
            let spec_ = *it.deref_4() as *const OnCallSpec<U, T, V>;
            if <OnCallSpec<U, T, V> as Matches<T>>::matches(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::inc(&raw mut it);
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
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_default_action<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *const Self,
        args: *mut T,
        call_description: *const basic_string<i8>,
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
        let mut message = rt::room!(basic_string<i8>);
        add_str_string(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        assert_(DefaultValue::<U>::exists::<X>(), rt::EMPTY.as_ptr(), -1, &raw const message);
        <DefaultValue<U> as Get<U>>::get()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_default_action_tuple_move<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *mut T,
        call_description: *const basic_string<i8>,
    ) where
        OnCallSpec<U, T, V>: Matches<T>,
        Action<V>: Perform_2<T>,
    {
        let spec_ = Self::find_on_call_spec::<T, U, V>(this, args);
        if !spec_.is_null() {
            <Action<V> as Perform_2<T>>::perform(OnCallSpec::<U, T, V>::get_action(spec_), *args);
            return;
        }
        let mut message = rt::room!(basic_string<i8>);
        add_str_string(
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
    pub unsafe fn perform_default_action_unique_ptr_tuple_move<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *mut T,
        call_description: *const basic_string<i8>,
    ) where
        T: rt::Destroy + New<*mut T, false, (), (), (), false>,
        OnCallSpec<U, T, V>: Matches<T>,
        V: ToBool,
        *const V: Apply<T>,
    {
        let spec_ = Self::find_on_call_spec::<T, U, V>(this, args);
        if !spec_.is_null() {
            Action::<V>::perform_unique_ptr_tuple::<T>(
                OnCallSpec::<U, T, V>::get_action(spec_),
                <T as New<*mut T, false, (), (), (), false>>::new(args),
            );
            return;
        }
        let mut message = rt::room!(basic_string<i8>);
        add_str_string(
            &raw mut message,
            call_description,
            c"\n    The mock function has no default action set, and its return type has no default value set."
                .as_ptr(),
        );
        let _message = rt::guard(&raw mut message);
        assert_(DefaultValueVoid::exists(), rt::EMPTY.as_ptr(), -1, &raw const message);
    }

    /// Returns the result of invoking this mock function with the given
    /// arguments.  This function can be safely called from multiple
    /// threads concurrently.
    #[inline]
    pub unsafe fn invoke_3<T: Copy, U: Copy>(this: *mut Self, args: T) -> U
    where
        Self: InvokeWith_2<T, U>,
    {
        <Self as InvokeWith_2<T, U>>::invoke_with(this, &mut tuple::<T>::from_u_2(args))
    }

    #[inline]
    pub unsafe fn invoke_2<T: Copy>(this: *mut Self) -> T
    where
        Self: InvokeWith_3<T>,
    {
        <Self as InvokeWith_3<T>>::invoke_with(this, &mut rt::zeroed!(tuple_5))
    }

    #[inline]
    pub unsafe fn invoke_isolate<T: Copy, U: Copy>(this: *mut Self, args: *mut Isolate, args_2: T) -> U
    where
        Self: InvokeWith_4<T, U>,
    {
        <Self as InvokeWith_4<T, U>>::invoke_with(this, &mut tuple_2::<*mut Isolate, T>::with_u(args, args_2))
    }

    #[inline]
    pub unsafe fn invoke<T: Copy>(this: *mut Self, args: T)
    where
        Self: InvokeWith<T>,
    {
        <Self as InvokeWith<T>>::invoke_with(this, &mut tuple::<T>::from_u_2(args));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn invoke_unique_ptr<T: Copy>(
        this: *mut Self,
        mut args: unique_ptr<T, default_delete<T>>,
        args_2: *const SourceLocation,
    ) where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>: rt::Destroy,
        Self: InvokeWith_5<T>,
    {
        let _args = rt::guard(&raw mut args);
        <Self as InvokeWith_5<T>>::invoke_with(
            this,
            &mut rt::scoped(tuple_2::<unique_ptr<T, default_delete<T>>, *const SourceLocation>::with_u_move_2(
                &raw mut args,
                args_2,
            ))
            .0,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with<T: Copy>(ret: *mut MockSpec<tuple<Matcher<T>>>, this: *mut Self, m: *mut Matcher<T>)
    where
        tuple<Matcher<T>>: rt::Destroy,
        Matcher<T>: New<*mut Matcher<T>, false, (), (), (), false> + New<*const Matcher<T>, false, (), (), (), false>,
    {
        *ret = {
            rt::temp!(t, tuple<Matcher<T>>);
            make_tuple_move::<Matcher<T>>(t.p(), m);
            MockSpec::<tuple<Matcher<T>>>::new(this, t.live())
        };
    }

    #[inline]
    pub unsafe fn with_2(this: *mut Self) -> MockSpec<tuple_5> { MockSpec::<tuple_5>::new_tuple(this, make_tuple()) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_matcher<T: Copy, U: Copy, V: Copy>(
        ret: *mut MockSpec<tuple_2<Matcher<T>, Matcher<U, V>>>,
        this: *mut Self,
        m: *mut Matcher<T>,
        m_2: *mut Matcher<U, V>,
    ) where
        tuple_2<Matcher<T>, Matcher<U, V>>: rt::Destroy,
        Matcher<T>: New<*mut Matcher<T>, false, (), (), (), false> + New<*const Matcher<T>, false, (), (), (), false>,
        Matcher<U, V>:
            New<*mut Matcher<U, V>, false, (), (), (), false> + New<*const Matcher<U, V>, false, (), (), (), false>,
    {
        *ret = {
            rt::temp!(t, tuple_2<Matcher<T>, Matcher<U, V>>);
            make_tuple_matcher::<T, U, V>(t.p(), m, m_2);
            MockSpec::<tuple_2<Matcher<T>, Matcher<U, V>>>::new(this, t.live())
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
        T: New<*const T, false, (), (), (), false>,
        Matcher<*const U, U>: gtest_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>,
        V: New_4,
    {
        Mock::register_use_by_on_call_or_expect_call(
            UntypedFunctionMockerBase::mock_object(this as *const UntypedFunctionMockerBase),
            file,
            line,
        );
        let on_call_spec = rt::operator_new(size_of::<OnCallSpec<T, U, V>>()) as *mut OnCallSpec<T, U, V>;
        OnCallSpec::<T, U, V>::construct(on_call_spec, file, line, m);
        VectorVoidPtrAllocator::push_back_move_move(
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
        source_text: *const basic_string<i8>,
        m: *const T,
    ) -> *mut TypedExpectation<T, U, V>
    where
        unique_ptr<TypedExpectation<T, U, V>, default_delete<TypedExpectation<T, U, V>>>: rt::Destroy,
        TypedExpectation<T, U, V>: Construct<T>,
        SharedPtrPointerVtable<
            *mut TypedExpectation<T, U, V>,
            shared_ptr_shared_ptr_default_delete<ExpectationBase, TypedExpectation<T, U, V>>,
            allocator<TypedExpectation<T, U, V>>,
        >: New_5<TypedExpectation<T, U, V>, ExpectationBase>,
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
            untyped_expectation = <shared_ptr<ExpectationBase>>::with_p_3::<TypedExpectation<T, U, V>>(expectation)
        );
        // See the definition of untyped_expectations for why access to
        // it is unprotected here.
        VectorExpectationBaseSharedPtrAllocator::push_back_7(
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
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn describe_default_action_to_2<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
        os: *mut basic_ostream,
    ) where
        OnCallSpec<U, T, V>: Matches<T>,
    {
        let spec_ = Self::find_on_call_spec::<T, U, V>(this, args);
        if spec_.is_null() {
            print_str(os, c"returning default value.\n".as_ptr());
        } else {
            {
                rt::temp!(t, basic_string<i8>);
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn describe_default_action_to<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
        os: *mut basic_ostream,
    ) where
        OnCallSpec<U, T, V>: Matches<T>,
    {
        let spec_ = Self::find_on_call_spec::<T, U, V>(this, args);
        if spec_.is_null() {
            print_str(os, c"returning directly.\n".as_ptr());
        } else {
            {
                rt::temp!(t, basic_string<i8>);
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

    /// Returns the expectation that matches the arguments, or NULL if no
    /// expectation matches them.
    #[cfg(feature = "unittests")]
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
        let mut it =
            VectorExpectationBaseSharedPtrAllocator::rbegin_const(&raw const (*this).base.untyped_expectations);
        while ne_ptr___wrap_iter::<*const shared_ptr<ExpectationBase>>(
            it,
            VectorExpectationBaseSharedPtrAllocator::rend_const(&raw const (*this).base.untyped_expectations),
        ) {
            let exp = (*it.arrow()).get() as *mut TypedExpectation<U, T, V>;
            if <TypedExpectation<U, T, V> as ShouldHandleArguments<T>>::should_handle_arguments(exp, args) {
                return exp;
            }
            ReverseIteratorExpectationBase::inc(&raw mut it);
        }
        std::ptr::null_mut::<TypedExpectation<U, T, V>>()
    }

    /// Returns a message that the arguments don't match any expectation.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_unexpected_call_message_locked_2<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
        os: *mut basic_ostream,
        why: *mut basic_ostream,
    ) where
        OnCallSpec<U, T, V>: Matches<T>,
        TypedExpectation<U, T, V>: ExplainMatchResultTo<T>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        print_str(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::describe_default_action_to_2::<T, U, V>(this, args, os);
        Self::print_tried_expectations_locked::<T, U, V>(this, args, why);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn format_unexpected_call_message_locked<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
        os: *mut basic_ostream,
        why: *mut basic_ostream,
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
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_tried_expectations_locked<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const T,
        why: *mut basic_ostream,
    ) where
        TypedExpectation<U, T, V>: ExplainMatchResultTo<T>,
    {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        let count = VectorExpectationBaseSharedPtrAllocator::size(&raw const (*this).base.untyped_expectations);
        print_str(
            print_str(
                print_str(
                    basic_ostream::shl_usize(print_str(why, c"Google Mock tried the following ".as_ptr()), count),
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
            let expectation = (*VectorExpectationBaseSharedPtrAllocator::index_const(
                &raw const (*this).base.untyped_expectations,
                i,
            ))
            .get() as *mut TypedExpectation<U, T, V>;
            print_str(why, c"\n".as_ptr());
            ExpectationBase::describe_location_to(expectation as *const ExpectationBase, why);
            if count > 1 {
                print_str(basic_ostream::shl_usize(print_str(why, c"tried expectation #".as_ptr()), i), c": ".as_ptr());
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
    pub unsafe fn perform_action<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut T,
        call_description: *const basic_string<i8>,
    ) -> U
    where
        Action<W>: rt::Destroy + Perform<T, U>,
        OnCallSpec<V, T, W>: Matches<T>,
        DefaultValue<U>: IsSet + Get<U>,
        X: Exists,
        W: New<*const W, false, (), (), (), false>,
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
    pub unsafe fn perform_action_tuple_move<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut T,
        call_description: *const basic_string<i8>,
    ) where
        Action<V>: rt::Destroy + Perform_2<T>,
        OnCallSpec<U, T, V>: Matches<T>,
        V: New<*const V, false, (), (), (), false>,
    {
        if untyped_action.is_null() {
            Self::perform_default_action_tuple_move::<T, U, V>(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        rt::scoped!(Action<V>, action = Action::<V>::new_copy(untyped_action as *const Action<V>));
        <Action<V> as Perform_2<T>>::perform(&raw const action, *args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_action_unique_ptr_tuple_move<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut T,
        call_description: *const basic_string<i8>,
    ) where
        T: rt::Destroy + New<*mut T, false, (), (), (), false>,
        Action<V>: rt::Destroy,
        OnCallSpec<U, T, V>: Matches<T>,
        V: ToBool + New<*const V, false, (), (), (), false>,
        *const V: Apply<T>,
    {
        if untyped_action.is_null() {
            Self::perform_default_action_unique_ptr_tuple_move::<T, U, V>(this, args, call_description);
            return;
        }
        // Make a copy of the action before performing it, in case the
        // action deletes the mock object (and thus deletes itself).
        rt::scoped!(Action<V>, action = Action::<V>::new_copy(untyped_action as *const Action<V>));
        Action::<V>::perform_unique_ptr_tuple::<T>(
            &raw const action,
            <T as New<*mut T, false, (), (), (), false>>::new(args),
        );
    }

    /// Perform the supplied action, printing the result to os.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_action_and_print_result_bool<T: Copy, U: Copy>(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple<T>,
        call_description: *const basic_string<i8>,
        os: *mut basic_ostream,
    ) -> bool
    where
        Action<function_3<*mut U>>: rt::Destroy + Perform<tuple<T>, bool>,
        __policy_func<unsafe fn(*const __policy_storage, *mut U) -> bool>: NewCopy_3,
    {
        let result = Self::perform_action::<
            tuple<T>,
            bool,
            tuple<Matcher<T>>,
            function_3<*mut U>,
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
        call_description: *const basic_string<i8>,
        os: *mut basic_ostream,
    ) -> T_2
    where
        Action<V>: rt::Destroy + Perform<T, T_2>,
        OnCallSpec<U, T, V>: Matches<T>,
        DefaultValue<T_2>: IsSet + Get<T_2>,
        V: New<*const V, false, (), (), (), false>,
    {
        let result = Self::perform_action::<T, T_2, U, V, BuiltInDefaultValue<T_2>>(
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
    pub unsafe fn perform_action_and_print_result_void<T: Copy, U: Copy>(
        this: *mut Self,
        untyped_action: *const rt::c_void,
        args: *mut T,
        call_description: *const basic_string<i8>,
        p4: *mut basic_ostream,
    ) where
        Self: PerformAction<T, U>,
    {
        <Self as PerformAction<T, U>>::perform_action(this, untyped_action, args, call_description);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionMocker_2 {
    pub destroy: unsafe fn(*mut FunctionMocker),
    pub delete: unsafe fn(*mut FunctionMocker),
    pub clear_default_actions_locked: unsafe fn(*mut FunctionMocker),
    pub untyped_describe_uninteresting_call: unsafe fn(*const FunctionMocker, *const rt::c_void, *mut basic_ostream),
    pub untyped_find_matching_expectation: unsafe fn(
        *mut FunctionMocker,
        *const rt::c_void,
        *mut *const rt::c_void,
        *mut bool,
        *mut basic_ostream,
        *mut basic_ostream,
    ) -> *const ExpectationBase,
    pub untyped_print_args: unsafe fn(*const FunctionMocker, *const rt::c_void, *mut basic_ostream),
}

pub trait PerformAction<T, U>: Sized {
    unsafe fn perform_action(
        this: *const FunctionMocker,
        untyped_action: *const rt::c_void,
        args: *mut T,
        call_description: *const basic_string<i8>,
    );
}

#[cfg(feature = "unittests")]
impl PerformAction<tuple_5, ()> for FunctionMocker {
    #[inline(always)]
    unsafe fn perform_action(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_5,
        call_description: *const basic_string<i8>,
    ) {
        FunctionMocker::perform_action_tuple_move::<tuple_5, tuple_5, function_6>(
            this,
            untyped_action,
            args,
            call_description,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> PerformAction<tuple<T>, U> for FunctionMocker
where
    Action<function<*const __policy_storage, U>>: rt::Destroy + Perform_2<tuple<T>>,
    __policy_func<unsafe fn(*const __policy_storage, U)>: functional::NewCopy,
{
    #[inline(always)]
    unsafe fn perform_action(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple<T>,
        call_description: *const basic_string<i8>,
    ) {
        FunctionMocker::perform_action_tuple_move::<tuple<T>, tuple<Matcher<T>>, function<*const __policy_storage, U>>(
            this,
            untyped_action,
            args,
            call_description,
        )
    }
}

#[cfg(feature = "unittests")]
impl PerformAction<tuple_2<*mut Node, *mut Node>, ()> for FunctionMocker {
    #[inline(always)]
    unsafe fn perform_action(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut tuple_2<*mut Node, *mut Node>,
        call_description: *const basic_string<i8>,
    ) {
        FunctionMocker::perform_action_tuple_move::<tuple_2<*mut Node, *mut Node>, TupleNodePtrMatcher, function_111>(
            this,
            untyped_action,
            args,
            call_description,
        )
    }
}

#[cfg(feature = "unittests")]
impl PerformAction<TupleNodePtrNodeU32, ()> for FunctionMocker {
    #[inline(always)]
    unsafe fn perform_action(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut TupleNodePtrNodeU32,
        call_description: *const basic_string<i8>,
    ) {
        FunctionMocker::perform_action_tuple_move::<TupleNodePtrNodeU32, TupleNodePtrMatcherU32, function_112>(
            this,
            untyped_action,
            args,
            call_description,
        )
    }
}

#[cfg(feature = "unittests")]
impl PerformAction<TupleNodePtrNodeNode_3, ()> for FunctionMocker {
    #[inline(always)]
    unsafe fn perform_action(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut TupleNodePtrNodeNode_3,
        call_description: *const basic_string<i8>,
    ) {
        FunctionMocker::perform_action_tuple_move::<TupleNodePtrNodeNode_3, TupleNodePtrMatcherNode, function_113>(
            this,
            untyped_action,
            args,
            call_description,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> PerformAction<tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>, ()> for FunctionMocker
where
    tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>: rt::Destroy,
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
        args: *mut tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
        call_description: *const basic_string<i8>,
    ) {
        FunctionMocker::perform_action_unique_ptr_tuple_move::<
            tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
            tuple_2<Matcher<unique_ptr<T, default_delete<T>>>, Matcher<*const SourceLocation, SourceLocation>>,
            function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation>,
        >(this, untyped_action, args, call_description)
    }
}

#[cfg(feature = "unittests")]
impl PerformAction<TupleF64Task, ()> for FunctionMocker {
    #[inline(always)]
    unsafe fn perform_action(
        this: *const Self,
        untyped_action: *const rt::c_void,
        args: *mut TupleF64Task,
        call_description: *const basic_string<i8>,
    ) {
        FunctionMocker::perform_action_unique_ptr_tuple_move::<TupleF64Task, TupleF64Matcher, function_78>(
            this,
            untyped_action,
            args,
            call_description,
        )
    }
}

pub trait InvokeWith_2<T, U>: Sized {
    unsafe fn invoke_with(this: *mut FunctionMocker, args: *mut tuple<T>) -> U;
}

pub trait InvokeWith_3<T>: Sized {
    unsafe fn invoke_with(this: *mut FunctionMocker, args: *mut tuple_5) -> T;
}

pub trait InvokeWith_4<T, U>: Sized {
    unsafe fn invoke_with(this: *mut FunctionMocker, args: *mut tuple_2<*mut Isolate, T>) -> U;
}

pub trait InvokeWith<T>: Sized {
    unsafe fn invoke_with(this: *mut FunctionMocker, args: *mut tuple<T>);
}

pub trait InvokeWith_5<T>: Sized {
    unsafe fn invoke_with(
        this: *mut FunctionMocker,
        args: *mut tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    );
}

#[cfg(feature = "unittests")]
impl InvokeWith_2<*mut Isolate, bool> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple<*mut Isolate>) -> bool {
        FunctionMocker::invoke_with_isolate(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith_2<FunctionRef<unsafe fn(usize) -> bool>, bool> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut TupleFn) -> bool { FunctionMocker::invoke_with_fn(this, args) }
}

#[cfg(feature = "unittests")]
impl InvokeWith_3<*const i8> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple_5) -> *const i8 {
        FunctionMocker::invoke_with_tuple(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith_3<optional<EmbedderStackState>> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple_5) -> optional<EmbedderStackState> {
        FunctionMocker::invoke_with_tuple_2(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith_3<optional<i32>> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple_5) -> optional<i32> {
        FunctionMocker::invoke_with_tuple_3(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith_3<usize> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple_5) -> usize {
        FunctionMocker::invoke_with_tuple_4(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith_4<Local<Object>, Maybe<bool>> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut TupleObjectLocal) -> Maybe<bool> {
        FunctionMocker::invoke_with_isolate_2(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith_4<Local<SharedArrayBuffer>, Maybe<u32>> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut TupleSharedArrayBufferLocal) -> Maybe<u32> {
        FunctionMocker::invoke_with_isolate_3(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith_2<*mut Isolate, MaybeLocal<Object>> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple<*mut Isolate>) -> MaybeLocal<Object> {
        FunctionMocker::invoke_with_isolate_4(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith_4<u32, MaybeLocal<SharedArrayBuffer>> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple_2<*mut Isolate, u32>) -> MaybeLocal<SharedArrayBuffer> {
        FunctionMocker::invoke_with_isolate_5(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith_2<*mut Node, Reduction> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple<*mut Node>) -> Reduction {
        FunctionMocker::invoke_with_node(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith<EmbedderStackState> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple<EmbedderStackState>) {
        FunctionMocker::invoke_with_embedder_stack_state(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith<GCConfig> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple<GCConfig>) {
        FunctionMocker::invoke_with_gc_config(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith<f64> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple<f64>) { FunctionMocker::invoke_with_f64(this, args) }
}

#[cfg(feature = "unittests")]
impl InvokeWith_5<IdleTask> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple_2<UniquePtrIdleTask, *const SourceLocation>) {
        FunctionMocker::invoke_with_idle_task(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith_5<Task> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple_2<UniquePtrTask, *const SourceLocation>) {
        FunctionMocker::invoke_with_task(this, args)
    }
}

#[cfg(feature = "unittests")]
impl InvokeWith<usize> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple<usize>) { FunctionMocker::invoke_with_usize(this, args) }
}

#[cfg(feature = "unittests")]
impl InvokeWith<*mut Node> for FunctionMocker {
    #[inline(always)]
    unsafe fn invoke_with(this: *mut Self, args: *mut tuple<*mut Node>) {
        FunctionMocker::invoke_with_node_2(this, args)
    }
}
