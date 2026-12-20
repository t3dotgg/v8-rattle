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
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::lib::__functional::function::{
    __Cr_function_3d7ed, __Cr_function_703b7, __Cr_function_7c2b3, __Cr_function_8eaa9, __Cr_function_fn_d0930,
    __policy_storage,
};
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_92fb3, reverse_iterator};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{op_eq, shared_ptr};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_Expectation_9f63};
use crate::lib::__vector::vector::{vector_const_void_ptr, vector_shared_ptr_ExpectationBase};
use crate::lib::set::set_Expectation_Less;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_Node_ptr_Node_ptr};
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::copies::lib::tuple::make_tuple;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::Cardinality;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PrintIfNotEmpty, StringMatchResultListener, TupleMatches,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Assert, Expect, WithoutMatchers, kInfo, kWarning,
};
use crate::third_party::googletest::src::googlemock::src::gmock_cardinalities::Exactly;
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::Log;
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::{ReportUninterestingCall, g_gmock_mutex};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, Matcher, MatcherBase, MatcherBase_tuple_Isolate_ptr_ref, MatcherBase_tuple_Node_ptr_ref,
    Matcher_FunctionRef_fn,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::internal_UniversalPrinter_13655;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{Mutex, MutexBase};
use crate::third_party::googletest::src::googletest::src::gtest_port::FormatFileLocation;
#[cfg(feature = "unittests")]
use crate::lib::__functional::function::{
    __Cr_function_fn_0dc22, __Cr_function_fn_1027a, __Cr_function_fn_28431, __Cr_function_fn_3eedd,
    __Cr_function_fn_5b4b3, __Cr_function_fn_83133, __Cr_function_fn_8b189, __Cr_function_fn_96194,
    __Cr_function_fn_ccfbc, __Cr_function_fn_d6036, __Cr_function_fn_e17d7,
};
#[cfg(feature = "unittests")]
use crate::lib::__iterator::reverse_iterator::reverse_iterator_6255;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_01b8, tuple_0804, tuple_122e, tuple_6c30, tuple_FunctionRef_fn, tuple_Isolate_ptr_8b82,
    tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_u32, tuple_Matcher_Isolate_ptr_Matcher_u32,
    tuple_Matcher_Node_ptr_829d, tuple_Matcher_Node_ptr_c7d4, tuple_Matcher_Node_ptr_fb6a, tuple_Node_ptr_458a,
    tuple_Node_ptr_Node_ptr_u32, tuple_b8cb, tuple_fe2e, tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_e724,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{make_tuple_Matcher_Isolate_ptr, make_tuple_Matcher_Node_ptr};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ExplainMatchFailureTupleTo_2e7f, ExplainMatchFailureTupleTo_5263, TupleMatches_tuple_tuple,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, DefaultValue_void, OnceAction, testing_Action_fn_1387d, testing_Action_fn_558c8, testing_Action_fn_724bb,
    testing_Action_fn_800e0, testing_Action_fn_ac04e, testing_Action_fn_b56b2, testing_Action_fn_c55fc,
    testing_Action_fn_dd7b1,
};
use rt::offset_of;

/// Abstract base class of FunctionMocker.  This is the
/// type-agnostic part of the function mocker interface.  Its pure
/// virtual methods are implemented by FunctionMocker.
/// class UntypedFunctionMockerBase
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFunctionMockerBase_vtable {
    pub destroy: unsafe fn(*mut UntypedFunctionMockerBase),
    pub delete: unsafe fn(*mut UntypedFunctionMockerBase),
    pub ClearDefaultActionsLocked: unsafe fn(*mut UntypedFunctionMockerBase),
    pub UntypedDescribeUninterestingCall: unsafe fn(*const UntypedFunctionMockerBase, *const rt::c_void, *mut ostream),
    pub UntypedFindMatchingExpectation: unsafe fn(
        *mut UntypedFunctionMockerBase,
        *const rt::c_void,
        *mut *const rt::c_void,
        *mut bool,
        *mut ostream,
        *mut ostream,
    ) -> *const ExpectationBase,
    pub UntypedPrintArgs: unsafe fn(*const UntypedFunctionMockerBase, *const rt::c_void, *mut ostream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFunctionMockerBase {
    pub vptr: *const rt::Table,
    /// Address of the mock object this mock method belongs to.  Only
    /// valid after this mock method has been called or
    /// ON_CALL/EXPECT_CALL has been invoked on it.
    /// Protected by g_gmock_mutex.
    pub mock_obj_: *const rt::c_void,
    /// Name of the function being mocked.  Only valid after this mock
    /// method has been called.
    /// Protected by g_gmock_mutex.
    pub name_: *const i8,
    /// All default action specs for this function mocker.
    pub untyped_on_call_specs_: vector_const_void_ptr,
    /// All expectations for this function mocker.
    ///
    /// It's undefined behavior to interleave expectations (EXPECT_CALLs
    /// or ON_CALLs) and mock function calls.  Also, the order of
    /// expectations is important.  Therefore it's a logic race condition
    /// to read/write untyped_expectations_ concurrently.  In order for
    /// tools like tsan to catch concurrent read/write accesses to
    /// untyped_expectations, we deliberately leave accesses to it
    /// unprotected.
    pub untyped_expectations_: vector_shared_ptr_ExpectationBase,
}

pub static UntypedFunctionMockerBase_VTABLE: rt::Const<(rt::VTable<UntypedFunctionMockerBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UntypedFunctionMockerBase_vtable {
            destroy: UntypedFunctionMockerBase::dtor,
            delete: |p0| unsafe {
                UntypedFunctionMockerBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ClearDefaultActionsLocked: |p0| rt::pure_virtual(),
            UntypedDescribeUninterestingCall: |p0, p1, p2| rt::pure_virtual(),
            UntypedFindMatchingExpectation: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            UntypedPrintArgs: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

/// Untyped base class for OnCallSpec<F>.
/// class UntypedOnCallSpecBase
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedOnCallSpecBase {
    pub file_: *const i8,
    pub line_: i32,
    /// The last clause in the ON_CALL() statement as seen so far.
    /// Initially kNone and changes as the statement is parsed.
    pub last_clause_: UntypedOnCallSpecBase_Clause,
}

impl UntypedOnCallSpecBase {
    /// The arguments are the location of the ON_CALL() statement.
    #[inline]
    pub unsafe fn new(a_file: *const i8, a_line: i32) -> Self {
        Self { file_: a_file, line_: a_line, last_clause_: Self::kNone }
    }

    /// Where in the source file was the default action spec defined?
    #[inline]
    pub unsafe fn file(self) -> *const i8 { self.file_ }

    #[inline]
    pub unsafe fn line(self) -> i32 { self.line_ }
}

/// Gives each clause in the ON_CALL() statement a name.
pub type UntypedOnCallSpecBase_Clause = u32;
impl UntypedOnCallSpecBase {
    /// Do not change the order of the enum members!  The run-time
    /// syntax checking relies on it.
    pub const kNone: UntypedOnCallSpecBase_Clause = 0;
    pub const kWith: UntypedOnCallSpecBase_Clause = 1;
    pub const kWillByDefault: UntypedOnCallSpecBase_Clause = 2;

    /// Asserts that the ON_CALL() statement has a certain property.
    #[inline]
    pub unsafe fn AssertSpecProperty(self, property: bool, failure_message: *const basic_string<i8>) {
        Assert(property, self.file_, self.line_, failure_message);
    }

    /// Expects that the ON_CALL() statement has a certain property.
    #[inline]
    pub unsafe fn ExpectSpecProperty(self, property: bool, failure_message: *const basic_string<i8>) {
        Expect(property, self.file_, self.line_, failure_message);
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
    ///       .WillByDefault(action);
    ///
    /// is recorded in the data members like this:
    ///
    ///   source file that contains the statement => file_
    ///   line number of the statement            => line_
    ///   matchers                                => matchers_
    ///   multi-argument-matcher                  => extra_matcher_
    ///   action                                  => action_
    pub matchers_: T,
    pub extra_matcher_: Matcher<*const U, U>,
    pub action_: V,
}

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_75868 = OnCallSpec<
    __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
    __Cr_tuple_39ed7<*mut Isolate>,
    Action<__Cr_function_8eaa9<*mut Isolate>>,
>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_c77c6 =
    OnCallSpec<__Cr_tuple_39ed7<Matcher_FunctionRef_fn>, tuple_FunctionRef_fn, Action<__Cr_function_fn_0dc22>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_f1aeb =
    OnCallSpec<__Cr_tuple_ae173, __Cr_tuple_ae173, Action<__Cr_function_7c2b3<*const i8>>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_8a91a = OnCallSpec<__Cr_tuple_ae173, __Cr_tuple_ae173, testing_Action_fn_ac04e>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_68677 = OnCallSpec<__Cr_tuple_ae173, __Cr_tuple_ae173, testing_Action_fn_1387d>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_ee30a =
    OnCallSpec<__Cr_tuple_ae173, __Cr_tuple_ae173, Action<__Cr_function_7c2b3<usize>>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_b8747 =
    OnCallSpec<tuple_b8cb, tuple_Isolate_ptr_Local_Object, Action<__Cr_function_fn_ccfbc>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_973a4 = OnCallSpec<tuple_0804, tuple_Isolate_ptr_8b82, Action<__Cr_function_fn_1027a>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_80b09 =
    OnCallSpec<__Cr_tuple_39ed7<Matcher<*mut Isolate>>, __Cr_tuple_39ed7<*mut Isolate>, Action<__Cr_function_fn_96194>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_e6235 =
    OnCallSpec<tuple_Matcher_Isolate_ptr_Matcher_u32, tuple_Isolate_ptr_u32, Action<__Cr_function_fn_3eedd>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_3a1ff =
    OnCallSpec<__Cr_tuple_39ed7<Matcher<*mut Node>>, __Cr_tuple_39ed7<*mut Node>, testing_Action_fn_800e0>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_171b6 = OnCallSpec<__Cr_tuple_ae173, __Cr_tuple_ae173, Action<__Cr_function_fn_d0930>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_f178b =
    OnCallSpec<__Cr_tuple_39ed7<Matcher<EmbedderStackState>>, __Cr_tuple_39ed7<i32>, testing_Action_fn_724bb>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_fd7a1 =
    OnCallSpec<__Cr_tuple_39ed7<Matcher<GCConfig>>, __Cr_tuple_39ed7<GCConfig>, testing_Action_fn_dd7b1>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_8ce2f =
    OnCallSpec<__Cr_tuple_39ed7<Matcher<f64>>, __Cr_tuple_39ed7<f64>, testing_Action_fn_c55fc>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_ef10f = OnCallSpec<tuple_6c30, tuple_122e, Action<__Cr_function_fn_d6036>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_8da9f =
    OnCallSpec<tuple_fe2e, tuple_unique_ptr_Task_e724, Action<__Cr_function_fn_83133>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_a8351 =
    OnCallSpec<tuple_01b8, tuple_unique_ptr_Task_cb6d, Action<__Cr_function_fn_5b4b3>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_88a5d =
    OnCallSpec<__Cr_tuple_39ed7<Matcher<usize>>, __Cr_tuple_39ed7<usize>, testing_Action_fn_b56b2>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_73fad =
    OnCallSpec<__Cr_tuple_39ed7<Matcher<*mut Node>>, __Cr_tuple_39ed7<*mut Node>, testing_Action_fn_558c8>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_52142 =
    OnCallSpec<tuple_Matcher_Node_ptr_829d, tuple_Node_ptr_Node_ptr, Action<__Cr_function_fn_e17d7>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_f3915 =
    OnCallSpec<tuple_Matcher_Node_ptr_fb6a, tuple_Node_ptr_Node_ptr_u32, Action<__Cr_function_fn_8b189>>;

#[cfg(feature = "unittests")]
pub type internal_OnCallSpec_fn_ae9c5 =
    OnCallSpec<tuple_Matcher_Node_ptr_c7d4, tuple_Node_ptr_458a, Action<__Cr_function_fn_28431>>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> OnCallSpec<__Cr_tuple_39ed7<Matcher<T>>, __Cr_tuple_39ed7<T>, Action<U>> {
    /// Returns true if and only if the given arguments match the matchers.
    #[inline]
    pub unsafe fn Matches(this: *const Self, args: *const __Cr_tuple_39ed7<T>) -> bool {
        TupleMatches::<T>(&raw const (*this).matchers_, args)
            && MatcherBase::<*const __Cr_tuple_39ed7<T>, __Cr_tuple_39ed7<T>>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }
}

impl<T: Copy> OnCallSpec<__Cr_tuple_ae173, __Cr_tuple_ae173, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Matches_tuple_ref(this: *const Self, args: *const __Cr_tuple_ae173) -> bool {
        TupleMatches_tuple_tuple((*this).matchers_, *args)
            && MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }
}

impl<T: Copy, U: Copy, V: Copy> OnCallSpec<T, U, V> {
    /// Returns the action specified by the user.
    #[inline]
    pub unsafe fn GetAction(this: *const Self) -> *const V {
        {
            rt::temp!(t_1, basic_string<i8>);
            let a_2 = (*this).base.last_clause_ == UntypedOnCallSpecBase::kWillByDefault;
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c".WillByDefault() must appear exactly once in an ON_CALL().".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            let a_3 = t_1.live() as *const basic_string<i8>;
            (*this).base.AssertSpecProperty(a_2, a_3);
        }
        &raw const (*this).action_
    }
}

/// Possible reactions on uninteresting calls.
pub type CallReaction = u32;
pub const kAllow: CallReaction = 0;
pub const kWarn: CallReaction = 1;
pub const kFail: CallReaction = 2;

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
    pub expectation_base_: shared_ptr<ExpectationBase>,
}

impl rt::Destroy for Expectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Expectation) { Expectation::dtor(this) }
}

impl Expectation {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { expectation_base_: <shared_ptr<ExpectationBase>>::__Cr_new_T_d58d3((*p1).expectation_base_) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <shared_ptr<ExpectationBase>>::__Cr_op_assign_T_ad9e7(
            &raw mut (*this).expectation_base_,
            (*p1).expectation_base_,
        );
        this
    }

    // The compiler-generated copy ctor and operator= work exactly as
    // intended, so we don't need to define our own.

    /// Returns true if and only if rhs references the same expectation as this
    /// object does.
    #[inline]
    pub unsafe fn op_eq(this: *const Self, rhs: *const Self) -> bool {
        op_eq::<ExpectationBase>((*this).expectation_base_, (*rhs).expectation_base_)
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, rhs: *const Self) -> bool { !Self::op_eq(this, rhs) }
}

/// This comparator is needed for putting Expectation objects into a set.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expectation_Less {
    pub _empty: u8,
}

impl Expectation_Less {
    #[inline]
    pub unsafe fn call(self, lhs: *const Expectation, rhs: *const Expectation) -> bool {
        (*lhs).expectation_base_.get() < (*rhs).expectation_base_.get()
    }
}

impl Expectation {
    /// Returns the expectation this object references.
    #[inline]
    pub unsafe fn expectation_base(this: *const Self) -> *const shared_ptr<ExpectationBase> {
        &raw const (*this).expectation_base_
    }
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
    pub expectations_: set_Expectation_Less,
}

impl rt::Destroy for ExpectationSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectationSet) { ExpectationSet::dtor(this) }
}

impl ExpectationSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { set_Expectation_Less::__Cr_dtor_8eeb6(&raw mut (*this).expectations_); }

    /// Constructs an empty set.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { set_Expectation_Less::ctor(&raw mut (*this).expectations_); }

    /// Implements the syntax
    ///   expectation_set += EXPECT_CALL(...);
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, e: *const Expectation) -> *mut Self {
        set_Expectation_Less::insert_Expectation_ref(&raw mut (*this).expectations_, e);
        this
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_Expectation_9f63 {
        set_Expectation_Less::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<Expectation, Expectation>>(
            &raw const (*this).expectations_,
        )
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_Expectation_9f63 {
        set_Expectation_Less::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<Expectation, Expectation>>(
            &raw const (*this).expectations_,
        )
    }
}

/// Sequence objects are used by a user to specify the relative order
/// in which the expectations should match.  They are copyable (we rely
/// on the compiler-defined copy constructor and assignment operator).
/// class Sequence
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sequence {
    /// The last expectation in this sequence.
    pub last_expectation_: shared_ptr<Expectation>,
}

impl rt::Destroy for Sequence {
    #[inline(always)]
    unsafe fn destroy(this: *mut Sequence) { Sequence::dtor(this) }
}

impl Sequence {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <shared_ptr<Expectation>>::dtor(&raw mut (*this).last_expectation_); }

    /// Constructs an empty sequence.
    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<Expectation>()) as *mut Expectation;
        Expectation::ctor(p_1);
        Self { last_expectation_: <shared_ptr<Expectation>>::new_Expectation_0(p_1) }
    }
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
///     EXPECT_CALL(a, Bar())...;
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
    pub sequence_created_: bool,
}

impl rt::Destroy for InSequence {
    #[inline(always)]
    unsafe fn destroy(this: *mut InSequence) { InSequence::dtor(this) }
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
pub struct ExpectationBase_vtable {
    pub destroy: unsafe fn(*mut ExpectationBase),
    pub delete: unsafe fn(*mut ExpectationBase),
    pub MaybeDescribeExtraMatcherTo: unsafe fn(*mut ExpectationBase, *mut ostream),
    pub GetHandle: unsafe fn(*mut Expectation, *mut ExpectationBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectationBase {
    pub vptr: *const rt::Table,
    /// This group of fields are part of the spec and won't change after
    /// an EXPECT_CALL() statement finishes.
    /// The file that contains the expectation.
    pub file_: *const i8,
    /// The line number of the expectation.
    pub line_: i32,
    /// The EXPECT_CALL(...) source text.
    pub source_text_: basic_string<i8>,
    /// User-readable name for the expectation.
    pub description_: basic_string<i8>,
    /// True if and only if the cardinality is specified explicitly.
    pub cardinality_specified_: bool,
    /// The cardinality of the expectation.
    pub cardinality_: Cardinality,
    /// The immediate pre-requisites (i.e. expectations that must be
    /// satisfied before this expectation can be matched) of this
    /// expectation.  We use std::shared_ptr in the set because we want an
    /// Expectation object to be co-owned by its FunctionMocker and its
    /// successors.  This allows multiple mock objects to be deleted at
    /// different times.
    pub immediate_prerequisites_: ExpectationSet,
    /// This group of fields are the current state of the expectation,
    /// and can change as the mock function is called.
    /// How many times this expectation has been invoked.
    pub call_count_: i32,
    /// True if and only if this expectation has retired.
    pub retired_: bool,
    pub untyped_actions_: vector_const_void_ptr,
    pub extra_matcher_specified_: bool,
    /// True if a WillRepeatedly() was specified.
    pub repeated_action_specified_: bool,
    pub retires_on_saturation_: bool,
    pub last_clause_: ExpectationBase_Clause,
    /// Under mutex_.
    pub action_count_checked_: bool,
    /// Protects action_count_checked_.
    pub mutex_: Mutex,
}

pub static ExpectationBase_VTABLE: rt::Const<(rt::VTable<ExpectationBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExpectationBase_vtable {
        destroy: ExpectationBase::dtor,
        delete: |p0| unsafe {
            ExpectationBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MaybeDescribeExtraMatcherTo: |p0, p1| rt::pure_virtual(),
        GetHandle: |p0, p1| rt::pure_virtual(),
    },
},));

impl ExpectationBase {
    /// Where in the source file was the expectation spec defined?
    #[inline]
    pub unsafe fn file(this: *const Self) -> *const i8 { (*this).file_ }

    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 { (*this).line_ }

    #[inline]
    pub unsafe fn source_text(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).source_text_)
    }

    /// Returns the cardinality specified in the expectation spec.
    #[inline]
    pub unsafe fn cardinality(this: *const Self) -> *const Cardinality { &raw const (*this).cardinality_ }

    /// Describes the source file location of this expectation.
    #[inline]
    pub unsafe fn DescribeLocationTo(this: *const Self, os: *mut ostream) {
        {
            rt::temp!(t_1, basic_string<i8>);
            FormatFileLocation(t_1.p(), Self::file(this), Self::line(this));
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live()), c" ".as_ptr());
        }
    }
}

pub type ExpectationBase_Clause = u32;
impl ExpectationBase {
    /// Don't change the order of the enum members!
    pub const kNone: ExpectationBase_Clause = 0;
    pub const kWith: ExpectationBase_Clause = 1;
    pub const kTimes: ExpectationBase_Clause = 2;
    pub const kInSequence: ExpectationBase_Clause = 3;
    pub const kAfter: ExpectationBase_Clause = 4;
    pub const kWillOnce: ExpectationBase_Clause = 5;
    pub const kWillRepeatedly: ExpectationBase_Clause = 6;
    pub const kRetiresOnSaturation: ExpectationBase_Clause = 7;

    /// Expects that the EXPECT_CALL() statement has the given property.
    #[inline]
    pub unsafe fn ExpectSpecProperty(this: *const Self, property: bool, failure_message: *const basic_string<i8>) {
        Expect(property, (*this).file_, (*this).line_, failure_message);
    }

    /// Returns true if and only if the user specified the cardinality
    /// explicitly using a .Times().
    #[inline]
    pub unsafe fn cardinality_specified(this: *const Self) -> bool { (*this).cardinality_specified_ }

    /// Sets the cardinality of this expectation spec.
    #[inline]
    pub unsafe fn set_cardinality(this: *mut Self, a_cardinality: Cardinality) {
        Cardinality::op_assign(&raw mut (*this).cardinality_, a_cardinality);
    }

    /// Returns true if and only if this expectation is retired.
    #[inline]
    pub unsafe fn is_retired(this: *const Self) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        (*this).retired_
    }

    /// Retires this expectation.
    #[inline]
    pub unsafe fn Retire(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        (*this).retired_ = true;
    }

    /// Returns a human-readable description of this expectation.
    /// Do not rely on this for correctness. It is only for human readability.
    #[inline]
    pub unsafe fn GetDescription(this: *const Self) -> *const basic_string<i8> { &raw const (*this).description_ }

    /// Returns true if and only if this expectation is satisfied.
    #[inline]
    pub unsafe fn IsSatisfied(this: *const Self) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        (*Self::cardinality(this)).IsSatisfiedByCallCount((*this).call_count_)
    }

    /// Returns true if and only if this expectation is saturated.
    #[inline]
    pub unsafe fn IsSaturated(this: *const Self) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        (*Self::cardinality(this)).IsSaturatedByCallCount((*this).call_count_)
    }

    /// Returns true if and only if this expectation is over-saturated.
    #[inline]
    pub unsafe fn IsOverSaturated(this: *const Self) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        Cardinality::IsOverSaturatedByCallCount(Self::cardinality(this), (*this).call_count_)
    }

    /// Returns the number this expectation has been invoked.
    #[inline]
    pub unsafe fn call_count(this: *const Self) -> i32 {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        (*this).call_count_
    }

    /// Increments the number this expectation has been invoked.
    #[inline]
    pub unsafe fn IncrementCallCount(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        (*this).call_count_ = (*this).call_count_.wrapping_add(1);
    }
}

/// Implements an expectation for the given function type.
/// class TypedExpectation
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedExpectation<T, U, V> {
    pub base: ExpectationBase,
    /// All the fields below won't change once the EXPECT_CALL()
    /// statement finishes.
    pub owner_: *mut FunctionMocker,
    pub matchers_: T,
    pub extra_matcher_: Matcher<*const U, U>,
    pub repeated_action_: V,
}

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_0a38c = TypedExpectation<
    __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
    __Cr_tuple_39ed7<*mut Isolate>,
    Action<__Cr_function_8eaa9<*mut Isolate>>,
>;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedExpectation_vtable<T, U, V> {
    pub destroy: unsafe fn(*mut TypedExpectation<T, U, Action<V>>),
    pub delete: unsafe fn(*mut TypedExpectation<T, U, Action<V>>),
    pub MaybeDescribeExtraMatcherTo: unsafe fn(*mut TypedExpectation<T, U, Action<V>>, *mut ostream),
    pub GetHandle: unsafe fn(*mut Expectation, *mut TypedExpectation<T, U, Action<V>>),
}

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_874ee = TypedExpectation_vtable<
    __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
    __Cr_tuple_39ed7<*mut Isolate>,
    __Cr_function_8eaa9<*mut Isolate>,
>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_ee398 =
    TypedExpectation<__Cr_tuple_39ed7<Matcher_FunctionRef_fn>, tuple_FunctionRef_fn, Action<__Cr_function_fn_0dc22>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_73b12 =
    TypedExpectation<__Cr_tuple_ae173, __Cr_tuple_ae173, Action<__Cr_function_7c2b3<*const i8>>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_f9d31 =
    TypedExpectation<__Cr_tuple_ae173, __Cr_tuple_ae173, testing_Action_fn_ac04e>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_ee164 =
    TypedExpectation<__Cr_tuple_ae173, __Cr_tuple_ae173, testing_Action_fn_1387d>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_4ad7a =
    TypedExpectation<__Cr_tuple_ae173, __Cr_tuple_ae173, Action<__Cr_function_7c2b3<usize>>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_c2567 =
    TypedExpectation_vtable<__Cr_tuple_ae173, __Cr_tuple_ae173, __Cr_function_7c2b3<usize>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_40b6e =
    TypedExpectation<tuple_b8cb, tuple_Isolate_ptr_Local_Object, Action<__Cr_function_fn_ccfbc>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_30280 =
    TypedExpectation_vtable<tuple_b8cb, tuple_Isolate_ptr_Local_Object, __Cr_function_fn_ccfbc>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_bd0b6 =
    TypedExpectation<tuple_0804, tuple_Isolate_ptr_8b82, Action<__Cr_function_fn_1027a>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_b76f9 =
    TypedExpectation_vtable<tuple_0804, tuple_Isolate_ptr_8b82, __Cr_function_fn_1027a>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_e88a1 = TypedExpectation<
    __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
    __Cr_tuple_39ed7<*mut Isolate>,
    Action<__Cr_function_fn_96194>,
>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_bf4d5 = TypedExpectation_vtable<
    __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
    __Cr_tuple_39ed7<*mut Isolate>,
    __Cr_function_fn_96194,
>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_51e9f =
    TypedExpectation<tuple_Matcher_Isolate_ptr_Matcher_u32, tuple_Isolate_ptr_u32, Action<__Cr_function_fn_3eedd>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_0ae26 =
    TypedExpectation_vtable<tuple_Matcher_Isolate_ptr_Matcher_u32, tuple_Isolate_ptr_u32, __Cr_function_fn_3eedd>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_e2b09 =
    TypedExpectation<__Cr_tuple_39ed7<Matcher<*mut Node>>, __Cr_tuple_39ed7<*mut Node>, testing_Action_fn_800e0>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_c252d = TypedExpectation_vtable<
    __Cr_tuple_39ed7<Matcher<*mut Node>>,
    __Cr_tuple_39ed7<*mut Node>,
    __Cr_function_8eaa9<*mut Node, Reduction>,
>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_f1f5f =
    TypedExpectation<__Cr_tuple_ae173, __Cr_tuple_ae173, Action<__Cr_function_fn_d0930>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_93ec3 =
    TypedExpectation_vtable<__Cr_tuple_ae173, __Cr_tuple_ae173, __Cr_function_fn_d0930>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_feda6 =
    TypedExpectation<__Cr_tuple_39ed7<Matcher<EmbedderStackState>>, __Cr_tuple_39ed7<i32>, testing_Action_fn_724bb>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_a107c =
    TypedExpectation<__Cr_tuple_39ed7<Matcher<GCConfig>>, __Cr_tuple_39ed7<GCConfig>, testing_Action_fn_dd7b1>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_ffc62 = TypedExpectation_vtable<
    __Cr_tuple_39ed7<Matcher<GCConfig>>,
    __Cr_tuple_39ed7<GCConfig>,
    __Cr_function_703b7<*const __policy_storage, *mut GCConfig>,
>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_93854 =
    TypedExpectation<__Cr_tuple_39ed7<Matcher<f64>>, __Cr_tuple_39ed7<f64>, testing_Action_fn_c55fc>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_60595 = TypedExpectation_vtable<
    __Cr_tuple_39ed7<Matcher<f64>>,
    __Cr_tuple_39ed7<f64>,
    __Cr_function_703b7<*const __policy_storage, f64>,
>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_2de1a = TypedExpectation<tuple_6c30, tuple_122e, Action<__Cr_function_fn_d6036>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_288ca =
    TypedExpectation<tuple_fe2e, tuple_unique_ptr_Task_e724, Action<__Cr_function_fn_83133>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_a762a =
    TypedExpectation_vtable<tuple_fe2e, tuple_unique_ptr_Task_e724, __Cr_function_fn_83133>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_3916f =
    TypedExpectation<tuple_01b8, tuple_unique_ptr_Task_cb6d, Action<__Cr_function_fn_5b4b3>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_94e9d =
    TypedExpectation<__Cr_tuple_39ed7<Matcher<usize>>, __Cr_tuple_39ed7<usize>, testing_Action_fn_b56b2>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_ea8f3 = TypedExpectation_vtable<
    __Cr_tuple_39ed7<Matcher<usize>>,
    __Cr_tuple_39ed7<usize>,
    __Cr_function_703b7<*const __policy_storage, usize>,
>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_466db =
    TypedExpectation<__Cr_tuple_39ed7<Matcher<*mut Node>>, __Cr_tuple_39ed7<*mut Node>, testing_Action_fn_558c8>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_f7de6 = TypedExpectation_vtable<
    __Cr_tuple_39ed7<Matcher<*mut Node>>,
    __Cr_tuple_39ed7<*mut Node>,
    __Cr_function_703b7<*const __policy_storage, *mut Node>,
>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_d81f1 =
    TypedExpectation<tuple_Matcher_Node_ptr_829d, tuple_Node_ptr_Node_ptr, Action<__Cr_function_fn_e17d7>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_518df =
    TypedExpectation_vtable<tuple_Matcher_Node_ptr_829d, tuple_Node_ptr_Node_ptr, __Cr_function_fn_e17d7>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_4099d =
    TypedExpectation<tuple_Matcher_Node_ptr_fb6a, tuple_Node_ptr_Node_ptr_u32, Action<__Cr_function_fn_8b189>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_2d598 =
    TypedExpectation<tuple_Matcher_Node_ptr_c7d4, tuple_Node_ptr_458a, Action<__Cr_function_fn_28431>>;

#[cfg(feature = "unittests")]
pub type internal_TypedExpectation_fn_vtable_0f1d4 =
    TypedExpectation_vtable<tuple_Matcher_Node_ptr_c7d4, tuple_Node_ptr_458a, __Cr_function_fn_28431>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> TypedExpectation<T, U, Action<V>> {
    /// Implements the .Times() clause.
    #[inline]
    pub unsafe fn Times_Cardinality_ref(this: *mut Self, a_cardinality: *const Cardinality) -> *mut Self {
        ExpectationBase::UntypedTimes(this as *mut ExpectationBase, a_cardinality);
        this
    }

    /// Implements the .Times() clause.
    #[inline]
    pub unsafe fn Times(this: *mut Self, n: i32) -> *mut Self {
        Self::Times_Cardinality_ref(this, &rt::scoped(Exactly(n)).0)
    }
}

impl<T: Copy, U: Copy, V: Copy> TypedExpectation<T, U, V> {
    /// Returns the action specified by the .WillRepeatedly() clause.
    #[inline]
    pub unsafe fn repeated_action(this: *const Self) -> *const V { &raw const (*this).repeated_action_ }
}

/// An adaptor that turns a OneAction<F> into something compatible with
/// Action<F>. Must be called at most once.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedExpectation_ActionAdaptor<T> {
    pub once_action: shared_ptr<OnceAction<T>>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy> rt::Destroy for TypedExpectation_ActionAdaptor<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedExpectation_ActionAdaptor<T>) { TypedExpectation_ActionAdaptor::<T>::dtor(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> TypedExpectation_ActionAdaptor<T> {
    #[inline]
    pub unsafe fn internal_new_ActionAdaptor_ref_fec05(p1: Self) -> Self {
        Self {
            once_action: <shared_ptr<OnceAction<T>>>::__Cr_new_T_d58d3(p1.once_action),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn internal_new_ActionAdaptor_ref_19379(p1: *mut Self) -> Self {
        Self {
            once_action: <shared_ptr<OnceAction<T>>>::__Cr_new_T_8c1f9(&raw mut (*p1).once_action),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <shared_ptr<OnceAction<T>>>::dtor(&raw mut (*this).once_action); }
}

#[cfg(feature = "unittests")]
pub type TypedExpectation_fn_ActionAdaptor = TypedExpectation_ActionAdaptor<__Cr_function_8eaa9<*mut Node, Reduction>>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> TypedExpectation_ActionAdaptor<__Cr_function_8eaa9<*mut T, U>> {
    #[inline]
    pub unsafe fn call_T(self, args: *mut T) -> U {
        OnceAction::<__Cr_function_8eaa9<*mut T, U>>::Call_T(self.once_action.op_deref(), args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> TypedExpectation_ActionAdaptor<__Cr_function_3d7ed<*mut Isolate, *mut Local<T>, Maybe<U>>> {
    #[inline]
    pub unsafe fn call_Isolate_ptr_ref_T_const(self, args: *mut Isolate, args_2: Local<T>) -> Maybe<U> {
        OnceAction::<__Cr_function_3d7ed<*mut Isolate, *mut Local<T>, Maybe<U>>>::Call_Isolate_ptr_T(
            self.once_action.op_deref(),
            args,
            args_2,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> TypedExpectation<__Cr_tuple_39ed7<Matcher<T>>, __Cr_tuple_39ed7<T>, Action<U>> {
    // The following methods will be called only after the EXPECT_CALL()
    // statement finishes and when the current thread holds
    // g_gmock_mutex.

    /// Returns true if and only if this expectation matches the given arguments.
    #[inline]
    pub unsafe fn Matches(this: *const Self, args: *const __Cr_tuple_39ed7<T>) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        TupleMatches::<T>(&raw const (*this).matchers_, args)
            && MatcherBase::<*const __Cr_tuple_39ed7<T>, __Cr_tuple_39ed7<T>>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }

    /// Returns true if and only if this expectation should handle the given
    /// arguments.
    #[inline]
    pub unsafe fn ShouldHandleArguments(this: *const Self, args: *const __Cr_tuple_39ed7<T>) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no WillRepeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase)
            && Self::Matches(this, args)
    }
}

impl<T: Copy> TypedExpectation<__Cr_tuple_ae173, __Cr_tuple_ae173, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Matches_tuple_ref(this: *const Self, args: *const __Cr_tuple_ae173) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        TupleMatches_tuple_tuple((*this).matchers_, *args)
            && MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::Matches(
                &raw const (*this).extra_matcher_.base,
                args,
            )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ShouldHandleArguments_tuple_ref(this: *const Self, args: *const __Cr_tuple_ae173) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // In case the action count wasn't checked when the expectation
        // was defined (e.g. if this expectation has no WillRepeatedly()
        // or RetiresOnSaturation() clause), we check it when the
        // expectation is used for the first time.
        ExpectationBase::CheckActionCountIfNotDone(this as *const ExpectationBase);
        !ExpectationBase::is_retired(this as *const ExpectationBase)
            && ExpectationBase::AllPrerequisitesAreSatisfied(this as *const ExpectationBase)
            && Self::Matches_tuple_ref(this, args)
    }

    /// Describes the result of matching the arguments against this
    /// expectation to the given ostream.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ExplainMatchResultTo(this: *const Self, args: *const __Cr_tuple_ae173, os: *mut ostream) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches_tuple_ref(this, args) {
            if !TupleMatches_tuple_tuple((*this).matchers_, *args) {}
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::internal_DescribeTo_ostream_ptr_const_585a3(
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

    /// Returns the action that should be taken for the current invocation.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetCurrentAction_FunctionMocker_fn_ptr_tuple_ref_const_c33bb(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const __Cr_tuple_ae173,
    ) -> *const T {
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
            FunctionMocker::internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_f3f8b::<T>(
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
            ) as *const T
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
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetActionForArguments_FunctionMocker_fn_ptr_tuple_ref_ostream_ptr_ost_978cf(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const __Cr_tuple_ae173,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const T {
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
            FunctionMocker::internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_f3f8b::<T>(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<T>();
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
        Self::internal_GetCurrentAction_FunctionMocker_fn_ptr_tuple_ref_const_c33bb(this, mocker, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    TypedExpectation<
        __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
        __Cr_tuple_39ed7<*mut Isolate>,
        Action<__Cr_function_8eaa9<*mut Isolate, T>>,
    >
{
    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_Isolate_ptr_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<*mut Isolate>,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches(this, args) {
            if !TupleMatches::<*mut Isolate>(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_2e7f(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase_tuple_Isolate_ptr_ref::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase_tuple_Isolate_ptr_ref::internal_DescribeTo_ostream_ptr_const_a5e11(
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

#[cfg(feature = "unittests")]
impl<T: Copy> TypedExpectation<__Cr_tuple_39ed7<Matcher<*mut Node>>, __Cr_tuple_39ed7<*mut Node>, Action<T>> {
    #[inline]
    pub unsafe fn ExplainMatchResultTo_tuple_Node_ptr_ref(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<*mut Node>,
        os: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if ExpectationBase::is_retired(this as *const ExpectationBase) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"         Expected: the expectation is active\n".as_ptr()),
                c"           Actual: it is retired\n".as_ptr(),
            );
        } else if !Self::Matches(this, args) {
            if !TupleMatches::<*mut Node>(&raw const (*this).matchers_, args) {
                ExplainMatchFailureTupleTo_5263(&raw const (*this).matchers_, args, os);
            }
            rt::local!(listener, StringMatchResultListener);
            StringMatchResultListener::ctor(listener);
            let _listener = rt::guard(listener);
            if !MatcherBase_tuple_Node_ptr_ref::MatchAndExplain(
                &raw const (*this).extra_matcher_.base,
                args,
                listener as *mut MatchResultListener,
            ) {
                op_shl_char_traits_i8_i8_ptr(os, c"    Expected args: ".as_ptr());
                MatcherBase_tuple_Node_ptr_ref::internal_DescribeTo_ostream_ptr_const_b16c7(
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

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    TypedExpectation<__Cr_tuple_39ed7<Matcher<T>>, __Cr_tuple_39ed7<T>, Action<__Cr_function_8eaa9<*mut U, V>>>
{
    #[inline]
    pub unsafe fn internal_GetCurrentAction_FunctionMocker_fn_ptr_T_const_864f5(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const __Cr_tuple_39ed7<T>,
    ) -> *const Action<__Cr_function_8eaa9<*mut U, V>> {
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
            FunctionMocker::internal_DescribeDefaultActionTo_T_ostream_ptr_const_30155::<T, U, V>(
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
            ) as *const Action<__Cr_function_8eaa9<*mut U, V>>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn internal_GetActionForArguments_FunctionMocker_fn_ptr_T_ostream_ptr_ostream_ptr_43759(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const __Cr_tuple_39ed7<T>,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<__Cr_function_8eaa9<*mut U, V>> {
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
            FunctionMocker::internal_DescribeDefaultActionTo_T_ostream_ptr_const_30155::<T, U, V>(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<__Cr_function_8eaa9<*mut U, V>>>();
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
        Self::internal_GetCurrentAction_FunctionMocker_fn_ptr_T_const_864f5(this, mocker, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    TypedExpectation<
        __Cr_tuple_39ed7<Matcher<T>>,
        __Cr_tuple_39ed7<T>,
        Action<__Cr_function_703b7<*const __policy_storage, U>>,
    >
{
    #[inline]
    pub unsafe fn internal_GetCurrentAction_FunctionMocker_fn_ptr_T_const_df5d9(
        this: *const Self,
        mocker: *const FunctionMocker,
        args: *const __Cr_tuple_39ed7<T>,
    ) -> *const Action<__Cr_function_703b7<*const __policy_storage, U>> {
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
            FunctionMocker::internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73::<T, U>(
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
            ) as *const Action<__Cr_function_703b7<*const __policy_storage, U>>
        } else {
            Self::repeated_action(this)
        }
    }

    #[inline]
    pub unsafe fn internal_GetActionForArguments_FunctionMocker_fn_ptr_T_ostream_ptr_ostream_ptr_d7b1b(
        this: *mut Self,
        mocker: *const FunctionMocker,
        args: *const __Cr_tuple_39ed7<T>,
        what: *mut ostream,
        why: *mut ostream,
    ) -> *const Action<__Cr_function_703b7<*const __policy_storage, U>> {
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
            FunctionMocker::internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73::<T, U>(mocker, args, what);
            ExpectationBase::DescribeCallCountTo(this as *const ExpectationBase, why);
            return std::ptr::null::<Action<__Cr_function_703b7<*const __policy_storage, U>>>();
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
        Self::internal_GetCurrentAction_FunctionMocker_fn_ptr_T_const_df5d9(this, mocker, args)
    }
}

/// class MockSpec
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockSpec<T> {
    /// The function mocker that owns this spec.
    pub function_mocker_: *mut FunctionMocker,
    /// The argument matchers specified in the spec.
    pub matchers_: T,
}

pub type internal_MockSpec_fn_75dfe = MockSpec<__Cr_tuple_39ed7<Matcher<*mut Isolate>>>;

impl internal_MockSpec_fn_75dfe {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_dtor_6a2ad(this: *mut Self) {
        __Cr_tuple_39ed7::<Matcher<*mut Isolate>>::__Cr_dtor_1f48e(&raw mut (*this).matchers_);
    }

    /// Constructs a MockSpec object, given the function mocker object
    /// that the spec is associated with.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_tuple_Matcher_Isolate_ptr_ref(
        function_mocker: *mut FunctionMocker,
        matchers: *const __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
    ) -> Self {
        Self {
            function_mocker_: function_mocker,
            matchers_: __Cr_tuple_39ed7::<Matcher<*mut Isolate>>::new_tuple_Matcher_Isolate_ptr_ref(matchers),
        }
    }
}

pub type internal_MockSpec_fn_af0de = MockSpec<__Cr_tuple_39ed7<Matcher<*mut Node>>>;

impl internal_MockSpec_fn_af0de {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_dtor_e3085(this: *mut Self) {
        __Cr_tuple_39ed7::<Matcher<*mut Node>>::__Cr_dtor_79d53(&raw mut (*this).matchers_);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_tuple_Matcher_Node_ptr_ref(
        function_mocker: *mut FunctionMocker,
        matchers: *const __Cr_tuple_39ed7<Matcher<*mut Node>>,
    ) -> Self {
        Self {
            function_mocker_: function_mocker,
            matchers_: __Cr_tuple_39ed7::<Matcher<*mut Node>>::new_tuple_Matcher_Node_ptr_ref(matchers),
        }
    }
}

pub type internal_MockSpec_fn_a2b42 = MockSpec<__Cr_tuple_39ed7<Matcher<GCConfig>>>;

pub type internal_MockSpec_fn_a9d77 = MockSpec<__Cr_tuple_39ed7<Matcher<f64>>>;

pub type internal_MockSpec_fn_079f7 = MockSpec<__Cr_tuple_39ed7<Matcher<usize>>>;

impl MockSpec<__Cr_tuple_ae173> {
    #[inline]
    pub unsafe fn new(function_mocker: *mut FunctionMocker, matchers: __Cr_tuple_ae173) -> Self {
        Self { function_mocker_: function_mocker, matchers_: matchers }
    }
}

impl<T: Copy> MockSpec<T> {
    /// This operator overload is used to swallow the superfluous parameter list
    /// introduced by the ON/EXPECT_CALL macros. See the macro comments for more
    /// explanation.
    #[inline]
    pub unsafe fn call(this: *mut Self, p1: WithoutMatchers, p2: *mut rt::c_void) -> *mut Self { this }
}

/// Prints the held value as an action's result to os.
pub unsafe fn PrintAsActionResult<T: Copy>(result: *const T, os: *mut ostream) {
    op_shl_char_traits_i8_i8_ptr(os, c"\n          Returns: ".as_ptr());
    // T may be a reference type, so we don't use UniversalPrint().
    internal_UniversalPrinter_13655::internal_Print_T_ostream_ptr_430ab::<T>(result, os);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFunctionMockerBase_UninterestingCallCleanupHandler {
    pub reaction: CallReaction,
    pub ss: *mut stringstream,
}

impl rt::Destroy for UntypedFunctionMockerBase_UninterestingCallCleanupHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UntypedFunctionMockerBase_UninterestingCallCleanupHandler) {
        UntypedFunctionMockerBase_UninterestingCallCleanupHandler::dtor(this)
    }
}

impl UntypedFunctionMockerBase_UninterestingCallCleanupHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            ReportUninterestingCall((*this).reaction, {
                stringstream::str__const(t_1.p(), (*this).ss);
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFunctionMockerBase_FailureCleanupHandler {
    pub ss: *mut stringstream,
    pub why: *mut stringstream,
    pub loc: *mut stringstream,
    pub untyped_expectation: *const ExpectationBase,
    pub found: bool,
    pub is_excessive: bool,
}

impl rt::Destroy for UntypedFunctionMockerBase_FailureCleanupHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UntypedFunctionMockerBase_FailureCleanupHandler) {
        UntypedFunctionMockerBase_FailureCleanupHandler::dtor(this)
    }
}

impl UntypedFunctionMockerBase_FailureCleanupHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    ((*this).ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\n".as_ptr(),
                ),
                {
                    stringstream::str__const(t_1.p(), (*this).why);
                    t_1.live()
                },
            );
        }
        if !(*this).found {
            // No expectation matches this call - reports a failure.
            {
                rt::temp!(t_2, basic_string<i8>);
                stringstream::str__const(t_2.p(), (*this).ss);
                Expect(false, std::ptr::null::<i8>(), -1, t_2.live());
            }
        } else if (*this).is_excessive {
            // We had an upper-bound violation and the failure message is in ss.
            {
                rt::temp!(t_3, basic_string<i8>);
                Expect(
                    false,
                    ExpectationBase::file((*this).untyped_expectation),
                    ExpectationBase::line((*this).untyped_expectation),
                    {
                        stringstream::str__const(t_3.p(), (*this).ss);
                        t_3.live()
                    },
                );
            }
        } else {
            // We had an expected call and the matching expectation is
            // described in ss.
            {
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_4.p(),
                    {
                        stringstream::str__const(t_5.p(), (*this).loc);
                        t_5.live()
                    },
                    {
                        stringstream::str__const(t_6.p(), (*this).ss);
                        t_6.live()
                    },
                );
                Log(kInfo, t_4.live(), 2);
            }
        }
    }
}

/// class FunctionMocker
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionMocker {
    pub base: UntypedFunctionMockerBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionMocker_vtable {
    pub destroy: unsafe fn(*mut FunctionMocker),
    pub delete: unsafe fn(*mut FunctionMocker),
    pub ClearDefaultActionsLocked: unsafe fn(*mut FunctionMocker),
    pub UntypedDescribeUninterestingCall: unsafe fn(*const FunctionMocker, *const rt::c_void, *mut ostream),
    pub UntypedFindMatchingExpectation: unsafe fn(
        *mut FunctionMocker,
        *const rt::c_void,
        *mut *const rt::c_void,
        *mut bool,
        *mut ostream,
        *mut ostream,
    ) -> *const ExpectationBase,
    pub UntypedPrintArgs: unsafe fn(*const FunctionMocker, *const rt::c_void, *mut ostream),
}

impl FunctionMocker {
    /// Returns the ON_CALL spec that matches this mock function with the
    /// given arguments; returns NULL if no matching ON_CALL is found.
    /// L = *
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn FindOnCallSpec<T: Copy, U: Copy>(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<T>,
    ) -> *const OnCallSpec<__Cr_tuple_39ed7<Matcher<T>>, __Cr_tuple_39ed7<T>, Action<U>> {
        let mut it = vector_const_void_ptr::rbegin_const(&raw const (*this).base.untyped_on_call_specs_);
        while __Cr_op_ne_T_T_222_92fb3::<*const rt::c_void>(
            it,
            vector_const_void_ptr::rend_const(&raw const (*this).base.untyped_on_call_specs_),
        ) {
            let spec_ = *it.__Cr_op_deref_const_74643()
                as *const OnCallSpec<__Cr_tuple_39ed7<Matcher<T>>, __Cr_tuple_39ed7<T>, Action<U>>;
            if OnCallSpec::<__Cr_tuple_39ed7<Matcher<T>>, __Cr_tuple_39ed7<T>, Action<U>>::Matches(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null::<OnCallSpec<__Cr_tuple_39ed7<Matcher<T>>, __Cr_tuple_39ed7<T>, Action<U>>>()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn FindOnCallSpec_tuple_ref<T: Copy>(
        this: *const Self,
        args: *const __Cr_tuple_ae173,
    ) -> *const OnCallSpec<__Cr_tuple_ae173, __Cr_tuple_ae173, T> {
        let mut it = vector_const_void_ptr::rbegin_const(&raw const (*this).base.untyped_on_call_specs_);
        while __Cr_op_ne_T_T_222_92fb3::<*const rt::c_void>(
            it,
            vector_const_void_ptr::rend_const(&raw const (*this).base.untyped_on_call_specs_),
        ) {
            let spec_ = *it.__Cr_op_deref_const_74643() as *const OnCallSpec<__Cr_tuple_ae173, __Cr_tuple_ae173, T>;
            if OnCallSpec::<__Cr_tuple_ae173, __Cr_tuple_ae173, T>::Matches_tuple_ref(spec_, args) {
                return spec_;
            }
            reverse_iterator::<__wrap_iter<*const *const rt::c_void>>::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null::<OnCallSpec<__Cr_tuple_ae173, __Cr_tuple_ae173, T>>()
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
    pub unsafe fn PerformDefaultAction<T: Copy>(
        this: *const Self,
        args: *mut __Cr_tuple_39ed7<T>,
        call_description: *const basic_string<i8>,
    ) {
        let spec_ = Self::FindOnCallSpec::<T, __Cr_function_703b7<*const __policy_storage, T>>(this, args);
        if !spec_.is_null() {
            Action::<__Cr_function_703b7<*const __policy_storage, T>>::testing_Perform_T_const_decc3(
                OnCallSpec::<
                    __Cr_tuple_39ed7<Matcher<T>>,
                    __Cr_tuple_39ed7<T>,
                    Action<__Cr_function_703b7<*const __policy_storage, T>>,
                >::GetAction(spec_),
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn With_Matcher_Isolate_ptr(
        ret: *mut internal_MockSpec_fn_75dfe,
        this: *mut Self,
        m: *mut Matcher<*mut Isolate>,
    ) {
        *ret = {
            rt::temp!(t_1, __Cr_tuple_39ed7<Matcher<*mut Isolate>>);
            make_tuple_Matcher_Isolate_ptr(t_1.p(), m);
            internal_MockSpec_fn_75dfe::new_tuple_Matcher_Isolate_ptr_ref(this, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn With(this: *mut Self) -> MockSpec<__Cr_tuple_ae173> {
        MockSpec::<__Cr_tuple_ae173>::new(this, make_tuple())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn With_Matcher_Node_ptr(
        ret: *mut internal_MockSpec_fn_af0de,
        this: *mut Self,
        m: *mut Matcher<*mut Node>,
    ) {
        *ret = {
            rt::temp!(t_1, __Cr_tuple_39ed7<Matcher<*mut Node>>);
            make_tuple_Matcher_Node_ptr(t_1.p(), m);
            internal_MockSpec_fn_af0de::new_tuple_Matcher_Node_ptr_ref(this, t_1.live())
        };
    }

    // Some utilities needed for implementing UntypedInvokeWith().

    /// Describes what default action will be performed for the given
    /// arguments.
    /// L = *
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_DescribeDefaultActionTo_T_ostream_ptr_const_30155<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<T>,
        os: *mut ostream,
    ) {
        let spec_ = Self::FindOnCallSpec::<T, __Cr_function_8eaa9<*mut U, V>>(this, args);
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_f3f8b<T: Copy>(
        this: *const Self,
        args: *const __Cr_tuple_ae173,
        os: *mut ostream,
    ) {
        let spec_ = Self::FindOnCallSpec_tuple_ref::<T>(this, args);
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_DescribeDefaultActionTo_T_ostream_ptr_const_e9a73<T: Copy, U: Copy>(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<T>,
        os: *mut ostream,
    ) {
        let spec_ = Self::FindOnCallSpec::<T, __Cr_function_703b7<*const __policy_storage, U>>(this, args);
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

    /// Returns the expectation that matches the arguments, or NULL if no
    /// expectation matches them.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn FindMatchingExpectationLocked<T: Copy, U: Copy>(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<T>,
    ) -> *mut TypedExpectation<__Cr_tuple_39ed7<Matcher<T>>, __Cr_tuple_39ed7<T>, Action<U>> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        let mut it = vector_shared_ptr_ExpectationBase::rbegin_const(&raw const (*this).base.untyped_expectations_);
        while __Cr_op_ne_T_T_222_92fb3::<shared_ptr<ExpectationBase>>(
            it,
            vector_shared_ptr_ExpectationBase::rend_const(&raw const (*this).base.untyped_expectations_),
        ) {
            let exp = (*it.__Cr_op_arrow_const_e95fd()).get()
                as *mut TypedExpectation<__Cr_tuple_39ed7<Matcher<T>>, __Cr_tuple_39ed7<T>, Action<U>>;
            if TypedExpectation::<__Cr_tuple_39ed7<Matcher<T>>, __Cr_tuple_39ed7<T>, Action<U>>::ShouldHandleArguments(
                exp, args,
            ) {
                return exp;
            }
            reverse_iterator_6255::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null_mut::<TypedExpectation<__Cr_tuple_39ed7<Matcher<T>>, __Cr_tuple_39ed7<T>, Action<U>>>()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn FindMatchingExpectationLocked_tuple_ref<T: Copy>(
        this: *const Self,
        args: *const __Cr_tuple_ae173,
    ) -> *mut TypedExpectation<__Cr_tuple_ae173, __Cr_tuple_ae173, T> {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // See the definition of untyped_expectations_ for why access to
        // it is unprotected here.
        let mut it = vector_shared_ptr_ExpectationBase::rbegin_const(&raw const (*this).base.untyped_expectations_);
        while __Cr_op_ne_T_T_222_92fb3::<shared_ptr<ExpectationBase>>(
            it,
            vector_shared_ptr_ExpectationBase::rend_const(&raw const (*this).base.untyped_expectations_),
        ) {
            let exp =
                (*it.__Cr_op_arrow_const_e95fd()).get() as *mut TypedExpectation<__Cr_tuple_ae173, __Cr_tuple_ae173, T>;
            if TypedExpectation::<__Cr_tuple_ae173, __Cr_tuple_ae173, T>::ShouldHandleArguments_tuple_ref(exp, args) {
                return exp;
            }
            reverse_iterator_6255::__Cr_op_inc_51e05(&raw mut it);
        }
        std::ptr::null_mut::<TypedExpectation<__Cr_tuple_ae173, __Cr_tuple_ae173, T>>()
    }

    /// Returns a message that the arguments don't match any expectation.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn FormatUnexpectedCallMessageLocked_tuple_Isolate_ptr_ref<T: Copy>(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<*mut Isolate>,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_T_ostream_ptr_const_30155::<*mut Isolate, Isolate, T>(this, args, os);
        Self::PrintTriedExpectationsLocked_tuple_Isolate_ptr_ref::<T>(this, args, why);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_FormatUnexpectedCallMessageLocked_tuple_ref_ostream_ptr_ostream_ptr_const_f12fb<T: Copy>(
        this: *const Self,
        args: *const __Cr_tuple_ae173,
        os: *mut ostream,
        why: *mut ostream,
    ) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        op_shl_char_traits_i8_i8_ptr(os, c"\nUnexpected mock function call - ".as_ptr());
        Self::internal_DescribeDefaultActionTo_tuple_ref_ostream_ptr_const_f3f8b::<T>(this, args, os);
        Self::PrintTriedExpectationsLocked::<T>(this, args, why);
    }

    /// Prints a list of expectations that have been tried against the
    /// current mock function call.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_Isolate_ptr_ref<T: Copy>(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<*mut Isolate>,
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
                    .get()
                    as *mut TypedExpectation<
                        __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
                        __Cr_tuple_39ed7<*mut Isolate>,
                        Action<__Cr_function_8eaa9<*mut Isolate, T>>,
                    >;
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
            TypedExpectation::<
                __Cr_tuple_39ed7<Matcher<*mut Isolate>>,
                __Cr_tuple_39ed7<*mut Isolate>,
                Action<__Cr_function_8eaa9<*mut Isolate, T>>,
            >::ExplainMatchResultTo_tuple_Isolate_ptr_ref(expectation, args, why);
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked<T: Copy>(
        this: *const Self,
        args: *const __Cr_tuple_ae173,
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
                    .get() as *mut TypedExpectation<__Cr_tuple_ae173, __Cr_tuple_ae173, T>;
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
            TypedExpectation::<__Cr_tuple_ae173, __Cr_tuple_ae173, T>::ExplainMatchResultTo(expectation, args, why);
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn PrintTriedExpectationsLocked_tuple_Node_ptr_ref<T: Copy>(
        this: *const Self,
        args: *const __Cr_tuple_39ed7<*mut Node>,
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
                    .get()
                    as *mut TypedExpectation<
                        __Cr_tuple_39ed7<Matcher<*mut Node>>,
                        __Cr_tuple_39ed7<*mut Node>,
                        Action<T>,
                    >;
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
            TypedExpectation::<__Cr_tuple_39ed7<Matcher<*mut Node>>, __Cr_tuple_39ed7<*mut Node>, Action<T>>::ExplainMatchResultTo_tuple_Node_ptr_ref(expectation, args, why);
            ExpectationBase::DescribeCallCountTo(expectation as *const ExpectationBase, why);
        }
    }
}
