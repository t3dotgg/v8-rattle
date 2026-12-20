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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::Construct;
use crate::imports::{_exit, cerr, cout};
use crate::lib::map;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_ptr};
use crate::lib::map::{MapMockObjectState, __map_const_iterator, __map_iterator, ne};
use crate::lib::memory::{AllocatorUntypedFunctionMockerBase, allocator, eq_x, shared_ptr};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::set::SetUntypedFunctionMockerBase;
use crate::lib::sstream::{basic_ostringstream, basic_stringstream};
use crate::lib::string::{add_str_string, basic_string, eq_str};
use crate::lib::tree::{
    TreeConstIteratorExpectation, TreeConstIteratorUntypedFunctionMockerBase,
    TreeConstIteratorVoidPtrValueTypeMockObjectState, TreeIteratorMockObjectState, TreeNodeMockObjectState,
    __tree_node, ne_tree_const_iterator,
};
use crate::lib::unordered_map::UnorderedMapCallReaction;
use crate::lib::vector::{
    VectorExpectationBasePtrAllocator, VectorExpectationBasePtrAllocator_2, VectorExpectationBaseSharedPtrAllocator,
    VectorVoidPtrAllocator,
};
use crate::src::copies::lib::ostream::endl;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::Cardinality;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    CallReaction, EXPECTATION_BASE_VTABLE, Expectation, ExpectationBase, ExpectationBaseClause, ExpectationBaseVtable,
    ExpectationSet, InSequence, Mock, Sequence, UNTYPED_FUNCTION_MOCKER_BASE_VTABLE, UntypedFunctionMockerBase,
    UntypedFunctionMockerBaseVtable,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    INFO_VERBOSITY, LogSeverity, assert_, expect,
};
use crate::third_party::googletest::src::googlemock::src::gmock::{
    FLAGS_GMOCK_CATCH_LEAKED_MOCKS, FLAGS_GMOCK_DEFAULT_MOCK_BEHAVIOR, FLAGS_GMOCK_VERBOSE,
};
use crate::third_party::googletest::src::googlemock::src::gmock_cardinalities::exactly;
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::log;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestInfo, UnitTest};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    DefaultValueHolderFactory, GTestMutexLock, Mutex, MutexBase, ThreadLocal,
};
use crate::third_party::googletest::src::googletest::src::gtest_port::format_file_location;
use rt::offset_of;

pub static G_GMOCK_MUTEX: rt::Global<MutexBase> = rt::Global::zeroed();

pub unsafe fn log_with_location(severity: LogSeverity, file: *const i8, line: i32, message: *const basic_string<i8>) {
    rt::object!(s = basic_ostringstream::construct());
    {
        rt::temp!(t, basic_string<i8>);
        format_file_location(t.p(), file, line);
        basic_ostream::shl(
            print_string(print_str(print_string(s as *mut basic_ostream, t.live()), c" ".as_ptr()), message),
            Some(endl),
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        basic_ostringstream::str(t.p(), s);
        log(severity, t.live(), 0);
    }
}

impl ExpectationBase {
    /// source_text is the EXPECT_CALL(...) source that created this Expectation.
    /// Constructs an ExpectationBase object.
    pub unsafe fn construct(this: *mut Self, a_file: *const i8, a_line: i32, a_source_text: *const basic_string<i8>) {
        (*this).vptr = &raw const EXPECTATION_BASE_VTABLE.0.0.slots as *const rt::Table;
        (*this).file = a_file;
        (*this).line = a_line;
        <basic_string<i8>>::construct_copy(&raw mut (*this).source_text, a_source_text);
        <basic_string<i8>>::construct(&raw mut (*this).description);
        (*this).cardinality_specified = false;
        (*this).cardinality = exactly(1);
        ExpectationSet::construct(&raw mut (*this).immediate_prerequisites);
        (*this).call_count = 0;
        (*this).retired = false;
        (*this).untyped_actions = VectorVoidPtrAllocator::new();
        (*this).extra_matcher_specified = false;
        (*this).repeated_action_specified = false;
        (*this).retires_on_saturation = false;
        (*this).last_clause = ExpectationBaseClause::None;
        (*this).action_count_checked = false;
        Mutex::construct(&raw mut (*this).mutex);
    }

    /// Destructs an ExpectationBase object.
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const EXPECTATION_BASE_VTABLE.0.0.slots as *const rt::Table;
        Mutex::destroy(&raw mut (*this).mutex);
        VectorVoidPtrAllocator::destroy(&raw mut (*this).untyped_actions);
        ExpectationSet::destroy(&raw mut (*this).immediate_prerequisites);
        Cardinality::destroy(&raw mut (*this).cardinality);
        <basic_string<i8>>::destroy(&raw mut (*this).description);
        <basic_string<i8>>::destroy(&raw mut (*this).source_text);
    }

    /// Explicitly specifies the cardinality of this expectation.  Used
    /// by the subclasses to implement the .times() clause.
    /// Explicitly specifies the cardinality of this expectation.  Used by
    /// the subclasses to implement the .times() clause.
    pub unsafe fn specify_cardinality(this: *mut Self, a_cardinality: *const Cardinality) {
        (*this).cardinality_specified = true;
        Cardinality::assign(&raw mut (*this).cardinality, *a_cardinality);
    }

    // The following group of methods should only be called after the
    // EXPECT_CALL() statement, and only when g_gmock_mutex is held by
    // the current thread.

    /// Retires all pre-requisites of this expectation.
    pub unsafe fn retire_all_pre_requisites(this: *mut Self) {
        if Self::is_retired(this) {
            // We can take this short-cut as we never retire an expectation
            // until we have retired all its pre-requisites.
            return;
        }
        rt::object!(expectations = VectorExpectationBasePtrAllocator_2::construct_with_x(1, &{ this }));
        while !VectorExpectationBasePtrAllocator_2::empty(expectations) {
            let exp = *VectorExpectationBasePtrAllocator_2::back(expectations);
            VectorExpectationBasePtrAllocator_2::pop_back(expectations);
            let mut it = ExpectationSet::begin(&raw const (*exp).immediate_prerequisites);
            while ne_tree_const_iterator::<Expectation, __tree_node<Expectation, Expectation>>(
                it,
                ExpectationSet::end(&raw const (*exp).immediate_prerequisites),
            ) {
                let next = (*Expectation::expectation_base(TreeConstIteratorExpectation::arrow(&raw const it))).get();
                if !Self::is_retired(next) {
                    Self::retire(next);
                    VectorExpectationBasePtrAllocator_2::push_back(expectations, next);
                }
                TreeConstIteratorExpectation::inc(&raw mut it);
            }
        }
    }

    /// Returns true if and only if all pre-requisites of this expectation are
    /// satisfied.
    /// Returns true if and only if all pre-requisites of this expectation
    /// have been satisfied.
    pub unsafe fn all_prerequisites_are_satisfied(this: *const Self) -> bool {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        rt::object!(expectations = VectorExpectationBasePtrAllocator::construct_with_x(1, &{ this }));
        while !VectorExpectationBasePtrAllocator::empty(expectations) {
            let exp = *VectorExpectationBasePtrAllocator::back(expectations);
            VectorExpectationBasePtrAllocator::pop_back(expectations);
            let mut it = ExpectationSet::begin(&raw const (*exp).immediate_prerequisites);
            while ne_tree_const_iterator::<Expectation, __tree_node<Expectation, Expectation>>(
                it,
                ExpectationSet::end(&raw const (*exp).immediate_prerequisites),
            ) {
                let next = (*Expectation::expectation_base(TreeConstIteratorExpectation::arrow(&raw const it))).get()
                    as *const Self;
                if !Self::is_satisfied(next) {
                    return false;
                }
                VectorExpectationBasePtrAllocator::push_back(expectations, next);
                TreeConstIteratorExpectation::inc(&raw mut it);
            }
        }
        true
    }

    /// Adds unsatisfied pre-requisites of this expectation to 'result'.
    pub unsafe fn find_unsatisfied_prerequisites(this: *const Self, result: *mut ExpectationSet) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        rt::object!(expectations = VectorExpectationBasePtrAllocator::construct_with_x(1, &{ this }));
        while !VectorExpectationBasePtrAllocator::empty(expectations) {
            let exp = *VectorExpectationBasePtrAllocator::back(expectations);
            VectorExpectationBasePtrAllocator::pop_back(expectations);
            let mut it = ExpectationSet::begin(&raw const (*exp).immediate_prerequisites);
            while ne_tree_const_iterator::<Expectation, __tree_node<Expectation, Expectation>>(
                it,
                ExpectationSet::end(&raw const (*exp).immediate_prerequisites),
            ) {
                let next = (*Expectation::expectation_base(TreeConstIteratorExpectation::arrow(&raw const it))).get()
                    as *const Self;
                if Self::is_satisfied(next) {
                    // If *it is satisfied and has a call count of 0, some of its
                    // pre-requisites may not be satisfied yet.
                    if (*next).call_count == 0 {
                        VectorExpectationBasePtrAllocator::push_back(expectations, next);
                    }
                } else {
                    // Now that we know next is unsatisfied, we are not so interested
                    // in whether its pre-requisites are satisfied.  Therefore we
                    // don't iterate into it here.
                    ExpectationSet::add_assign(
                        result,
                        TreeConstIteratorExpectation::deref::<Expectation>(&raw const it),
                    );
                }
                TreeConstIteratorExpectation::inc(&raw mut it);
            }
        }
    }

    /// Describes how many times a function call matching this
    /// expectation has occurred.
    pub unsafe fn describe_call_count_to(this: *const Self, os: *mut basic_ostream) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        // Describes how many times the function is expected to be called.
        print_str(os, c"         Expected: to be ".as_ptr());
        (*Self::cardinality(this)).describe_to(os);
        print_str(os, c"\n           Actual: ".as_ptr());
        Cardinality::describe_actual_call_count_to(Self::call_count(this), os);
        // Describes the state of the expectation (e.g. is it satisfied?
        // is it active?).
        print_str(
            print_str(
                print_str(
                    print_str(os, c" - ".as_ptr()),
                    if Self::is_over_saturated(this) {
                        c"over-saturated".as_ptr()
                    } else if Self::is_saturated(this) {
                        c"saturated".as_ptr()
                    } else if Self::is_satisfied(this) {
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

    /// Checks the action count (i.e. the number of will_once() and
    /// will_repeatedly() clauses) against the cardinality if this hasn't
    /// been done before.  Prints a warning if there are too many or too
    /// few actions.
    pub unsafe fn check_action_count_if_not_done(this: *const Self) {
        let mut should_check = false;
        {
            rt::object!(l = GTestMutexLock::construct(&raw mut (*(this as *mut Self)).mutex.base));
            if !(*(this as *mut Self)).action_count_checked {
                (*(this as *mut Self)).action_count_checked = true;
                should_check = true;
            }
        }
        if should_check {
            if !(*this).cardinality_specified {
                // The cardinality was inferred - no need to check the action
                // count against it.
                return;
            }
            // The cardinality was explicitly specified.
            let action_count = VectorVoidPtrAllocator::size(&raw const (*this).untyped_actions) as i32;
            let upper_bound = (*Self::cardinality(this)).conservative_upper_bound();
            let lower_bound = (*Self::cardinality(this)).conservative_lower_bound();
            // if there are too few.
            let too_many: bool =
                if action_count > upper_bound || (action_count == upper_bound && (*this).repeated_action_specified) {
                    true
                } else if 0 < action_count && action_count < lower_bound && !(*this).repeated_action_specified {
                    false
                } else {
                    return;
                }; // True if there are too many actions, or false
            rt::object!(ss = basic_stringstream::construct());
            Self::describe_location_to(
                this,
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            );
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                    c"Too ".as_ptr(),
                                ),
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
            (*Self::cardinality(this))
                .describe_to((ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream);
            print_str(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            print_str(
                                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            if (*this).repeated_action_specified {
                print_str(
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c" and a WillRepeatedly()".as_ptr(),
                );
            }
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c".".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                basic_stringstream::str(t.p(), ss);
                log(LogSeverity::Warning, t.live(), -1);
            } // -1 means "don't print stack trace".
        }
    }

    /// Implements the .times() clause.
    pub unsafe fn untyped_times(this: *mut Self, a_cardinality: *const Cardinality) {
        if matches!((*this).last_clause, ExpectationBaseClause::Times) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c".Times() cannot appear more than once in an EXPECT_CALL().".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::expect_spec_property(this, false, t.live());
            }
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                Self::expect_spec_property(this, ((*this).last_clause as i32) < ExpectationBaseClause::Times as i32, {
                    <basic_string<i8>>::construct_with_s(t.p(), c".Times() may only appear *before* .InSequence(), .WillOnce(), .WillRepeatedly(), or .RetiresOnSaturation(), not after.".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
        }
        (*this).last_clause = ExpectationBaseClause::Times;
        Self::specify_cardinality(this, a_cardinality);
    }
}

pub static G_GMOCK_IMPLICIT_SEQUENCE: rt::Global<ThreadLocal<*mut Sequence>> = rt::Global::zeroed();

pub unsafe fn start_g_gmock_implicit_sequence() {
    *G_GMOCK_IMPLICIT_SEQUENCE.p() = ThreadLocal::<*mut Sequence>::new();
    rt::at_exit!(G_GMOCK_IMPLICIT_SEQUENCE.p());
}

/// Reports an uninteresting call (whose description is in msg) in the
/// manner specified by 'reaction'.
pub unsafe fn report_uninteresting_call(reaction: CallReaction, msg: *const basic_string<i8>) {
    // Include a stack trace only if --gmock_verbose=info is specified.
    let stack_frames_to_skip: i32 =
        if eq_str(FLAGS_GMOCK_VERBOSE.p(), INFO_VERBOSITY.p() as *const i8) { 3 } else { -1 };
    match reaction {
        CallReaction::Allow => {
            log(LogSeverity::Info, msg, stack_frames_to_skip);
        }
        CallReaction::Warn => {
            rt::temp!(t, basic_string<i8>);
            add_str_string(t.p(), msg, c"\nNOTE: You can safely ignore the above warning unless this call should not happen.  Do not suppress it by adding an EXPECT_CALL() if you don't mean to enforce the call.  See https://github.com/google/googletest/blob/main/docs/gmock_cook_book.md#knowing-when-to-expect-useoncall for details.\n".as_ptr());
            log(LogSeverity::Warning, t.live(), stack_frames_to_skip);
        }
        // FAIL
        _ => {
            expect(false, std::ptr::null::<i8>(), -1, msg);
        }
    }
}

impl UntypedFunctionMockerBase {
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const UNTYPED_FUNCTION_MOCKER_BASE_VTABLE.0.0.slots as *const rt::Table;
        (*this).mock_obj = std::ptr::null::<rt::c_void>();
        (*this).name = rt::EMPTY.as_ptr();
        (*this).untyped_on_call_specs = VectorVoidPtrAllocator::new();
        (*this).untyped_expectations = VectorExpectationBaseSharedPtrAllocator::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const UNTYPED_FUNCTION_MOCKER_BASE_VTABLE.0.0.slots as *const rt::Table;
        VectorExpectationBaseSharedPtrAllocator::destroy_2(&raw mut (*this).untyped_expectations);
        VectorVoidPtrAllocator::destroy(&raw mut (*this).untyped_on_call_specs);
    }

    /// Sets the mock object this mock method belongs to, and registers
    /// this information in the global mock registry.  Will be called
    /// whenever an EXPECT_CALL() or ON_CALL() is executed on this mock
    /// method.
    pub unsafe fn register_owner(this: *mut Self, mock_obj: *const rt::c_void) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            (*this).mock_obj = mock_obj;
        }
        Mock::register(mock_obj, this);
    }

    /// Sets the mock object this mock method belongs to, and sets the
    /// name of the mock function.  Will be called upon each invocation
    /// of this mock function.
    /// Sets the mock object this mock method belongs to, and sets the name
    /// of the mock function.  Will be called upon each invocation of this
    /// mock function.
    pub unsafe fn set_owner_and_name(this: *mut Self, mock_obj: *const rt::c_void, name: *const i8) {
        // We protect name under g_gmock_mutex in case this mock function
        // is called from two threads concurrently.
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        (*this).mock_obj = mock_obj;
        (*this).name = name;
    }

    /// Returns the mock object this mock method belongs to.  Must be
    /// called after register_owner() or set_owner_and_name() has been
    /// called.
    /// Returns the name of the function being mocked.  Must be called
    /// after register_owner() or set_owner_and_name() has been called.
    pub unsafe fn mock_object(this: *const Self) -> *const rt::c_void {
        let mock_obj: *const rt::c_void = {
            // We protect mock_obj under g_gmock_mutex in case this mock
            // function is called from two threads concurrently.
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            {
                rt::temp!(t, basic_string<i8>);
                assert_(
                    !(*this).mock_obj.is_null(),
                    c"../../third_party/googletest/src/googlemock/src/gmock-spec-builders.cc".as_ptr(),
                    343,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"MockObject() must not be called before RegisterOwner() or SetOwnerAndName() has been called.".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
            }
            (*this).mock_obj
        };
        mock_obj
    }

    /// Returns the name of this mock method.  Must be called after
    /// set_owner_and_name() has been called.
    pub unsafe fn name(this: *const Self) -> *const i8 {
        let name: *const i8 = {
            // We protect name under g_gmock_mutex in case this mock
            // function is called from two threads concurrently.
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            {
                rt::temp!(t, basic_string<i8>);
                assert_(
                    !(*this).name.is_null(),
                    c"../../third_party/googletest/src/googlemock/src/gmock-spec-builders.cc".as_ptr(),
                    360,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Name() must not be called before SetOwnerAndName() has been called.".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                );
            }
            (*this).name
        };
        name
    }

    /// Returns an Expectation object that references and co-owns exp,
    /// which must be an expectation on this mock function.
    pub unsafe fn get_handle_of(ret: *mut Expectation, this: *mut Self, exp: *mut ExpectationBase) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        let mut it = __wrap_iter::<*const shared_ptr<ExpectationBase>>::from_ptr(
            VectorExpectationBaseSharedPtrAllocator::begin(&raw mut (*this).untyped_expectations),
        );
        while !eq_wrap_iter_ptr::<shared_ptr<ExpectationBase>>(
            it,
            VectorExpectationBaseSharedPtrAllocator::end(&raw mut (*this).untyped_expectations),
        ) {
            if (*it.arrow()).get() == exp {
                Expectation::construct_from_expectation_base(ret, it.deref());
                return;
            }
            __wrap_iter::<*const shared_ptr<ExpectationBase>>::inc(&raw mut it);
        }
        {
            rt::temp!(t, basic_string<i8>);
            assert_(false, c"../../third_party/googletest/src/googlemock/src/gmock-spec-builders.cc".as_ptr(), 380, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Cannot find expectation.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        Expectation::construct(ret);
    }

    /// Verifies that all expectations on this mock function have been
    /// satisfied.  Reports one or more Google Test non-fatal failures
    /// and returns false if not.
    pub unsafe fn verify_and_clear_expectations_locked(this: *mut Self) -> bool {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        let mut expectations_met = true;
        let mut it = __wrap_iter::<*const shared_ptr<ExpectationBase>>::from_ptr(
            VectorExpectationBaseSharedPtrAllocator::begin(&raw mut (*this).untyped_expectations),
        );
        while !eq_wrap_iter_ptr::<shared_ptr<ExpectationBase>>(
            it,
            VectorExpectationBaseSharedPtrAllocator::end(&raw mut (*this).untyped_expectations),
        ) {
            let untyped_expectation = (*it.arrow()).get();
            if ExpectationBase::is_over_saturated(untyped_expectation) {
                // There was an upper-bound violation.  Since the error was
                // already reported when it occurred, there is no need to do
                // anything here.
                expectations_met = false;
            } else if !ExpectationBase::is_satisfied(untyped_expectation) {
                expectations_met = false;
                rt::object!(ss = basic_stringstream::construct());
                let expectation_name = ExpectationBase::get_description(untyped_expectation);
                print_str(
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"Actual function ".as_ptr(),
                );
                if !<basic_string<i8>>::empty(expectation_name) {
                    print_str(
                        print_string(
                            print_str(
                                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                c"\"".as_ptr(),
                            ),
                            expectation_name,
                        ),
                        c"\" ".as_ptr(),
                    );
                }
                print_str(
                    print_str(
                        print_str(
                            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"call count doesn't match ".as_ptr(),
                        ),
                        ExpectationBase::source_text(untyped_expectation),
                    ),
                    c"...\n".as_ptr(),
                );
                // No need to show the source file location of the expectation
                // in the description, as the expect() call that follows already
                // takes care of it.
                ((**(untyped_expectation as *const *const ExpectationBaseVtable)).maybe_describe_extra_matcher_to)(
                    untyped_expectation,
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
                ExpectationBase::describe_call_count_to(
                    untyped_expectation,
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    expect(
                        false,
                        ExpectationBase::file(untyped_expectation),
                        ExpectationBase::line(untyped_expectation),
                        {
                            basic_stringstream::str(t.p(), ss);
                            t.live()
                        },
                    );
                }
            }
            __wrap_iter::<*const shared_ptr<ExpectationBase>>::inc(&raw mut it);
        }
        // Deleting our expectations may trigger other mock objects to be deleted, for
        // example if an action contains a reference counted smart pointer to that
        // mock object, and that is the last reference. So if we delete our
        // expectations within the context of the global mutex we may deadlock when
        // this method is called again. Instead, make a copy of the set of
        // expectations to delete, clear our set within the mutex, and then clear the
        // copied set outside of it.
        rt::scoped!(
            VectorExpectationBaseSharedPtrAllocator,
            expectations_to_delete = VectorExpectationBaseSharedPtrAllocator::new()
        );
        VectorExpectationBaseSharedPtrAllocator::swap(
            &raw mut (*this).untyped_expectations,
            &raw mut expectations_to_delete,
        );
        MutexBase::unlock(G_GMOCK_MUTEX.p());
        VectorExpectationBaseSharedPtrAllocator::clear_2(&raw mut expectations_to_delete);
        MutexBase::lock(G_GMOCK_MUTEX.p());
        expectations_met
    }
}

pub unsafe fn int_to_call_reaction(mock_behavior: i32) -> CallReaction {
    if mock_behavior >= CallReaction::Allow as i32 && mock_behavior <= CallReaction::Fail as i32 {
        return CallReaction::call_reaction(mock_behavior as u32);
    }
    CallReaction::Warn
}

/// The current state of a mock object.  Such information is needed for
/// detecting leaked mock objects and explicitly verifying a mock's
/// expectations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockObjectState {
    /// Where in the source file an ON_CALL or EXPECT_CALL is first
    /// invoked on this mock object.
    pub first_used_file: *const i8,
    pub first_used_line: i32,
    pub first_used_test_suite: basic_string<i8>,
    pub first_used_test: basic_string<i8>,
    /// true if and only if it's OK to leak the object.
    pub leakable: bool,
    /// All registered methods of the object.
    pub function_mockers: SetUntypedFunctionMockerBase,
}

impl MockObjectState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SetUntypedFunctionMockerBase::destroy(&raw mut (*this).function_mockers);
        <basic_string<i8>>::destroy(&raw mut (*this).first_used_test);
        <basic_string<i8>>::destroy(&raw mut (*this).first_used_test_suite);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MockObjectState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MockObjectState::destroy(this) }
}

impl MockObjectState {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).first_used_file = std::ptr::null::<i8>();
        (*this).first_used_line = -1;
        <basic_string<i8>>::construct(&raw mut (*this).first_used_test_suite);
        <basic_string<i8>>::construct(&raw mut (*this).first_used_test);
        (*this).leakable = false;
        SetUntypedFunctionMockerBase::construct(&raw mut (*this).function_mockers);
    }
}

impl Construct for MockObjectState {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { MockObjectState::construct(this) }
}

/// A global registry holding the state of all mock objects that are
/// alive.  A mock object is added to this registry the first time
/// Mock::allow_leak(), ON_CALL(), or EXPECT_CALL() is called on it.  It
/// is removed from the registry in the mock object's destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockObjectRegistry {
    pub states: MapMockObjectState,
}

impl MockObjectRegistry {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { MapMockObjectState::construct(&raw mut (*this).states); }

    /// This destructor will be called when a program exits, after all
    /// tests in it have been run.  By then, there should be no mock
    /// object alive.  Therefore we report any living object as test
    /// failure, unless the user explicitly asked us to ignore it.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        'body: {
            if !*FLAGS_GMOCK_CATCH_LEAKED_MOCKS.p() {
                break 'body;
            }
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            let mut leaked_count: i32 = 0;
            let mut it = __map_const_iterator::<TreeConstIteratorVoidPtrValueTypeMockObjectState>::from___value_type_tree_iterator(MapMockObjectState::begin(&raw mut (*this).states));
            while map::ne_tree_const_iterator::<*const rt::c_void, MockObjectState, TreeNodeMockObjectState>(it, __map_const_iterator::<TreeConstIteratorVoidPtrValueTypeMockObjectState>::from___value_type_tree_iterator(MapMockObjectState::end(&raw mut (*this).states))) {
                'next: {
                    // The user said it's fine to leak this object.
                    if (*__map_const_iterator::<TreeConstIteratorVoidPtrValueTypeMockObjectState>::arrow(&raw const it)).second.leakable {
                        break 'next;
                    }
                    // FIXME: Print the type of the leaked object.
                    // This can help the user identify the leaked object.
                    print_str(cout.p(), c"\n".as_ptr());
                    let state = &raw const (*__map_const_iterator::<TreeConstIteratorVoidPtrValueTypeMockObjectState>::arrow(&raw const it)).second;
                    {
                        rt::temp!(t, basic_string<i8>);
                        format_file_location(t.p(), (*state).first_used_file, (*state).first_used_line);
                        print_string(cout.p(), t.live());
                    }
                    print_str(cout.p(), c" ERROR: this mock object".as_ptr());
                    if !<basic_string<i8>>::empty(&raw const (*state).first_used_test) {
                        print_str(print_string(print_str(print_string(print_str(cout.p(), c" (used in test ".as_ptr()), &raw const (*state).first_used_test_suite), c".".as_ptr()), &raw const (*state).first_used_test), c")".as_ptr());
                    }
                    print_str(basic_ostream::shl_void(print_str(cout.p(), c" should be deleted but never is. Its address is @".as_ptr()), (*__map_const_iterator::<TreeConstIteratorVoidPtrValueTypeMockObjectState>::arrow(&raw const it)).first), c".".as_ptr());
                    leaked_count = leaked_count.wrapping_add(1);
                }
                __map_const_iterator::<TreeConstIteratorVoidPtrValueTypeMockObjectState>::inc(&raw mut it);
            }
            if leaked_count > 0 {
                print_str(print_str(print_str(basic_ostream::shl_i32(print_str(cout.p(), c"\nERROR: ".as_ptr()), leaked_count), c" leaked mock ".as_ptr()), if leaked_count == 1 { c"object".as_ptr() } else { c"objects".as_ptr() }), c" found at program exit. Expectations on a mock object are verified when the object is destructed. Leaking a mock means that its expectations aren't verified, which is usually a test bug. If you really intend to leak a mock, you can suppress this error using testing::Mock::AllowLeak(mock_object), or you may use a fake or stub instead of a mock.\n".as_ptr());
                basic_ostream::flush(cout.p());
                basic_ostream::flush(cerr.p());
                // We cannot call exit() as it is not reentrant and
                // may already have been called.
                _exit(1);
            }
        }
        MapMockObjectState::destroy::<TreeNodeMockObjectState, ()>(&raw mut (*this).states);
    }

    #[inline]
    pub unsafe fn states(this: *mut Self) -> *mut MapMockObjectState { &raw mut (*this).states }
}

impl rt::Destroy for MockObjectRegistry {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockObjectRegistry) { MockObjectRegistry::destroy(this) }
}

/// Protected by g_gmock_mutex.
pub static G_MOCK_OBJECT_REGISTRY: rt::Global<MockObjectRegistry> = rt::Global::zeroed();

pub unsafe fn start_g_mock_object_registry() {
    MockObjectRegistry::construct(G_MOCK_OBJECT_REGISTRY.p());
    rt::at_exit!(G_MOCK_OBJECT_REGISTRY.p());
}

/// Maps a mock object to the reaction Google Mock should have when an
/// uninteresting method is called.  Protected by g_gmock_mutex.
pub unsafe fn uninteresting_call_reaction_map() -> *mut UnorderedMapCallReaction {
    if UNINTERESTING_CALL_REACTION_MAP_MAP_GUARD.begin() {
        *UNINTERESTING_CALL_REACTION_MAP_MAP.p() = rt::new_at(
            rt::operator_new(size_of::<UnorderedMapCallReaction>()) as *mut UnorderedMapCallReaction,
            UnorderedMapCallReaction::new(),
        );
        UNINTERESTING_CALL_REACTION_MAP_MAP_GUARD.end();
    }
    *UNINTERESTING_CALL_REACTION_MAP_MAP.p()
}

pub static UNINTERESTING_CALL_REACTION_MAP_MAP: rt::Global<*mut UnorderedMapCallReaction> = rt::Global::zeroed();

pub static UNINTERESTING_CALL_REACTION_MAP_MAP_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Sets the reaction Google Mock should have when an uninteresting
/// method of the given mock object is called.
pub unsafe fn set_reaction_on_uninteresting_calls(mock_obj: usize, reaction: CallReaction) {
    rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
    *UnorderedMapCallReaction::index(uninteresting_call_reaction_map(), &raw const mock_obj) = reaction;
}

impl Mock {
    /// Tells Google Mock to allow uninteresting calls on the given mock
    /// object.
    pub unsafe fn allow_uninteresting_calls(mock_obj: usize) {
        set_reaction_on_uninteresting_calls(mock_obj, CallReaction::Allow);
    }

    /// Tells Google Mock to warn the user about uninteresting calls on
    /// the given mock object.
    /// Tells Google Mock to warn the user about uninteresting calls on the
    /// given mock object.
    pub unsafe fn warn_uninteresting_calls(mock_obj: usize) {
        set_reaction_on_uninteresting_calls(mock_obj, CallReaction::Warn);
    }

    /// Tells Google Mock to fail uninteresting calls on the given mock
    /// object.
    pub unsafe fn fail_uninteresting_calls(mock_obj: usize) {
        set_reaction_on_uninteresting_calls(mock_obj, CallReaction::Fail);
    }

    /// Tells Google Mock the given mock object is being destroyed and
    /// its entry in the call-reaction table should be removed.
    /// Tells Google Mock the given mock object is being destroyed and its
    /// entry in the call-reaction table should be removed.
    pub unsafe fn unregister_call_reaction(mock_obj: usize) {
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        UnorderedMapCallReaction::erase_k(uninteresting_call_reaction_map(), &{ mock_obj });
    }

    /// Returns the reaction Google Mock will have on uninteresting calls
    /// made on the given mock object.
    pub unsafe fn get_reaction_on_uninteresting_calls(mock_obj: *const rt::c_void) -> CallReaction {
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        if UnorderedMapCallReaction::count(uninteresting_call_reaction_map(), &(mock_obj as usize)) == 0 {
            int_to_call_reaction(*FLAGS_GMOCK_DEFAULT_MOCK_BEHAVIOR.p())
        } else {
            *UnorderedMapCallReaction::index_move(uninteresting_call_reaction_map(), &mut (mock_obj as usize))
        }
    }

    // The following public methods can be called concurrently.

    /// Tells Google Mock to ignore mock_obj when checking for leaked
    /// mock objects.
    /// Tells Google Mock to ignore mock_obj when checking for leaked mock
    /// objects.
    pub unsafe fn allow_leak(mock_obj: *const rt::c_void) {
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        (*MapMockObjectState::index(MockObjectRegistry::states(G_MOCK_OBJECT_REGISTRY.p()), &raw const mock_obj))
            .leakable = true;
    }

    /// Verifies and clears all expectations on the given mock object.
    /// If the expectations aren't satisfied, generates one or more
    /// Google Test non-fatal failures and returns false.
    /// Verifies and clears all expectations on the given mock object.  If
    /// the expectations aren't satisfied, generates one or more Google
    /// Test non-fatal failures and returns false.
    pub unsafe fn verify_and_clear_expectations(mock_obj: *mut rt::c_void) -> bool {
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        Self::verify_and_clear_expectations_locked(mock_obj)
    }

    /// Verifies all expectations on the given mock object and clears its
    /// default actions and expectations.  Returns true if and only if the
    /// verification was successful.
    pub unsafe fn verify_and_clear(mock_obj: *mut rt::c_void) -> bool {
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        Self::clear_default_actions_locked(mock_obj);
        Self::verify_and_clear_expectations_locked(mock_obj)
    }

    /// Verifies that all expectations on the given mock object have been
    /// satisfied.  Reports one or more Google Test non-fatal failures
    /// and returns false if not.
    /// Verifies and clears all expectations on the given mock object.  If
    /// the expectations aren't satisfied, generates one or more Google
    /// Test non-fatal failures and returns false.
    pub unsafe fn verify_and_clear_expectations_locked(mock_obj: *mut rt::c_void) -> bool {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        if MapMockObjectState::count_mock_object_state(
            MockObjectRegistry::states(G_MOCK_OBJECT_REGISTRY.p()),
            &raw const mock_obj as *const *const rt::c_void,
        ) == 0
        {
            // No EXPECT_CALL() was set on the given mock object.
            return true;
        }
        // Verifies and clears the expectations on each mock method in the
        // given mock object.
        let mut expectations_met = true;
        let mockers = &raw mut (*MapMockObjectState::index(
            MockObjectRegistry::states(G_MOCK_OBJECT_REGISTRY.p()),
            &raw const mock_obj as *const *const rt::c_void,
        ))
        .function_mockers;
        let mut it = SetUntypedFunctionMockerBase::begin(mockers);
        while ne_tree_const_iterator::<
            *mut UntypedFunctionMockerBase,
            __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
        >(it, SetUntypedFunctionMockerBase::end(mockers))
        {
            if !UntypedFunctionMockerBase::verify_and_clear_expectations_locked(
                *TreeConstIteratorUntypedFunctionMockerBase::deref::<*mut UntypedFunctionMockerBase>(&raw const it),
            ) {
                expectations_met = false;
            }
            TreeConstIteratorUntypedFunctionMockerBase::inc(&raw mut it);
        }
        // We don't clear the content of mockers, as they may still be
        // needed by clear_default_actions_locked().
        expectations_met
    }

    /// Returns whether the mock was created as a naggy mock (default)
    pub unsafe fn is_naggy(mock_obj: *mut rt::c_void) -> bool {
        matches!(Self::get_reaction_on_uninteresting_calls(mock_obj), CallReaction::Warn)
    }

    /// Returns whether the mock was created as a nice mock
    pub unsafe fn is_nice(mock_obj: *mut rt::c_void) -> bool {
        matches!(Self::get_reaction_on_uninteresting_calls(mock_obj), CallReaction::Allow)
    }

    /// Returns whether the mock was created as a strict mock
    pub unsafe fn is_strict(mock_obj: *mut rt::c_void) -> bool {
        matches!(Self::get_reaction_on_uninteresting_calls(mock_obj), CallReaction::Fail)
    }

    /// Registers a mock object and a mock method it owns.
    pub unsafe fn register(mock_obj: *const rt::c_void, mocker: *mut UntypedFunctionMockerBase) {
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        SetUntypedFunctionMockerBase::insert_2(
            &raw mut (*MapMockObjectState::index(
                MockObjectRegistry::states(G_MOCK_OBJECT_REGISTRY.p()),
                &raw const mock_obj,
            ))
            .function_mockers,
            &raw const mocker,
        );
    }

    /// Tells Google Mock where in the source code mock_obj is used in an
    /// ON_CALL or EXPECT_CALL.  In case mock_obj is leaked, this
    /// information helps the user identify which object it is.
    pub unsafe fn register_use_by_on_call_or_expect_call(mock_obj: *const rt::c_void, file: *const i8, line: i32) {
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let state =
            MapMockObjectState::index(MockObjectRegistry::states(G_MOCK_OBJECT_REGISTRY.p()), &raw const mock_obj);
        if (*state).first_used_file.is_null() {
            (*state).first_used_file = file;
            (*state).first_used_line = line;
            let test_info = UnitTest::current_test_info(UnitTest::get_instance());
            if !test_info.is_null() {
                <basic_string<i8>>::assign_str_2(
                    &raw mut (*state).first_used_test_suite,
                    TestInfo::test_suite_name(test_info),
                );
                <basic_string<i8>>::assign_str_2(&raw mut (*state).first_used_test, TestInfo::name(test_info));
            }
        }
    }

    /// Unregisters a mock method; removes the owning mock object from
    /// the registry when the last mock method associated with it has
    /// been unregistered.  This is called only in the destructor of
    /// FunctionMocker.
    /// Unregisters a mock method; removes the owning mock object from the
    /// registry when the last mock method associated with it has been
    /// unregistered.  This is called only in the destructor of
    /// FunctionMockerBase.
    pub unsafe fn unregister_locked(mocker: *mut UntypedFunctionMockerBase) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        let mut it = MapMockObjectState::begin(MockObjectRegistry::states(G_MOCK_OBJECT_REGISTRY.p()));
        while ne::<*const rt::c_void, MockObjectState, TreeNodeMockObjectState>(
            it,
            MapMockObjectState::end(MockObjectRegistry::states(G_MOCK_OBJECT_REGISTRY.p())),
        ) {
            let mockers =
                &raw mut (*__map_iterator::<TreeIteratorMockObjectState>::arrow(&raw const it)).second.function_mockers;
            if SetUntypedFunctionMockerBase::erase_k::<
                __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
                AllocatorUntypedFunctionMockerBase,
            >(mockers, &raw const mocker)
                > 0
            {
                // mocker was in mockers and has been just removed.
                if SetUntypedFunctionMockerBase::empty(mockers) {
                    MapMockObjectState::erase_tree_iterator_value_type___tree_iterator___map_iterator(
                        MockObjectRegistry::states(G_MOCK_OBJECT_REGISTRY.p()),
                        it,
                    );
                }
                return;
            }
            __map_iterator::<TreeIteratorMockObjectState>::inc(&raw mut it);
        }
    }

    /// Clears all ON_CALL()s set on the given mock object.
    pub unsafe fn clear_default_actions_locked(mock_obj: *mut rt::c_void) {
        MutexBase::assert_held(G_GMOCK_MUTEX.p());
        if MapMockObjectState::count_mock_object_state(
            MockObjectRegistry::states(G_MOCK_OBJECT_REGISTRY.p()),
            &raw const mock_obj as *const *const rt::c_void,
        ) == 0
        {
            // No ON_CALL() was set on the given mock object.
            return;
        }
        // Clears the default actions for each mock method in the given mock
        // object.
        let mockers = &raw mut (*MapMockObjectState::index(
            MockObjectRegistry::states(G_MOCK_OBJECT_REGISTRY.p()),
            &raw const mock_obj as *const *const rt::c_void,
        ))
        .function_mockers;
        let mut it = SetUntypedFunctionMockerBase::begin(mockers);
        while ne_tree_const_iterator::<
            *mut UntypedFunctionMockerBase,
            __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
        >(it, SetUntypedFunctionMockerBase::end(mockers))
        {
            let object =
                *TreeConstIteratorUntypedFunctionMockerBase::deref::<*mut UntypedFunctionMockerBase>(&raw const it);
            ((**(object as *const *const UntypedFunctionMockerBaseVtable)).clear_default_actions_locked)(object);
            TreeConstIteratorUntypedFunctionMockerBase::inc(&raw mut it);
        }
        // We don't clear the content of mockers, as they may still be
        // needed by verify_and_clear_expectations_locked().
    }
}

impl Expectation {
    /// Constructs a null object that doesn't reference any expectation.
    pub unsafe fn construct(this: *mut Self) { (*this).expectation_base = <shared_ptr<ExpectationBase>>::new(); }

    pub unsafe fn construct_from_expectation_base(
        this: *mut Self,
        an_expectation_base: *const shared_ptr<ExpectationBase>,
    ) {
        (*this).expectation_base = <shared_ptr<ExpectationBase>>::new_copy(*an_expectation_base);
    }

    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<ExpectationBase>>::destroy(&raw mut (*this).expectation_base);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Expectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Expectation::destroy(this) }
}

impl Sequence {
    /// Adds an expectation to this sequence.  The caller must ensure
    /// that no other thread is accessing this Sequence object.
    /// Adds an expectation to a sequence.
    pub unsafe fn add_expectation(this: *const Self, expectation: *const Expectation) {
        if Expectation::ne((*this).last_expectation.deref(), expectation) {
            if !eq_x::<ExpectationBase>(
                *Expectation::expectation_base((*this).last_expectation.arrow()),
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                ExpectationSet::add_assign(
                    &raw mut (*(*Expectation::expectation_base(expectation)).arrow()).immediate_prerequisites,
                    (*this).last_expectation.deref(),
                );
            }
            Expectation::assign((*this).last_expectation.deref(), expectation);
        }
    }
}

impl InSequence {
    /// Creates the implicit sequence if there isn't one.
    pub unsafe fn construct(this: *mut Self) {
        if (*ThreadLocal::<*mut Sequence>::get::<DefaultValueHolderFactory<*mut Sequence>>(
            G_GMOCK_IMPLICIT_SEQUENCE.p(),
        ))
        .is_null()
        {
            ThreadLocal::<*mut Sequence>::set::<DefaultValueHolderFactory<*mut Sequence>>(
                G_GMOCK_IMPLICIT_SEQUENCE.p(),
                rt::new_at(rt::operator_new(size_of::<Sequence>()) as *mut Sequence, Sequence::new()),
            );
            (*this).sequence_created = true;
        } else {
            (*this).sequence_created = false;
        }
    }

    /// Deletes the implicit sequence if it was created by the constructor
    /// of this object.
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).sequence_created {
            let p = *ThreadLocal::<*mut Sequence>::get::<DefaultValueHolderFactory<*mut Sequence>>(
                G_GMOCK_IMPLICIT_SEQUENCE.p(),
            );
            if !p.is_null() {
                Sequence::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            ThreadLocal::<*mut Sequence>::set::<DefaultValueHolderFactory<*mut Sequence>>(
                G_GMOCK_IMPLICIT_SEQUENCE.p(),
                std::ptr::null_mut::<Sequence>(),
            );
        }
    }
}
