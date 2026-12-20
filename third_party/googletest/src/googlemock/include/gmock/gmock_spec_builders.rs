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

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, string};
use crate::test_::common::copies::lib::__memory::shared_ptr::{
    op_eq_ExpectationBase_ExpectationBase, shared_ptr_Expectation, shared_ptr_ExpectationBase,
};
use crate::test_::common::copies::lib::__tree::__tree_const_iterator_Expectation_9f63;
use crate::test_::common::copies::lib::__vector::vector::{vector_const_void_ptr, vector_shared_ptr_ExpectationBase};
use crate::test_::common::copies::lib::set::set_Expectation_Less;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::Cardinality;
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Assert, Expect, kInfo,
};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::Log;
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::{ReportUninterestingCall, g_gmock_mutex};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{Mutex, MutexBase};
use crate::third_party::googletest::src::googletest::src::gtest_port::FormatFileLocation;

// Abstract base class of FunctionMocker.  This is the
// type-agnostic part of the function mocker interface.  Its pure
// virtual methods are implemented by FunctionMocker.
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
    // Address of the mock object this mock method belongs to.  Only
    // valid after this mock method has been called or
    // ON_CALL/EXPECT_CALL has been invoked on it.
    pub mock_obj_: *const rt::c_void,
    // Name of the function being mocked.  Only valid after this mock
    // method has been called.
    pub name_: *const i8,
    // All default action specs for this function mocker.
    pub untyped_on_call_specs_: vector_const_void_ptr,
    // All expectations for this function mocker.
    //
    // It's undefined behavior to interleave expectations (EXPECT_CALLs
    // or ON_CALLs) and mock function calls.  Also, the order of
    // expectations is important.  Therefore it's a logic race condition
    // to read/write untyped_expectations_ concurrently.  In order for
    // tools like tsan to catch concurrent read/write accesses to
    // untyped_expectations, we deliberately leave accesses to it
    // unprotected.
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

// Untyped base class for OnCallSpec<F>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedOnCallSpecBase {
    pub file_: *const i8,
    pub line_: i32,
    // The last clause in the ON_CALL() statement as seen so far.
    // Initially kNone and changes as the statement is parsed.
    pub last_clause_: UntypedOnCallSpecBase_Clause,
}

impl UntypedOnCallSpecBase {
    // The arguments are the location of the ON_CALL() statement.
    #[inline]
    pub unsafe fn new(a_file: *const i8, a_line: i32) -> Self {
        Self { file_: a_file, line_: a_line, last_clause_: Self::kNone }
    }

    // Where in the source file was the default action spec defined?
    #[inline]
    pub unsafe fn file(self) -> *const i8 { self.file_ }

    #[inline]
    pub unsafe fn line(self) -> i32 { self.line_ }
}

// Gives each clause in the ON_CALL() statement a name.
pub type UntypedOnCallSpecBase_Clause = u32;
impl UntypedOnCallSpecBase {
    pub const kNone: UntypedOnCallSpecBase_Clause = 0;
    pub const kWith: UntypedOnCallSpecBase_Clause = 1;
    pub const kWillByDefault: UntypedOnCallSpecBase_Clause = 2;

    // Asserts that the ON_CALL() statement has a certain property.
    #[inline]
    pub unsafe fn AssertSpecProperty(self, property: bool, failure_message: *const string) {
        Assert(property, self.file_, self.line_, failure_message);
    }

    // Expects that the ON_CALL() statement has a certain property.
    #[inline]
    pub unsafe fn ExpectSpecProperty(self, property: bool, failure_message: *const string) {
        Expect(property, self.file_, self.line_, failure_message);
    }
}

// Possible reactions on uninteresting calls.
pub type CallReaction = u32;
pub const kAllow: CallReaction = 0;
pub const kWarn: CallReaction = 1;
pub const kFail: CallReaction = 2;

// Utilities for manipulating mock objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mock {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expectation {
    // A shared_ptr that co-owns the expectation this handle references.
    pub expectation_base_: shared_ptr_ExpectationBase,
}

impl rt::Destroy for Expectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Expectation) { Expectation::dtor(this) }
}

impl Expectation {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self {
            expectation_base_: shared_ptr_ExpectationBase::new_shared_ptr_ExpectationBase_ref((*p1).expectation_base_),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        shared_ptr_ExpectationBase::op_assign(&raw mut (*this).expectation_base_, (*p1).expectation_base_);
        this
    }

    // Returns true if and only if rhs references the same expectation as this
    // object does.
    #[inline]
    pub unsafe fn op_eq(this: *const Self, rhs: *const Self) -> bool {
        op_eq_ExpectationBase_ExpectationBase((*this).expectation_base_, (*rhs).expectation_base_)
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, rhs: *const Self) -> bool { !Self::op_eq(this, rhs) }
}

// This comparator is needed for putting Expectation objects into a set.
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
    // Returns the expectation this object references.
    #[inline]
    pub unsafe fn expectation_base(this: *const Self) -> *const shared_ptr_ExpectationBase {
        &raw const (*this).expectation_base_
    }
}

// A set of expectation handles.  Useful in the .After() clause of
// EXPECT_CALL() for setting the (partial) order of expectations.  The
// syntax:
//
//   ExpectationSet es;
//   es += EXPECT_CALL(...)...;
//   es += EXPECT_CALL(...)...;
//   EXPECT_CALL(...).After(es)...;
//
// sets three expectations where the last one can only be matched
// after the first two have both been satisfied.
//
// This class is copyable and has value semantics.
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
    pub unsafe fn dtor(this: *mut Self) { set_Expectation_Less::dtor(&raw mut (*this).expectations_); }

    // Constructs an empty set.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { set_Expectation_Less::ctor(&raw mut (*this).expectations_); }

    // Implements the syntax
    //   expectation_set += EXPECT_CALL(...);
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, e: *const Expectation) -> *mut Self {
        set_Expectation_Less::insert(&raw mut (*this).expectations_, e);
        this
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_Expectation_9f63 {
        set_Expectation_Less::begin(&raw const (*this).expectations_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_Expectation_9f63 {
        set_Expectation_Less::end(&raw const (*this).expectations_)
    }
}

// Sequence objects are used by a user to specify the relative order
// in which the expectations should match.  They are copyable (we rely
// on the compiler-defined copy constructor and assignment operator).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sequence {
    // The last expectation in this sequence.
    pub last_expectation_: shared_ptr_Expectation,
}

impl rt::Destroy for Sequence {
    #[inline(always)]
    unsafe fn destroy(this: *mut Sequence) { Sequence::dtor(this) }
}

impl Sequence {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_Expectation::dtor(&raw mut (*this).last_expectation_); }

    // Constructs an empty sequence.
    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<Expectation>()) as *mut Expectation;
        Expectation::ctor(p_1);
        Self { last_expectation_: shared_ptr_Expectation::new_Expectation_0(p_1) }
    }
}

// An object of this type causes all EXPECT_CALL() statements
// encountered in its scope to be put in an anonymous sequence.  The
// work is done in the constructor and destructor.  You should only
// create an InSequence object on the stack.
//
// The sole purpose for this class is to support easy definition of
// sequential expectations, e.g.
//
//   {
//     InSequence dummy;  // The name of the object doesn't matter.
//
//     // The following expectations must match in the order they appear.
//     EXPECT_CALL(a, Bar())...;
//     EXPECT_CALL(a, Baz())...;
//     ...
//     EXPECT_CALL(b, Xyz())...;
//   }
//
// You can create InSequence objects in multiple threads, as long as
// they are used to affect different mock objects.  The idea is that
// each thread can create and set up its own mocks as if it's the only
// thread.  However, for clarity of your tests we recommend you to set
// up mocks in the main thread unless you have a good reason not to do
// so.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InSequence {
    pub sequence_created_: bool,
}

impl rt::Destroy for InSequence {
    #[inline(always)]
    unsafe fn destroy(this: *mut InSequence) { InSequence::dtor(this) }
}

// Base class for implementing expectations.
//
// There are two reasons for having a type-agnostic base class for
// Expectation:
//
//   1. We need to store collections of expectations of different
//   types (e.g. all pre-requisites of a particular expectation, all
//   expectations in a sequence).  Therefore these expectation objects
//   must share a common base class.
//
//   2. We can avoid binary code bloat by moving methods not depending
//   on the template argument of Expectation to the base class.
//
// This class is internal and mustn't be used by user code directly.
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
    // This group of fields are part of the spec and won't change after
    // an EXPECT_CALL() statement finishes.
    pub file_: *const i8,
    pub line_: i32,
    pub source_text_: string,
    pub description_: string,
    // True if and only if the cardinality is specified explicitly.
    pub cardinality_specified_: bool,
    pub cardinality_: Cardinality,
    // The immediate pre-requisites (i.e. expectations that must be
    // satisfied before this expectation can be matched) of this
    // expectation.  We use std::shared_ptr in the set because we want an
    // Expectation object to be co-owned by its FunctionMocker and its
    // successors.  This allows multiple mock objects to be deleted at
    // different times.
    pub immediate_prerequisites_: ExpectationSet,
    // This group of fields are the current state of the expectation,
    // and can change as the mock function is called.
    pub call_count_: i32,
    pub retired_: bool,
    pub untyped_actions_: vector_const_void_ptr,
    pub extra_matcher_specified_: bool,
    pub repeated_action_specified_: bool,
    pub retires_on_saturation_: bool,
    pub last_clause_: ExpectationBase_Clause,
    pub action_count_checked_: bool,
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
    // Where in the source file was the expectation spec defined?
    #[inline]
    pub unsafe fn file(this: *const Self) -> *const i8 { (*this).file_ }

    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 { (*this).line_ }

    #[inline]
    pub unsafe fn source_text(this: *const Self) -> *const i8 { string::c_str(&raw const (*this).source_text_) }

    // Returns the cardinality specified in the expectation spec.
    #[inline]
    pub unsafe fn cardinality(this: *const Self) -> *const Cardinality { &raw const (*this).cardinality_ }

    // Describes the source file location of this expectation.
    #[inline]
    pub unsafe fn DescribeLocationTo(this: *const Self, os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            FormatFileLocation(t_1.p(), Self::file(this), Self::line(this));
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live()), c" ".as_ptr());
        }
    }
}

pub type ExpectationBase_Clause = u32;
impl ExpectationBase {
    pub const kNone: ExpectationBase_Clause = 0;
    pub const kWith: ExpectationBase_Clause = 1;
    pub const kTimes: ExpectationBase_Clause = 2;
    pub const kInSequence: ExpectationBase_Clause = 3;
    pub const kAfter: ExpectationBase_Clause = 4;
    pub const kWillOnce: ExpectationBase_Clause = 5;
    pub const kWillRepeatedly: ExpectationBase_Clause = 6;
    pub const kRetiresOnSaturation: ExpectationBase_Clause = 7;

    // Expects that the EXPECT_CALL() statement has the given property.
    #[inline]
    pub unsafe fn ExpectSpecProperty(this: *const Self, property: bool, failure_message: *const string) {
        Expect(property, (*this).file_, (*this).line_, failure_message);
    }

    // Returns true if and only if the user specified the cardinality
    // explicitly using a .Times().
    #[inline]
    pub unsafe fn cardinality_specified(this: *const Self) -> bool { (*this).cardinality_specified_ }

    // Sets the cardinality of this expectation spec.
    #[inline]
    pub unsafe fn set_cardinality(this: *mut Self, a_cardinality: Cardinality) {
        Cardinality::op_assign(&raw mut (*this).cardinality_, a_cardinality);
    }

    // Returns true if and only if this expectation is retired.
    #[inline]
    pub unsafe fn is_retired(this: *const Self) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        (*this).retired_
    }

    // Retires this expectation.
    #[inline]
    pub unsafe fn Retire(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        (*this).retired_ = true;
    }

    // Returns a human-readable description of this expectation.
    // Do not rely on this for correctness. It is only for human readability.
    #[inline]
    pub unsafe fn GetDescription(this: *const Self) -> *const string { &raw const (*this).description_ }

    // Returns true if and only if this expectation is satisfied.
    #[inline]
    pub unsafe fn IsSatisfied(this: *const Self) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        (*Self::cardinality(this)).IsSatisfiedByCallCount((*this).call_count_)
    }

    // Returns true if and only if this expectation is saturated.
    #[inline]
    pub unsafe fn IsSaturated(this: *const Self) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        (*Self::cardinality(this)).IsSaturatedByCallCount((*this).call_count_)
    }

    // Returns true if and only if this expectation is over-saturated.
    #[inline]
    pub unsafe fn IsOverSaturated(this: *const Self) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        Cardinality::IsOverSaturatedByCallCount(Self::cardinality(this), (*this).call_count_)
    }

    // Returns the number this expectation has been invoked.
    #[inline]
    pub unsafe fn call_count(this: *const Self) -> i32 {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        (*this).call_count_
    }

    // Increments the number this expectation has been invoked.
    #[inline]
    pub unsafe fn IncrementCallCount(this: *mut Self) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        (*this).call_count_ = (*this).call_count_.wrapping_add(1);
    }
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
            rt::temp!(t_1, string);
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
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(((*this).ss as *mut u8).add(16) as *mut ostream, c"\n".as_ptr()),
                {
                    stringstream::str__const(t_1.p(), (*this).why);
                    t_1.live()
                },
            );
        }
        if !(*this).found {
            // No expectation matches this call - reports a failure.
            {
                rt::temp!(t_2, string);
                stringstream::str__const(t_2.p(), (*this).ss);
                Expect(false, std::ptr::null::<i8>(), -1, t_2.live());
            }
        } else if (*this).is_excessive {
            // We had an upper-bound violation and the failure message is in ss.
            {
                rt::temp!(t_3, string);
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
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::temp!(t_4, string);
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
