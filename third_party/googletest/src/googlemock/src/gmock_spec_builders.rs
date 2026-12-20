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
// From third_party/googletest/src/googlemock/src/gmock-spec-builders.cc

use crate::imports::{_Exit, cerr, cout};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690, op_eq_i8_char_traits_i8_allocator_i8, string,
};
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::test_::common::copies::lib::__iterator::wrap_iter::{__wrap_iter_7f91, op_eq_shared_ptr_ExpectationBase_ptr};
use crate::test_::common::copies::lib::__memory::shared_ptr::{op_eq_ExpectationBase, shared_ptr_ExpectationBase};
use crate::test_::common::copies::lib::__tree::{
    __tree_const_iterator_Expectation_9f63, __tree_const_iterator_bcc8,
    op_ne___tree_const_iterator_Expectation_9f63_ref, op_ne___tree_const_iterator_bcc8_ref,
};
use crate::test_::common::copies::lib::__vector::vector::{
    vector_ExpectationBase_ptr, vector_const_ExpectationBase_ptr, vector_const_void_ptr,
    vector_shared_ptr_ExpectationBase,
};
use crate::test_::common::copies::lib::map::{
    __map_const_iterator_c36e, __map_iterator_5143, map_const_void_ptr_MockObjectState, op_ne,
    op_ne___map_const_iterator_c36e_ref,
};
use crate::test_::common::copies::lib::set::set_UntypedFunctionMockerBase_ptr;
use crate::test_::common::copies::lib::unordered_map::unordered_map_usize_CallReaction;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::Cardinality;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    CallReaction, Expectation, ExpectationBase, ExpectationBase_VTABLE, ExpectationBase_vtable, ExpectationSet,
    InSequence, Mock, Sequence, UntypedFunctionMockerBase, UntypedFunctionMockerBase_VTABLE,
    UntypedFunctionMockerBase_vtable, kAllow, kFail, kWarn,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Assert, Expect, LogSeverity, kInfo, kInfoVerbosity, kWarning,
};
use crate::third_party::googletest::src::googlemock::src::gmock::{
    FLAGS_gmock_catch_leaked_mocks, FLAGS_gmock_default_mock_behavior, FLAGS_gmock_verbose,
};
use crate::third_party::googletest::src::googlemock::src::gmock_cardinalities::Exactly;
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::Log;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestInfo, UnitTest};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestMutexLock, Mutex, MutexBase, ThreadLocal_Sequence_ptr,
};
use crate::third_party::googletest::src::googletest::src::gtest_port::FormatFileLocation;

pub static g_gmock_mutex: rt::Global<MutexBase> = rt::Global::zeroed();

pub unsafe fn LogWithLocation(severity: LogSeverity, file: *const i8, line: i32, message: *const string) {
    rt::large!(s, ostringstream);
    ostringstream::ctor(s);
    let _s = rt::guard(s);
    {
        rt::temp!(t_1, string);
        FormatFileLocation(t_1.p(), file, line);
        ostream::__Cr_op_shl_fn_54236(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(s as *mut ostream, t_1.live()),
                    c" ".as_ptr(),
                ),
                message,
            ),
            Some(endl_i8_char_traits_i8),
        )
    };
    {
        rt::temp!(t_2, string);
        ostringstream::str__const(t_2.p(), s);
        Log(severity, t_2.live(), 0);
    }
}

impl ExpectationBase {
    // Constructs an ExpectationBase object.
    pub unsafe fn ctor(this: *mut Self, a_file: *const i8, a_line: i32, a_source_text: *const string) {
        (*this).vptr = &raw const ExpectationBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).file_ = a_file;
        (*this).line_ = a_line;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).source_text_, a_source_text);
        string::ctor(&raw mut (*this).description_);
        (*this).cardinality_specified_ = false;
        (*this).cardinality_ = Exactly(1);
        ExpectationSet::ctor(&raw mut (*this).immediate_prerequisites_);
        (*this).call_count_ = 0;
        (*this).retired_ = false;
        (*this).untyped_actions_ = vector_const_void_ptr::new();
        (*this).extra_matcher_specified_ = false;
        (*this).repeated_action_specified_ = false;
        (*this).retires_on_saturation_ = false;
        (*this).last_clause_ = Self::kNone;
        (*this).action_count_checked_ = false;
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    // Destructs an ExpectationBase object.
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const ExpectationBase_VTABLE.0.0.slots as *const rt::Table;
        Mutex::dtor(&raw mut (*this).mutex_);
        vector_const_void_ptr::dtor(&raw mut (*this).untyped_actions_);
        ExpectationSet::dtor(&raw mut (*this).immediate_prerequisites_);
        Cardinality::dtor(&raw mut (*this).cardinality_);
        string::dtor(&raw mut (*this).description_);
        string::dtor(&raw mut (*this).source_text_);
    }

    // Explicitly specifies the cardinality of this expectation.  Used by
    // the subclasses to implement the .Times() clause.
    pub unsafe fn SpecifyCardinality(this: *mut Self, a_cardinality: *const Cardinality) {
        (*this).cardinality_specified_ = true;
        Cardinality::op_assign(&raw mut (*this).cardinality_, *a_cardinality);
    }

    // Retires all pre-requisites of this expectation.
    pub unsafe fn RetireAllPreRequisites(this: *mut Self) {
        if Self::is_retired(this) {
            // We can take this short-cut as we never retire an expectation
            // until we have retired all its pre-requisites.
            return;
        }
        let mut expectations = rt::room!(vector_ExpectationBase_ptr);
        vector_ExpectationBase_ptr::ctor(&raw mut expectations, 1, &{ this });
        let _expectations = rt::guard(&raw mut expectations);
        while !vector_ExpectationBase_ptr::empty(&raw const expectations) {
            let exp = *vector_ExpectationBase_ptr::back(&raw mut expectations);
            vector_ExpectationBase_ptr::pop_back(&raw mut expectations);
            let mut it = ExpectationSet::begin(&raw const (*exp).immediate_prerequisites_);
            while op_ne___tree_const_iterator_Expectation_9f63_ref(
                it,
                ExpectationSet::end(&raw const (*exp).immediate_prerequisites_),
            ) {
                let next: *mut Self =
                    (*Expectation::expectation_base(__tree_const_iterator_Expectation_9f63::op_arrow(&raw const it)))
                        .get();
                if !Self::is_retired(next) {
                    Self::Retire(next);
                    vector_ExpectationBase_ptr::push_back(&raw mut expectations, &raw const next);
                }
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
        }
    }

    // Returns true if and only if all pre-requisites of this expectation
    // have been satisfied.
    pub unsafe fn AllPrerequisitesAreSatisfied(this: *const Self) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let mut expectations = rt::room!(vector_const_ExpectationBase_ptr);
        vector_const_ExpectationBase_ptr::ctor(&raw mut expectations, 1, &{ this });
        let _expectations = rt::guard(&raw mut expectations);
        while !vector_const_ExpectationBase_ptr::empty(&raw const expectations) {
            let exp = *vector_const_ExpectationBase_ptr::back(&raw mut expectations);
            vector_const_ExpectationBase_ptr::pop_back(&raw mut expectations);
            let mut it = ExpectationSet::begin(&raw const (*exp).immediate_prerequisites_);
            while op_ne___tree_const_iterator_Expectation_9f63_ref(
                it,
                ExpectationSet::end(&raw const (*exp).immediate_prerequisites_),
            ) {
                let next =
                    (*Expectation::expectation_base(__tree_const_iterator_Expectation_9f63::op_arrow(&raw const it)))
                        .get() as *const Self;
                if !Self::IsSatisfied(next) {
                    return false;
                }
                vector_const_ExpectationBase_ptr::push_back(&raw mut expectations, &raw const next);
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
        }
        true
    }

    // Adds unsatisfied pre-requisites of this expectation to 'result'.
    pub unsafe fn FindUnsatisfiedPrerequisites(this: *const Self, result: *mut ExpectationSet) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let mut expectations = rt::room!(vector_const_ExpectationBase_ptr);
        vector_const_ExpectationBase_ptr::ctor(&raw mut expectations, 1, &{ this });
        let _expectations = rt::guard(&raw mut expectations);
        while !vector_const_ExpectationBase_ptr::empty(&raw const expectations) {
            let exp = *vector_const_ExpectationBase_ptr::back(&raw mut expectations);
            vector_const_ExpectationBase_ptr::pop_back(&raw mut expectations);
            let mut it = ExpectationSet::begin(&raw const (*exp).immediate_prerequisites_);
            while op_ne___tree_const_iterator_Expectation_9f63_ref(
                it,
                ExpectationSet::end(&raw const (*exp).immediate_prerequisites_),
            ) {
                let next =
                    (*Expectation::expectation_base(__tree_const_iterator_Expectation_9f63::op_arrow(&raw const it)))
                        .get() as *const Self;
                if Self::IsSatisfied(next) {
                    // If *it is satisfied and has a call count of 0, some of its
                    // pre-requisites may not be satisfied yet.
                    if (*next).call_count_ == 0 {
                        vector_const_ExpectationBase_ptr::push_back(&raw mut expectations, &raw const next);
                    }
                } else {
                    // Now that we know next is unsatisfied, we are not so interested
                    // in whether its pre-requisites are satisfied.  Therefore we
                    // don't iterate into it here.
                    ExpectationSet::op_add_assign(
                        result,
                        __tree_const_iterator_Expectation_9f63::op_deref(&raw const it),
                    );
                }
                __tree_const_iterator_Expectation_9f63::op_inc(&raw mut it);
            }
        }
    }

    // Describes how many times a function call matching this
    // expectation has occurred.
    pub unsafe fn DescribeCallCountTo(this: *const Self, os: *mut ostream) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        // Describes how many times the function is expected to be called.
        op_shl_char_traits_i8_i8_ptr(os, c"         Expected: to be ".as_ptr());
        (*Self::cardinality(this)).DescribeTo(os);
        op_shl_char_traits_i8_i8_ptr(os, c"\n           Actual: ".as_ptr());
        Cardinality::DescribeActualCallCountTo(Self::call_count(this), os);
        // Describes the state of the expectation (e.g. is it satisfied?
        // is it active?).
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c" - ".as_ptr()),
                    if Self::IsOverSaturated(this) {
                        c"over-saturated".as_ptr()
                    } else if Self::IsSaturated(this) {
                        c"saturated".as_ptr()
                    } else if Self::IsSatisfied(this) {
                        c"satisfied".as_ptr()
                    } else {
                        c"unsatisfied".as_ptr()
                    },
                ),
                c" and ".as_ptr(),
            ),
            if Self::is_retired(this) { c"retired".as_ptr() } else { c"active".as_ptr() },
        );
    }

    // Checks the action count (i.e. the number of WillOnce() and
    // WillRepeatedly() clauses) against the cardinality if this hasn't
    // been done before.  Prints a warning if there are too many or too
    // few actions.
    pub unsafe fn CheckActionCountIfNotDone(this: *const Self) {
        let mut should_check: bool = false;
        {
            let mut l = rt::room!(GTestMutexLock);
            GTestMutexLock::ctor(&raw mut l, &raw mut (*(this as *mut Self)).mutex_.base);
            let _l = rt::guard(&raw mut l);
            if !(*(this as *mut Self)).action_count_checked_ {
                (*(this as *mut Self)).action_count_checked_ = true;
                should_check = true;
            }
        }
        if should_check {
            if !(*this).cardinality_specified_ {
                // The cardinality was inferred - no need to check the action
                // count against it.
                return;
            }
            // The cardinality was explicitly specified.
            let action_count = vector_const_void_ptr::size(&raw const (*this).untyped_actions_) as i32;
            let upper_bound: i32 = (*Self::cardinality(this)).ConservativeUpperBound();
            let lower_bound: i32 = (*Self::cardinality(this)).ConservativeLowerBound();
            let mut too_many = false;
            // if there are too few.
            if action_count > upper_bound || (action_count == upper_bound && (*this).repeated_action_specified_) {
                too_many = true;
            } else if 0 < action_count && action_count < lower_bound && !(*this).repeated_action_specified_ {
                too_many = false;
            } else {
                return;
            }
            rt::large!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            Self::DescribeLocationTo(this, (ss as *mut u8).add(16) as *mut ostream);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr((ss as *mut u8).add(16) as *mut ostream, c"Too ".as_ptr()),
                                if too_many { c"many".as_ptr() } else { c"few".as_ptr() },
                            ),
                            c" actions specified in ".as_ptr(),
                        ),
                        Self::source_text(this),
                    ),
                    c"...\n".as_ptr(),
                ),
                c"Expected to be ".as_ptr(),
            );
            (*Self::cardinality(this)).DescribeTo((ss as *mut u8).add(16) as *mut ostream);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                (ss as *mut u8).add(16) as *mut ostream,
                                c", but has ".as_ptr(),
                            ),
                            if too_many { rt::EMPTY.as_ptr() } else { c"only ".as_ptr() },
                        ),
                        action_count,
                    ),
                    c" WillOnce()".as_ptr(),
                ),
                if action_count == 1 { rt::EMPTY.as_ptr() } else { c"s".as_ptr() },
            );
            if (*this).repeated_action_specified_ {
                op_shl_char_traits_i8_i8_ptr(
                    (ss as *mut u8).add(16) as *mut ostream,
                    c" and a WillRepeatedly()".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr((ss as *mut u8).add(16) as *mut ostream, c".".as_ptr());
            {
                rt::temp!(t_1, string);
                stringstream::str__const(t_1.p(), ss);
                Log(kWarning, t_1.live(), -1);
            }
        }
    }

    // Implements the .Times() clause.
    pub unsafe fn UntypedTimes(this: *mut Self, a_cardinality: *const Cardinality) {
        if (*this).last_clause_ as i32 == Self::kTimes as i32 {
            {
                rt::temp!(t_1, string);
                string::ctor_0(
                    t_1.p(),
                    c".Times() cannot appear more than once in an EXPECT_CALL().".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                Self::ExpectSpecProperty(this, false, t_1.live());
            }
        } else {
            {
                rt::temp!(t_2, string);
                Self::ExpectSpecProperty(this, ((*this).last_clause_ as i32) < Self::kTimes as i32, {
                    string::ctor_0(t_2.p(), c".Times() may only appear *before* .InSequence(), .WillOnce(), .WillRepeatedly(), or .RetiresOnSaturation(), not after.".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                });
            }
        }
        (*this).last_clause_ = Self::kTimes;
        Self::SpecifyCardinality(this, a_cardinality);
    }
}

pub static g_gmock_implicit_sequence: rt::Global<ThreadLocal_Sequence_ptr> = rt::Global::zeroed();

pub unsafe fn start_g_gmock_implicit_sequence() {
    *g_gmock_implicit_sequence.p() = ThreadLocal_Sequence_ptr::new();
    rt::at_exit(g_gmock_implicit_sequence.p());
}

// Reports an uninteresting call (whose description is in msg) in the
// manner specified by 'reaction'.
pub unsafe fn ReportUninterestingCall(reaction: CallReaction, msg: *const string) {
    // Include a stack trace only if --gmock_verbose=info is specified.
    let stack_frames_to_skip: i32 =
        if op_eq_i8_char_traits_i8_allocator_i8(FLAGS_gmock_verbose.p(), kInfoVerbosity.p() as *const i8) {
            3
        } else {
            -1
        };
    match reaction {
        kAllow => {
            Log(kInfo, msg, stack_frames_to_skip);
        }
        kWarn => {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), msg, c"\nNOTE: You can safely ignore the above warning unless this call should not happen.  Do not suppress it by adding an EXPECT_CALL() if you don't mean to enforce the call.  See https://github.com/google/googletest/blob/main/docs/gmock_cook_book.md#knowing-when-to-expect-useoncall for details.\n".as_ptr());
            Log(kWarning, t_1.live(), stack_frames_to_skip);
        }
        _ => {
            Expect(false, std::ptr::null::<i8>(), -1, msg);
        }
    }
}

impl UntypedFunctionMockerBase {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const UntypedFunctionMockerBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).mock_obj_ = std::ptr::null::<rt::c_void>();
        (*this).name_ = rt::EMPTY.as_ptr();
        (*this).untyped_on_call_specs_ = vector_const_void_ptr::new();
        (*this).untyped_expectations_ = vector_shared_ptr_ExpectationBase::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const UntypedFunctionMockerBase_VTABLE.0.0.slots as *const rt::Table;
        vector_shared_ptr_ExpectationBase::dtor(&raw mut (*this).untyped_expectations_);
        vector_const_void_ptr::dtor(&raw mut (*this).untyped_on_call_specs_);
    }

    // Sets the mock object this mock method belongs to, and registers
    // this information in the global mock registry.  Will be called
    // whenever an EXPECT_CALL() or ON_CALL() is executed on this mock
    // method.
    pub unsafe fn RegisterOwner(this: *mut Self, mock_obj: *const rt::c_void) {
        {
            let mut l = rt::room!(GTestMutexLock);
            GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
            let _l = rt::guard(&raw mut l);
            (*this).mock_obj_ = mock_obj;
        }
        Mock::Register(mock_obj, this);
    }

    // Sets the mock object this mock method belongs to, and sets the name
    // of the mock function.  Will be called upon each invocation of this
    // mock function.
    pub unsafe fn SetOwnerAndName(this: *mut Self, mock_obj: *const rt::c_void, name: *const i8) {
        // We protect name_ under g_gmock_mutex in case this mock function
        // is called from two threads concurrently.
        let mut l = rt::room!(GTestMutexLock);
        GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
        let _l = rt::guard(&raw mut l);
        (*this).mock_obj_ = mock_obj;
        (*this).name_ = name;
    }

    // Returns the name of the function being mocked.  Must be called
    // after RegisterOwner() or SetOwnerAndName() has been called.
    pub unsafe fn MockObject(this: *const Self) -> *const rt::c_void {
        let mut mock_obj = std::ptr::null::<rt::c_void>();
        {
            // We protect mock_obj_ under g_gmock_mutex in case this mock
            // function is called from two threads concurrently.
            let mut l = rt::room!(GTestMutexLock);
            GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
            let _l = rt::guard(&raw mut l);
            {
                rt::temp!(t_1, string);
                Assert(
                    !(*this).mock_obj_.is_null(),
                    c"../../third_party/googletest/src/googlemock/src/gmock-spec-builders.cc".as_ptr(),
                    343,
                    {
                        string::ctor_0(t_1.p(), c"MockObject() must not be called before RegisterOwner() or SetOwnerAndName() has been called.".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                );
            }
            mock_obj = (*this).mock_obj_;
        }
        mock_obj
    }

    // Returns the name of this mock method.  Must be called after
    // SetOwnerAndName() has been called.
    pub unsafe fn Name(this: *const Self) -> *const i8 {
        let mut name = std::ptr::null::<i8>();
        {
            // We protect name_ under g_gmock_mutex in case this mock
            // function is called from two threads concurrently.
            let mut l = rt::room!(GTestMutexLock);
            GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
            let _l = rt::guard(&raw mut l);
            {
                rt::temp!(t_1, string);
                Assert(
                    !(*this).name_.is_null(),
                    c"../../third_party/googletest/src/googlemock/src/gmock-spec-builders.cc".as_ptr(),
                    360,
                    {
                        string::ctor_0(
                            t_1.p(),
                            c"Name() must not be called before SetOwnerAndName() has been called.".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_1.live()
                    },
                );
            }
            name = (*this).name_;
        }
        name
    }

    // Returns an Expectation object that references and co-owns exp,
    // which must be an expectation on this mock function.
    pub unsafe fn GetHandleOf(ret: *mut Expectation, this: *mut Self, exp: *mut ExpectationBase) {
        // See the definition of untyped_expectations_ for why access to it
        // is unprotected here.
        let mut it = __wrap_iter_7f91::new_shared_ptr_ExpectationBase_ptr_0(vector_shared_ptr_ExpectationBase::begin(
            &raw mut (*this).untyped_expectations_,
        ));
        while !{
            let a_2 = vector_shared_ptr_ExpectationBase::end(&raw mut (*this).untyped_expectations_);
            op_eq_shared_ptr_ExpectationBase_ptr(it, a_2)
        } {
            if (*it.op_arrow()).get() == exp {
                Expectation::ctor_shared_ptr_ExpectationBase_ref(ret, it.op_deref());
                return;
            }
            __wrap_iter_7f91::op_inc(&raw mut it);
        }
        {
            rt::temp!(t_3, string);
            Assert(false, c"../../third_party/googletest/src/googlemock/src/gmock-spec-builders.cc".as_ptr(), 380, {
                string::ctor_0(t_3.p(), c"Cannot find expectation.".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
        }
        Expectation::ctor(ret);
    }

    // Verifies that all expectations on this mock function have been
    // satisfied.  Reports one or more Google Test non-fatal failures
    // and returns false if not.
    pub unsafe fn VerifyAndClearExpectationsLocked(this: *mut Self) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let mut expectations_met: bool = true;
        let mut it = __wrap_iter_7f91::new_shared_ptr_ExpectationBase_ptr_0(vector_shared_ptr_ExpectationBase::begin(
            &raw mut (*this).untyped_expectations_,
        ));
        while !{
            let a_2 = vector_shared_ptr_ExpectationBase::end(&raw mut (*this).untyped_expectations_);
            op_eq_shared_ptr_ExpectationBase_ptr(it, a_2)
        } {
            let untyped_expectation: *mut ExpectationBase = (*it.op_arrow()).get();
            if ExpectationBase::IsOverSaturated(untyped_expectation) {
                // There was an upper-bound violation.  Since the error was
                // already reported when it occurred, there is no need to do
                // anything here.
                expectations_met = false;
            } else if !ExpectationBase::IsSatisfied(untyped_expectation) {
                expectations_met = false;
                rt::large!(ss, stringstream);
                stringstream::ctor(ss);
                let _ss = rt::guard(ss);
                let expectation_name: *const string = ExpectationBase::GetDescription(untyped_expectation);
                op_shl_char_traits_i8_i8_ptr((ss as *mut u8).add(16) as *mut ostream, c"Actual function ".as_ptr());
                if !string::empty(expectation_name) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr((ss as *mut u8).add(16) as *mut ostream, c"\"".as_ptr()),
                            expectation_name,
                        ),
                        c"\" ".as_ptr(),
                    );
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (ss as *mut u8).add(16) as *mut ostream,
                            c"call count doesn't match ".as_ptr(),
                        ),
                        ExpectationBase::source_text(untyped_expectation),
                    ),
                    c"...\n".as_ptr(),
                );
                // No need to show the source file location of the expectation
                // in the description, as the Expect() call that follows already
                // takes care of it.
                ((**(untyped_expectation as *const *const ExpectationBase_vtable)).MaybeDescribeExtraMatcherTo)(
                    untyped_expectation,
                    (ss as *mut u8).add(16) as *mut ostream,
                );
                ExpectationBase::DescribeCallCountTo(untyped_expectation, (ss as *mut u8).add(16) as *mut ostream);
                {
                    rt::temp!(t_3, string);
                    Expect(
                        false,
                        ExpectationBase::file(untyped_expectation),
                        ExpectationBase::line(untyped_expectation),
                        {
                            stringstream::str__const(t_3.p(), ss);
                            t_3.live()
                        },
                    );
                }
            }
            __wrap_iter_7f91::op_inc(&raw mut it);
        }
        // Deleting our expectations may trigger other mock objects to be deleted, for
        // example if an action contains a reference counted smart pointer to that
        // mock object, and that is the last reference. So if we delete our
        // expectations within the context of the global mutex we may deadlock when
        // this method is called again. Instead, make a copy of the set of
        // expectations to delete, clear our set within the mutex, and then clear the
        // copied set outside of it.
        let mut expectations_to_delete = vector_shared_ptr_ExpectationBase::new();
        let _expectations_to_delete = rt::guard(&raw mut expectations_to_delete);
        vector_shared_ptr_ExpectationBase::swap(
            &raw mut (*this).untyped_expectations_,
            &raw mut expectations_to_delete,
        );
        MutexBase::unlock(g_gmock_mutex.p());
        vector_shared_ptr_ExpectationBase::clear(&raw mut expectations_to_delete);
        MutexBase::lock(g_gmock_mutex.p());
        expectations_met
    }
}

pub unsafe fn intToCallReaction(mock_behavior: i32) -> CallReaction {
    if mock_behavior >= kAllow as i32 && mock_behavior <= kFail as i32 {
        return mock_behavior as CallReaction;
    }
    kWarn
}

// The current state of a mock object.  Such information is needed for
// detecting leaked mock objects and explicitly verifying a mock's
// expectations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockObjectState {
    // Where in the source file an ON_CALL or EXPECT_CALL is first
    // invoked on this mock object.
    pub first_used_file: *const i8,
    pub first_used_line: i32,
    pub first_used_test_suite: string,
    pub first_used_test: string,
    pub leakable: bool,
    pub function_mockers: set_UntypedFunctionMockerBase_ptr,
}

impl MockObjectState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        set_UntypedFunctionMockerBase_ptr::dtor(&raw mut (*this).function_mockers);
        string::dtor(&raw mut (*this).first_used_test);
        string::dtor(&raw mut (*this).first_used_test_suite);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).first_used_file = std::ptr::null::<i8>();
        (*this).first_used_line = -1;
        string::ctor(&raw mut (*this).first_used_test_suite);
        string::ctor(&raw mut (*this).first_used_test);
        (*this).leakable = false;
        set_UntypedFunctionMockerBase_ptr::ctor(&raw mut (*this).function_mockers);
    }
}

// A global registry holding the state of all mock objects that are
// alive.  A mock object is added to this registry the first time
// Mock::AllowLeak(), ON_CALL(), or EXPECT_CALL() is called on it.  It
// is removed from the registry in the mock object's destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockObjectRegistry {
    pub states_: map_const_void_ptr_MockObjectState,
}

impl rt::Destroy for MockObjectRegistry {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockObjectRegistry) { MockObjectRegistry::dtor(this) }
}

impl MockObjectRegistry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { map_const_void_ptr_MockObjectState::ctor(&raw mut (*this).states_); }

    // This destructor will be called when a program exits, after all
    // tests in it have been run.  By then, there should be no mock
    // object alive.  Therefore we report any living object as test
    // failure, unless the user explicitly asked us to ignore it.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        'body: {
            if !*FLAGS_gmock_catch_leaked_mocks.p() {
                break 'body;
            }
            let mut l = rt::room!(GTestMutexLock);
            GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
            let _l = rt::guard(&raw mut l);
            let mut leaked_count: i32 = 0;
            let mut it =
                __map_const_iterator_c36e::new(map_const_void_ptr_MockObjectState::begin(&raw mut (*this).states_));
            while op_ne___map_const_iterator_c36e_ref(
                it,
                __map_const_iterator_c36e::new(map_const_void_ptr_MockObjectState::end(&raw mut (*this).states_)),
            ) {
                'next: {
                    if (*__map_const_iterator_c36e::op_arrow(&raw const it)).second.leakable {
                        break 'next;
                    }
                    // FIXME: Print the type of the leaked object.
                    // This can help the user identify the leaked object.
                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"\n".as_ptr());
                    let state: *const MockObjectState =
                        &raw const (*__map_const_iterator_c36e::op_arrow(&raw const it)).second;
                    {
                        rt::temp!(t_1, string);
                        FormatFileLocation(t_1.p(), (*state).first_used_file, (*state).first_used_line);
                        op_shl_i8_char_traits_i8_allocator_i8(cout.p(), t_1.live())
                    };
                    op_shl_char_traits_i8_i8_ptr(cout.p(), c" ERROR: this mock object".as_ptr());
                    if !string::empty(&raw const (*state).first_used_test) {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(cout.p(), c" (used in test ".as_ptr()),
                                        &raw const (*state).first_used_test_suite,
                                    ),
                                    c".".as_ptr(),
                                ),
                                &raw const (*state).first_used_test,
                            ),
                            c")".as_ptr(),
                        );
                    }
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_void_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                cout.p(),
                                c" should be deleted but never is. Its address is @".as_ptr(),
                            ),
                            (*__map_const_iterator_c36e::op_arrow(&raw const it)).first,
                        ),
                        c".".as_ptr(),
                    );
                    leaked_count = leaked_count.wrapping_add(1);
                }
                __map_const_iterator_c36e::op_inc(&raw mut it);
            }
            if leaked_count > 0 {
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(cout.p(), c"\nERROR: ".as_ptr()), leaked_count), c" leaked mock ".as_ptr()), if leaked_count == 1 { c"object".as_ptr() } else { c"objects".as_ptr() }), c" found at program exit. Expectations on a mock object are verified when the object is destructed. Leaking a mock means that its expectations aren't verified, which is usually a test bug. If you really intend to leak a mock, you can suppress this error using testing::Mock::AllowLeak(mock_object), or you may use a fake or stub instead of a mock.\n".as_ptr());
                ostream::flush(cout.p());
                ostream::flush(cerr.p());
                _Exit(1);
            }
        }
        map_const_void_ptr_MockObjectState::dtor(&raw mut (*this).states_);
    }

    #[inline]
    pub unsafe fn states(this: *mut Self) -> *mut map_const_void_ptr_MockObjectState { &raw mut (*this).states_ }
}

// Protected by g_gmock_mutex.
pub static g_mock_object_registry: rt::Global<MockObjectRegistry> = rt::Global::zeroed();

pub unsafe fn start_g_mock_object_registry() {
    MockObjectRegistry::ctor(g_mock_object_registry.p());
    rt::at_exit(g_mock_object_registry.p());
}

// Maps a mock object to the reaction Google Mock should have when an
// uninteresting method is called.  Protected by g_gmock_mutex.
pub unsafe fn UninterestingCallReactionMap() -> *mut unordered_map_usize_CallReaction {
    if UninterestingCallReactionMap_map_guard.begin() {
        *UninterestingCallReactionMap_map.p() = rt::new_at(
            rt::operator_new(size_of::<unordered_map_usize_CallReaction>()) as *mut unordered_map_usize_CallReaction,
            unordered_map_usize_CallReaction::new(),
        );
        UninterestingCallReactionMap_map_guard.end();
    }
    *UninterestingCallReactionMap_map.p()
}

pub static UninterestingCallReactionMap_map: rt::Global<*mut unordered_map_usize_CallReaction> = rt::Global::zeroed();

pub static UninterestingCallReactionMap_map_guard: rt::StaticGuard = rt::StaticGuard::new();

// Sets the reaction Google Mock should have when an uninteresting
// method of the given mock object is called.
pub unsafe fn SetReactionOnUninterestingCalls(mock_obj: usize, reaction: CallReaction) {
    let mut l = rt::room!(GTestMutexLock);
    GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
    let _l = rt::guard(&raw mut l);
    *unordered_map_usize_CallReaction::__Cr_op_index_usize_ref_5b8f3(
        UninterestingCallReactionMap(),
        &raw const mock_obj,
    ) = reaction;
}

impl Mock {
    // Tells Google Mock to allow uninteresting calls on the given mock
    // object.
    pub unsafe fn AllowUninterestingCalls(mock_obj: usize) { SetReactionOnUninterestingCalls(mock_obj, kAllow); }

    // Tells Google Mock to warn the user about uninteresting calls on the
    // given mock object.
    pub unsafe fn WarnUninterestingCalls(mock_obj: usize) { SetReactionOnUninterestingCalls(mock_obj, kWarn); }

    // Tells Google Mock to fail uninteresting calls on the given mock
    // object.
    pub unsafe fn FailUninterestingCalls(mock_obj: usize) { SetReactionOnUninterestingCalls(mock_obj, kFail); }

    // Tells Google Mock the given mock object is being destroyed and its
    // entry in the call-reaction table should be removed.
    pub unsafe fn UnregisterCallReaction(mock_obj: usize) {
        let mut l = rt::room!(GTestMutexLock);
        GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
        let _l = rt::guard(&raw mut l);
        unordered_map_usize_CallReaction::erase(UninterestingCallReactionMap(), &{ mock_obj });
    }

    // Returns the reaction Google Mock will have on uninteresting calls
    // made on the given mock object.
    pub unsafe fn GetReactionOnUninterestingCalls(mock_obj: *const rt::c_void) -> CallReaction {
        let mut l = rt::room!(GTestMutexLock);
        GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
        let _l = rt::guard(&raw mut l);
        if unordered_map_usize_CallReaction::count(UninterestingCallReactionMap(), &(mock_obj as usize)) == 0 {
            intToCallReaction(*FLAGS_gmock_default_mock_behavior.p())
        } else {
            *unordered_map_usize_CallReaction::__Cr_op_index_usize_ref_b5667(
                UninterestingCallReactionMap(),
                &mut (mock_obj as usize),
            )
        }
    }

    // Tells Google Mock to ignore mock_obj when checking for leaked mock
    // objects.
    pub unsafe fn AllowLeak(mock_obj: *const rt::c_void) {
        let mut l = rt::room!(GTestMutexLock);
        GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
        let _l = rt::guard(&raw mut l);
        (*map_const_void_ptr_MockObjectState::op_index(
            MockObjectRegistry::states(g_mock_object_registry.p()),
            &raw const mock_obj,
        ))
        .leakable = true;
    }

    // Verifies and clears all expectations on the given mock object.  If
    // the expectations aren't satisfied, generates one or more Google
    // Test non-fatal failures and returns false.
    pub unsafe fn VerifyAndClearExpectations(mock_obj: *mut rt::c_void) -> bool {
        let mut l = rt::room!(GTestMutexLock);
        GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
        let _l = rt::guard(&raw mut l);
        Self::VerifyAndClearExpectationsLocked(mock_obj)
    }

    // Verifies all expectations on the given mock object and clears its
    // default actions and expectations.  Returns true if and only if the
    // verification was successful.
    pub unsafe fn VerifyAndClear(mock_obj: *mut rt::c_void) -> bool {
        let mut l = rt::room!(GTestMutexLock);
        GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
        let _l = rt::guard(&raw mut l);
        Self::ClearDefaultActionsLocked(mock_obj);
        Self::VerifyAndClearExpectationsLocked(mock_obj)
    }

    // Verifies and clears all expectations on the given mock object.  If
    // the expectations aren't satisfied, generates one or more Google
    // Test non-fatal failures and returns false.
    pub unsafe fn VerifyAndClearExpectationsLocked(mock_obj: *mut rt::c_void) -> bool {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if map_const_void_ptr_MockObjectState::count(
            MockObjectRegistry::states(g_mock_object_registry.p()),
            &raw const mock_obj as *const *const rt::c_void,
        ) == 0
        {
            // No EXPECT_CALL() was set on the given mock object.
            return true;
        }
        // Verifies and clears the expectations on each mock method in the
        // given mock object.
        let mut expectations_met: bool = true;
        let mockers: *mut set_UntypedFunctionMockerBase_ptr = &raw mut (*map_const_void_ptr_MockObjectState::op_index(
            MockObjectRegistry::states(g_mock_object_registry.p()),
            &raw const mock_obj as *const *const rt::c_void,
        ))
        .function_mockers;
        let mut it = set_UntypedFunctionMockerBase_ptr::begin(mockers);
        while op_ne___tree_const_iterator_bcc8_ref(it, set_UntypedFunctionMockerBase_ptr::end(mockers)) {
            if !UntypedFunctionMockerBase::VerifyAndClearExpectationsLocked(*__tree_const_iterator_bcc8::op_deref(
                &raw const it,
            )) {
                expectations_met = false;
            }
            __tree_const_iterator_bcc8::op_inc(&raw mut it);
        }
        // We don't clear the content of mockers, as they may still be
        // needed by ClearDefaultActionsLocked().
        expectations_met
    }

    pub unsafe fn IsNaggy(mock_obj: *mut rt::c_void) -> bool {
        Self::GetReactionOnUninterestingCalls(mock_obj) as i32 == kWarn as i32
    }

    pub unsafe fn IsNice(mock_obj: *mut rt::c_void) -> bool {
        Self::GetReactionOnUninterestingCalls(mock_obj) as i32 == kAllow as i32
    }

    pub unsafe fn IsStrict(mock_obj: *mut rt::c_void) -> bool {
        Self::GetReactionOnUninterestingCalls(mock_obj) as i32 == kFail as i32
    }

    // Registers a mock object and a mock method it owns.
    pub unsafe fn Register(mock_obj: *const rt::c_void, mocker: *mut UntypedFunctionMockerBase) {
        let mut l = rt::room!(GTestMutexLock);
        GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
        let _l = rt::guard(&raw mut l);
        set_UntypedFunctionMockerBase_ptr::insert(
            &raw mut (*map_const_void_ptr_MockObjectState::op_index(
                MockObjectRegistry::states(g_mock_object_registry.p()),
                &raw const mock_obj,
            ))
            .function_mockers,
            &raw const mocker,
        );
    }

    // Tells Google Mock where in the source code mock_obj is used in an
    // ON_CALL or EXPECT_CALL.  In case mock_obj is leaked, this
    // information helps the user identify which object it is.
    pub unsafe fn RegisterUseByOnCallOrExpectCall(mock_obj: *const rt::c_void, file: *const i8, line: i32) {
        let mut l = rt::room!(GTestMutexLock);
        GTestMutexLock::ctor(&raw mut l, g_gmock_mutex.p());
        let _l = rt::guard(&raw mut l);
        let state: *mut MockObjectState = map_const_void_ptr_MockObjectState::op_index(
            MockObjectRegistry::states(g_mock_object_registry.p()),
            &raw const mock_obj,
        );
        if (*state).first_used_file.is_null() {
            (*state).first_used_file = file;
            (*state).first_used_line = line;
            let test_info = UnitTest::current_test_info(UnitTest::GetInstance());
            if !test_info.is_null() {
                string::op_assign_i8_ptr(&raw mut (*state).first_used_test_suite, TestInfo::test_suite_name(test_info));
                string::op_assign_i8_ptr(&raw mut (*state).first_used_test, TestInfo::name(test_info));
            }
        }
    }

    // Unregisters a mock method; removes the owning mock object from the
    // registry when the last mock method associated with it has been
    // unregistered.  This is called only in the destructor of
    // FunctionMockerBase.
    pub unsafe fn UnregisterLocked(mocker: *mut UntypedFunctionMockerBase) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        let mut it = map_const_void_ptr_MockObjectState::begin(MockObjectRegistry::states(g_mock_object_registry.p()));
        while op_ne(it, map_const_void_ptr_MockObjectState::end(MockObjectRegistry::states(g_mock_object_registry.p())))
        {
            let mockers: *mut set_UntypedFunctionMockerBase_ptr =
                &raw mut (*__map_iterator_5143::op_arrow(&raw const it)).second.function_mockers;
            if set_UntypedFunctionMockerBase_ptr::erase(mockers, &raw const mocker) > 0 {
                // mocker was in mockers and has been just removed.
                if set_UntypedFunctionMockerBase_ptr::empty(mockers) {
                    map_const_void_ptr_MockObjectState::erase(
                        MockObjectRegistry::states(g_mock_object_registry.p()),
                        it,
                    );
                }
                return;
            }
            __map_iterator_5143::op_inc(&raw mut it);
        }
    }

    // Clears all ON_CALL()s set on the given mock object.
    pub unsafe fn ClearDefaultActionsLocked(mock_obj: *mut rt::c_void) {
        MutexBase::AssertHeld(g_gmock_mutex.p());
        if map_const_void_ptr_MockObjectState::count(
            MockObjectRegistry::states(g_mock_object_registry.p()),
            &raw const mock_obj as *const *const rt::c_void,
        ) == 0
        {
            // No ON_CALL() was set on the given mock object.
            return;
        }
        // Clears the default actions for each mock method in the given mock
        // object.
        let mockers: *mut set_UntypedFunctionMockerBase_ptr = &raw mut (*map_const_void_ptr_MockObjectState::op_index(
            MockObjectRegistry::states(g_mock_object_registry.p()),
            &raw const mock_obj as *const *const rt::c_void,
        ))
        .function_mockers;
        let mut it = set_UntypedFunctionMockerBase_ptr::begin(mockers);
        while op_ne___tree_const_iterator_bcc8_ref(it, set_UntypedFunctionMockerBase_ptr::end(mockers)) {
            let this_1 = *__tree_const_iterator_bcc8::op_deref(&raw const it);
            ((**(this_1 as *const *const UntypedFunctionMockerBase_vtable)).ClearDefaultActionsLocked)(this_1);
            __tree_const_iterator_bcc8::op_inc(&raw mut it);
        }
    }
}

impl Expectation {
    pub unsafe fn ctor(this: *mut Self) { (*this).expectation_base_ = shared_ptr_ExpectationBase::new(); }

    pub unsafe fn ctor_shared_ptr_ExpectationBase_ref(
        this: *mut Self,
        an_expectation_base: *const shared_ptr_ExpectationBase,
    ) {
        (*this).expectation_base_ =
            shared_ptr_ExpectationBase::new_shared_ptr_ExpectationBase_ref(*an_expectation_base);
    }

    pub unsafe fn dtor(this: *mut Self) { shared_ptr_ExpectationBase::dtor(&raw mut (*this).expectation_base_); }
}

impl Sequence {
    // Adds an expectation to a sequence.
    pub unsafe fn AddExpectation(this: *const Self, expectation: *const Expectation) {
        if Expectation::op_ne((*this).last_expectation_.op_deref(), expectation) {
            if !op_eq_ExpectationBase(
                *Expectation::expectation_base((*this).last_expectation_.op_arrow()),
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ExpectationSet::op_add_assign(
                    &raw mut (*(*Expectation::expectation_base(expectation)).op_arrow()).immediate_prerequisites_,
                    (*this).last_expectation_.op_deref(),
                );
            }
            Expectation::op_assign((*this).last_expectation_.op_deref(), expectation);
        }
    }
}

impl InSequence {
    // Creates the implicit sequence if there isn't one.
    pub unsafe fn ctor(this: *mut Self) {
        if (*ThreadLocal_Sequence_ptr::get(g_gmock_implicit_sequence.p())).is_null() {
            ThreadLocal_Sequence_ptr::set(
                g_gmock_implicit_sequence.p(),
                rt::new_at(rt::operator_new(size_of::<Sequence>()) as *mut Sequence, Sequence::new()),
            );
            (*this).sequence_created_ = true;
        } else {
            (*this).sequence_created_ = false;
        }
    }

    // Deletes the implicit sequence if it was created by the constructor
    // of this object.
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).sequence_created_ {
            let p_1 = *ThreadLocal_Sequence_ptr::get(g_gmock_implicit_sequence.p());
            if !p_1.is_null() {
                Sequence::dtor(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            ThreadLocal_Sequence_ptr::set(g_gmock_implicit_sequence.p(), std::ptr::null_mut::<Sequence>());
        }
    }
}
