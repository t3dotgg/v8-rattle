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

use crate::imports::{_exit, cerr, cout};
use crate::lib::map;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_ptr};
use crate::lib::map::{MapConstIteratorMockObjectState, MapMockObjectState, ne};
use crate::lib::memory::{allocator, eq_value_ptrrtcvoid, shared_ptr};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::SetUntypedFunctionMockerBase;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::{add_string_copy, eq_str, string};
use crate::lib::tree::{__tree_node, ne_tree_const_iterator};
use crate::lib::unordered_map::UnorderedMapCallReaction;
use crate::lib::vector::{VectorExpectationBase, vector};
use crate::src::copies::lib::ostream::endl_plain;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::Cardinality;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    CallReaction, EXPECTATION_BASE_VTABLE, Expectation, ExpectationBase, ExpectationBaseClause, ExpectationSet,
    InSequence, Mock, Sequence, UNTYPED_FUNCTION_MOCKER_BASE_VTABLE, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    INFO_VERBOSITY, LogSeverity, assert_, expect,
};
use crate::third_party::googletest::src::googlemock::src::gmock::{
    FLAGS_GMOCK_CATCH_LEAKED_MOCKS, FLAGS_GMOCK_DEFAULT_MOCK_BEHAVIOR, FLAGS_GMOCK_VERBOSE,
};
use crate::third_party::googletest::src::googlemock::src::gmock_cardinalities::exactly;
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::log;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::UnitTest;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    DefaultValueHolderFactory, GTestMutexLock, MutexBase, ThreadLocal,
};
use crate::third_party::googletest::src::googletest::src::gtest_port::format_file_location;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub static G_GMOCK_MUTEX: rt::Global<MutexBase> = rt::Global::zeroed();

pub unsafe fn log_with_location(severity: LogSeverity, file: Ptr<i8>, line: i32, message: Ptr<string>) {
    rt::object!(s = ostringstream::construct());
    {
        rt::object!(string, t = format_file_location(file, line));
        print_string(print_str(print_string(s.cast(), t), c" ".p()), message).shl(Some(endl_plain));
    }
    rt::object!(string, t = s.str());
    log(severity, t, 0);
}

impl ExpectationBase {
    /// source_text is the EXPECT_CALL(...) source that created this Expectation.
    /// Constructs an ExpectationBase object.
    pub unsafe fn construct(&self, a_file: Ptr<i8>, a_line: i32, a_source_text: Ptr<string>) {
        self.m().vptr = Ptr::new(rt::table!(EXPECTATION_BASE_VTABLE));
        self.m().file = a_file;
        self.m().line = a_line;
        self.m().source_text = string::new_copy(a_source_text);
        self.m().description = string::new();
        self.m().cardinality_specified = false;
        self.m().cardinality = exactly(1);
        self.immediate_prerequisites.construct();
        self.m().call_count = 0;
        self.m().retired = false;
        self.m().untyped_actions = vector::<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>::new();
        self.m().extra_matcher_specified = false;
        self.m().repeated_action_specified = false;
        self.m().retires_on_saturation = false;
        self.m().last_clause = ExpectationBaseClause::None;
        self.m().action_count_checked = false;
        self.mutex.construct();
    }

    /// Destructs an ExpectationBase object.
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EXPECTATION_BASE_VTABLE));
        self.mutex.destroy();
        self.untyped_actions.destroy();
        self.immediate_prerequisites.destroy();
        self.cardinality.destroy();
        self.description.destroy();
        self.source_text.destroy();
    }

    /// Explicitly specifies the cardinality of this expectation.  Used
    /// by the subclasses to implement the .times() clause.
    /// Explicitly specifies the cardinality of this expectation.  Used by
    /// the subclasses to implement the .times() clause.
    pub unsafe fn specify_cardinality(&self, a_cardinality: Ptr<Cardinality>) {
        self.m().cardinality_specified = true;
        self.cardinality.assign(*a_cardinality);
    }

    // The following group of methods should only be called after the
    // EXPECT_CALL() statement, and only when g_gmock_mutex is held by
    // the current thread.

    /// Retires all pre-requisites of this expectation.
    pub unsafe fn retire_all_pre_requisites(&self) {
        if self.is_retired() {
            // We can take this short-cut as we never retire an expectation
            // until we have retired all its pre-requisites.
            return;
        }
        rt::scoped!(
            vector<Ptr<Self>, allocator<Ptr<Self>>>,
            expectations = vector::<Ptr<Self>, allocator<Ptr<Self>>>::with_n_and_value_2(1, Ptr::to(&mut { self.p() }))
        );
        while !expectations.empty() {
            let exp = *expectations.back_mut();
            expectations.pop_back();
            let it = exp.immediate_prerequisites.begin();
            while ne_tree_const_iterator(it, exp.immediate_prerequisites.end()) {
                let next = it.expectation_base().get();
                if !next.is_retired() {
                    next.retire();
                    expectations.push_back_copy(next);
                }
                it.inc();
            }
        }
    }

    /// Returns true if and only if all pre-requisites of this expectation are
    /// satisfied.
    /// Returns true if and only if all pre-requisites of this expectation
    /// have been satisfied.
    pub unsafe fn all_prerequisites_are_satisfied(&self) -> bool {
        G_GMOCK_MUTEX.p().assert_held();
        rt::scoped!(
            vector<Ptr<Self>, allocator<Ptr<Self>>>,
            expectations = vector::<Ptr<Self>, allocator<Ptr<Self>>>::with_n_and_value_2(1, Ptr::to(&mut { self.p() }))
        );
        while !expectations.empty() {
            let exp = *expectations.back_mut();
            expectations.pop_back();
            let it = exp.immediate_prerequisites.begin();
            while ne_tree_const_iterator(it, exp.immediate_prerequisites.end()) {
                let next = it.expectation_base().get();
                if !next.is_satisfied() {
                    return false;
                }
                expectations.push_back_copy(next);
                it.inc();
            }
        }
        true
    }

    /// Adds unsatisfied pre-requisites of this expectation to 'result'.
    pub unsafe fn find_unsatisfied_prerequisites(&self, result: Ptr<ExpectationSet>) {
        G_GMOCK_MUTEX.p().assert_held();
        rt::scoped!(
            vector<Ptr<Self>, allocator<Ptr<Self>>>,
            expectations = vector::<Ptr<Self>, allocator<Ptr<Self>>>::with_n_and_value_2(1, Ptr::to(&mut { self.p() }))
        );
        while !expectations.empty() {
            let exp = *expectations.back_mut();
            expectations.pop_back();
            let it = exp.immediate_prerequisites.begin();
            while ne_tree_const_iterator(it, exp.immediate_prerequisites.end()) {
                let next = it.expectation_base().get();
                if next.is_satisfied() {
                    // If *it is satisfied and has a call count of 0, some of its
                    // pre-requisites may not be satisfied yet.
                    if next.call_count == 0 {
                        expectations.push_back_copy(next);
                    }
                } else {
                    // Now that we know next is unsatisfied, we are not so interested
                    // in whether its pre-requisites are satisfied.  Therefore we
                    // don't iterate into it here.
                    result.add_assign(it.deref());
                }
                it.inc();
            }
        }
    }

    /// Describes how many times a function call matching this
    /// expectation has occurred.
    pub unsafe fn describe_call_count_to(&self, os: Ptr<ostream>) {
        G_GMOCK_MUTEX.p().assert_held();
        // Describes how many times the function is expected to be called.
        print_str(os, c"         Expected: to be ".p());
        self.cardinality().describe_to(os);
        print_str(os, c"\n           Actual: ".p());
        Cardinality::describe_actual_call_count_to(self.call_count(), os);
        // Describes the state of the expectation (e.g. is it satisfied?
        // is it active?).
        print_str(
            print_str(
                print_str(
                    print_str(os, c" - ".p()),
                    if self.is_over_saturated() {
                        c"over-saturated".p()
                    } else if self.is_saturated() {
                        c"saturated".p()
                    } else if self.is_satisfied() {
                        c"satisfied".p()
                    } else {
                        c"unsatisfied".p()
                    },
                ),
                c" and ".p(),
            ),
            if self.is_retired() { c"retired".p() } else { c"active".p() },
        );
    }

    /// Checks the action count (i.e. the number of will_once() and
    /// will_repeatedly() clauses) against the cardinality if this hasn't
    /// been done before.  Prints a warning if there are too many or too
    /// few actions.
    pub unsafe fn check_action_count_if_not_done(&self) {
        let mut should_check = false;
        {
            rt::object!(l = GTestMutexLock::construct(self.mutex.base.p()));
            if !self.action_count_checked {
                self.m().action_count_checked = true;
                should_check = true;
            }
        }
        if should_check {
            if !self.cardinality_specified {
                // The cardinality was inferred - no need to check the action
                // count against it.
                return;
            }
            // The cardinality was explicitly specified.
            let action_count = self.untyped_actions.size() as i32;
            let upper_bound = self.cardinality().conservative_upper_bound();
            let lower_bound = self.cardinality().conservative_lower_bound();
            // if there are too few.
            let too_many: bool =
                if action_count > upper_bound || (action_count == upper_bound && self.repeated_action_specified) {
                    true
                } else if 0 < action_count && action_count < lower_bound && !self.repeated_action_specified {
                    false
                } else {
                    return;
                }; // True if there are too many actions, or false
            rt::object!(ss = stringstream::construct());
            self.describe_location_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"Too ".p()),
                                if too_many { c"many".p() } else { c"few".p() },
                            ),
                            c" actions specified in ".p(),
                        ),
                        self.source_text(),
                    ),
                    c"...\n".p(),
                ),
                c"Expected to be ".p(),
            );
            self.cardinality().describe_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
            print_str(
                print_str(
                    print_str(
                        print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", but has ".p()),
                        if too_many { Ptr::new(rt::EMPTY.as_ptr()) } else { c"only ".p() },
                    )
                    .shl_i32(action_count),
                    c" WillOnce()".p(),
                ),
                if action_count == 1 { Ptr::new(rt::EMPTY.as_ptr()) } else { c"s".p() },
            );
            if self.repeated_action_specified {
                print_str(
                    ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    c" and a WillRepeatedly()".p(),
                );
            }
            print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c".".p());
            rt::object!(string, t = ss.str());
            log(LogSeverity::Warning, t, -1);
        }
    }

    /// Implements the .times() clause.
    pub unsafe fn untyped_times(&self, a_cardinality: Ptr<Cardinality>) {
        if matches!(self.last_clause, ExpectationBaseClause::Times) {
            self.expect_spec_property(
                false,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c".Times() cannot appear more than once in an EXPECT_CALL().".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
        } else {
            self.expect_spec_property((self.last_clause as i32) < ExpectationBaseClause::Times as i32, Ptr::to(&mut rt::scoped(string::with_value(c".Times() may only appear *before* .InSequence(), .WillOnce(), .WillRepeatedly(), or .RetiresOnSaturation(), not after.".p(), rt::zeroed!(allocator<i8>))).0));
        }
        self.m().last_clause = ExpectationBaseClause::Times;
        self.specify_cardinality(a_cardinality);
    }
}

pub static G_GMOCK_IMPLICIT_SEQUENCE: rt::Global<ThreadLocal<Ptr<Sequence>>> = rt::Global::zeroed();

pub unsafe fn start_g_gmock_implicit_sequence() {
    *G_GMOCK_IMPLICIT_SEQUENCE.p().m() = ThreadLocal::<Ptr<Sequence>>::new();
    rt::at_exit!(G_GMOCK_IMPLICIT_SEQUENCE.p());
}

/// Reports an uninteresting call (whose description is in msg) in the
/// manner specified by 'reaction'.
pub unsafe fn report_uninteresting_call(reaction: CallReaction, msg: Ptr<string>) {
    // Include a stack trace only if --gmock_verbose=info is specified.
    let stack_frames_to_skip: i32 = if eq_str(FLAGS_GMOCK_VERBOSE.p(), INFO_VERBOSITY.p().cast()) { 3 } else { -1 };
    match reaction {
        CallReaction::Allow => {
            log(LogSeverity::Info, msg, stack_frames_to_skip);
        }
        CallReaction::Warn => {
            rt::object!(string, t = add_string_copy(msg, c"\nNOTE: You can safely ignore the above warning unless this call should not happen.  Do not suppress it by adding an EXPECT_CALL() if you don't mean to enforce the call.  See https://github.com/google/googletest/blob/main/docs/gmock_cook_book.md#knowing-when-to-expect-useoncall for details.\n".p()));
            log(LogSeverity::Warning, t, stack_frames_to_skip);
        }
        // FAIL
        _ => {
            expect(false, Ptr::null(), -1, msg);
        }
    }
}

impl UntypedFunctionMockerBase {
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNTYPED_FUNCTION_MOCKER_BASE_VTABLE));
        self.m().mock_obj = Ptr::null();
        self.m().name = Ptr::new(rt::EMPTY.as_ptr());
        self.m().untyped_on_call_specs = vector::<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>::new();
        self.m().untyped_expectations = VectorExpectationBase::new();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNTYPED_FUNCTION_MOCKER_BASE_VTABLE));
        self.untyped_expectations.destroy_2();
        self.untyped_on_call_specs.destroy();
    }

    /// Sets the mock object this mock method belongs to, and registers
    /// this information in the global mock registry.  Will be called
    /// whenever an EXPECT_CALL() or ON_CALL() is executed on this mock
    /// method.
    pub unsafe fn register_owner(&self, mock_obj: Ptr<rt::c_void>) {
        {
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            self.m().mock_obj = mock_obj;
        }
        Mock::register(mock_obj, self.p());
    }

    /// Sets the mock object this mock method belongs to, and sets the
    /// name of the mock function.  Will be called upon each invocation
    /// of this mock function.
    /// Sets the mock object this mock method belongs to, and sets the name
    /// of the mock function.  Will be called upon each invocation of this
    /// mock function.
    pub unsafe fn set_owner_and_name(&self, mock_obj: Ptr<rt::c_void>, name: Ptr<i8>) {
        // We protect name under g_gmock_mutex in case this mock function
        // is called from two threads concurrently.
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        self.m().mock_obj = mock_obj;
        self.m().name = name;
    }

    /// Returns the mock object this mock method belongs to.  Must be
    /// called after register_owner() or set_owner_and_name() has been
    /// called.
    /// Returns the name of the function being mocked.  Must be called
    /// after register_owner() or set_owner_and_name() has been called.
    pub unsafe fn mock_object(&self) -> Ptr<rt::c_void> {
        let mock_obj: Ptr<rt::c_void> = {
            // We protect mock_obj under g_gmock_mutex in case this mock
            // function is called from two threads concurrently.
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            assert_(
                !self.mock_obj.is_null(),
                c"../../third_party/googletest/src/googlemock/src/gmock-spec-builders.cc".p(),
                343,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"MockObject() must not be called before RegisterOwner() or SetOwnerAndName() has been called."
                            .p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            self.mock_obj
        };
        mock_obj
    }

    /// Returns the name of this mock method.  Must be called after
    /// set_owner_and_name() has been called.
    pub unsafe fn name(&self) -> Ptr<i8> {
        let name: Ptr<i8> = {
            // We protect name under g_gmock_mutex in case this mock
            // function is called from two threads concurrently.
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            assert_(
                !self.name.is_null(),
                c"../../third_party/googletest/src/googlemock/src/gmock-spec-builders.cc".p(),
                360,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Name() must not be called before SetOwnerAndName() has been called.".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            self.name
        };
        name
    }

    /// Returns an Expectation object that references and co-owns exp,
    /// which must be an expectation on this mock function.
    pub unsafe fn get_handle_of(&self, ret: Ptr<Expectation>, exp: Ptr<ExpectationBase>) {
        // See the definition of untyped_expectations for why access to it
        // is unprotected here.
        let it = __wrap_iter::from_ptr(self.untyped_expectations.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_expectations.end_mut()) {
            if it.get() == exp {
                ret.construct_from_expectation_base(it.deref());
                return;
            }
            it.inc();
        }
        assert_(
            false,
            c"../../third_party/googletest/src/googlemock/src/gmock-spec-builders.cc".p(),
            380,
            Ptr::to(&mut rt::scoped(string::with_value(c"Cannot find expectation.".p(), rt::zeroed!(allocator<i8>))).0),
        );
        ret.construct();
    }

    /// Verifies that all expectations on this mock function have been
    /// satisfied.  Reports one or more Google Test non-fatal failures
    /// and returns false if not.
    pub unsafe fn verify_and_clear_expectations_locked(&self) -> bool {
        G_GMOCK_MUTEX.p().assert_held();
        let mut expectations_met = true;
        let it = __wrap_iter::from_ptr(self.untyped_expectations.begin_mut());
        while !eq_wrap_iter_ptr(it, self.untyped_expectations.end_mut()) {
            let untyped_expectation = it.get();
            if untyped_expectation.is_over_saturated() {
                // There was an upper-bound violation.  Since the error was
                // already reported when it occurred, there is no need to do
                // anything here.
                expectations_met = false;
            } else if !untyped_expectation.is_satisfied() {
                expectations_met = false;
                rt::object!(ss = stringstream::construct());
                let expectation_name = untyped_expectation.get_description();
                print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"Actual function ".p());
                if !expectation_name.empty() {
                    print_str(
                        print_string(
                            print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"".p()),
                            expectation_name,
                        ),
                        c"\" ".p(),
                    );
                }
                print_str(
                    print_str(
                        print_str(
                            ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                            c"call count doesn't match ".p(),
                        ),
                        untyped_expectation.source_text(),
                    ),
                    c"...\n".p(),
                );
                // No need to show the source file location of the expectation
                // in the description, as the expect() call that follows already
                // takes care of it.
                untyped_expectation
                    .maybe_describe_extra_matcher_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
                untyped_expectation
                    .describe_call_count_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
                let a = untyped_expectation.file();
                let a_2 = untyped_expectation.line();
                rt::object!(string, t = ss.str());
                expect(false, a, a_2, t);
            }
            it.inc();
        }
        // Deleting our expectations may trigger other mock objects to be deleted, for
        // example if an action contains a reference counted smart pointer to that
        // mock object, and that is the last reference. So if we delete our
        // expectations within the context of the global mutex we may deadlock when
        // this method is called again. Instead, make a copy of the set of
        // expectations to delete, clear our set within the mutex, and then clear the
        // copied set outside of it.
        rt::scoped!(VectorExpectationBase, expectations_to_delete = VectorExpectationBase::new());
        self.untyped_expectations.swap(expectations_to_delete.p());
        G_GMOCK_MUTEX.p().unlock();
        expectations_to_delete.clear_2();
        G_GMOCK_MUTEX.p().lock();
        expectations_met
    }
}

pub unsafe fn int_to_call_reaction(mock_behavior: i32) -> CallReaction {
    if mock_behavior >= CallReaction::Allow as i32 && mock_behavior <= CallReaction::Fail as i32 {
        return CallReaction::from_raw(mock_behavior as u32);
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
    pub first_used_file: Ptr<i8>,
    pub first_used_line: i32,
    pub first_used_test_suite: string,
    pub first_used_test: string,
    /// true if and only if it's OK to leak the object.
    pub leakable: bool,
    /// All registered methods of the object.
    pub function_mockers: SetUntypedFunctionMockerBase,
}

impl MockObjectState {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.function_mockers.destroy();
        self.first_used_test.destroy();
        self.first_used_test_suite.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().first_used_file = Ptr::null();
        self.m().first_used_line = -1;
        self.m().first_used_test_suite = string::new();
        self.m().first_used_test = string::new();
        self.m().leakable = false;
        self.function_mockers.construct();
    }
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
    pub unsafe fn construct(&self) { self.states.construct(); }

    /// This destructor will be called when a program exits, after all
    /// tests in it have been run.  By then, there should be no mock
    /// object alive.  Therefore we report any living object as test
    /// failure, unless the user explicitly asked us to ignore it.
    #[inline]
    pub unsafe fn destroy(&self) {
        'body: {
            if !*FLAGS_GMOCK_CATCH_LEAKED_MOCKS.p() {
                break 'body;
            }
            rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
            let mut leaked_count: i32 = 0;
            let it = MapConstIteratorMockObjectState::from___value_type_tree_iterator(self.states.begin_mut());
            while map::ne_tree_const_iterator(
                it,
                MapConstIteratorMockObjectState::from___value_type_tree_iterator(self.states.end_mut()),
            ) {
                'next: {
                    // The user said it's fine to leak this object.
                    if it.arrow().second.leakable {
                        break 'next;
                    }
                    // FIXME: Print the type of the leaked object.
                    // This can help the user identify the leaked object.
                    print_str(cout.p(), c"\n".p());
                    let state = it.arrow().second.p();
                    {
                        rt::object!(string, t = format_file_location(state.first_used_file, state.first_used_line));
                        print_string(cout.p(), t);
                    }
                    print_str(cout.p(), c" ERROR: this mock object".p());
                    if !state.first_used_test.empty() {
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(cout.p(), c" (used in test ".p()),
                                        state.first_used_test_suite.p(),
                                    ),
                                    c".".p(),
                                ),
                                state.first_used_test.p(),
                            ),
                            c")".p(),
                        );
                    }
                    print_str(
                        print_str(cout.p(), c" should be deleted but never is. Its address is @".p())
                            .shl_void(it.arrow().first),
                        c".".p(),
                    );
                    leaked_count = leaked_count.wrapping_add(1);
                }
                it.inc();
            }
            if leaked_count > 0 {
                print_str(print_str(print_str(print_str(cout.p(), c"\nERROR: ".p()).shl_i32(leaked_count), c" leaked mock ".p()), if leaked_count == 1 { c"object".p() } else { c"objects".p() }), c" found at program exit. Expectations on a mock object are verified when the object is destructed. Leaking a mock means that its expectations aren't verified, which is usually a test bug. If you really intend to leak a mock, you can suppress this error using testing::Mock::AllowLeak(mock_object), or you may use a fake or stub instead of a mock.\n".p());
                cout.p().flush();
                cerr.p().flush();
                // We cannot call exit() as it is not reentrant and
                // may already have been called.
                _exit(1);
            }
        }
        self.states.destroy();
    }

    #[inline]
    pub unsafe fn states(&self) -> Ptr<MapMockObjectState> { self.states.p() }
}

impl rt::Destroy for MockObjectRegistry {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockObjectRegistry) { MockObjectRegistry::destroy(&*this) }
}

/// Protected by g_gmock_mutex.
pub static G_MOCK_OBJECT_REGISTRY: rt::Global<MockObjectRegistry> = rt::Global::zeroed();

pub unsafe fn start_g_mock_object_registry() {
    G_MOCK_OBJECT_REGISTRY.p().construct();
    rt::at_exit!(G_MOCK_OBJECT_REGISTRY.p());
}

/// Maps a mock object to the reaction Google Mock should have when an
/// uninteresting method is called.  Protected by g_gmock_mutex.
pub unsafe fn uninteresting_call_reaction_map() -> Ptr<UnorderedMapCallReaction> {
    if UNINTERESTING_CALL_REACTION_MAP_MAP_GUARD.begin() {
        *UNINTERESTING_CALL_REACTION_MAP_MAP.p().m() = rt::new_at(
            rt::operator_new(size_of::<UnorderedMapCallReaction>()).cast::<UnorderedMapCallReaction>(),
            UnorderedMapCallReaction::new(),
        );
        UNINTERESTING_CALL_REACTION_MAP_MAP_GUARD.end();
    }
    *UNINTERESTING_CALL_REACTION_MAP_MAP.p()
}

pub static UNINTERESTING_CALL_REACTION_MAP_MAP: rt::Global<Ptr<UnorderedMapCallReaction>> = rt::Global::zeroed();

pub static UNINTERESTING_CALL_REACTION_MAP_MAP_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Sets the reaction Google Mock should have when an uninteresting
/// method of the given mock object is called.
pub unsafe fn set_reaction_on_uninteresting_calls(mock_obj: usize, reaction: CallReaction) {
    rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
    *uninteresting_call_reaction_map().index_copy_2(mock_obj.p()).m() = reaction;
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
        uninteresting_call_reaction_map().erase_value(Ptr::to(&mut { mock_obj }));
    }

    /// Returns the reaction Google Mock will have on uninteresting calls
    /// made on the given mock object.
    pub unsafe fn get_reaction_on_uninteresting_calls(mock_obj: Ptr<rt::c_void>) -> CallReaction {
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        if uninteresting_call_reaction_map().count(Ptr::to(&mut (mock_obj.raw() as usize))) == 0 {
            int_to_call_reaction(*FLAGS_GMOCK_DEFAULT_MOCK_BEHAVIOR.p())
        } else {
            *uninteresting_call_reaction_map().index_move_2(Ptr::to(&mut (mock_obj.raw() as usize)))
        }
    }

    // The following public methods can be called concurrently.

    /// Tells Google Mock to ignore mock_obj when checking for leaked
    /// mock objects.
    /// Tells Google Mock to ignore mock_obj when checking for leaked mock
    /// objects.
    pub unsafe fn allow_leak(mock_obj: Ptr<rt::c_void>) {
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        G_MOCK_OBJECT_REGISTRY.p().states().index_copy(mock_obj.p()).m().leakable = true;
    }

    /// Verifies and clears all expectations on the given mock object.
    /// If the expectations aren't satisfied, generates one or more
    /// Google Test non-fatal failures and returns false.
    /// Verifies and clears all expectations on the given mock object.  If
    /// the expectations aren't satisfied, generates one or more Google
    /// Test non-fatal failures and returns false.
    pub unsafe fn verify_and_clear_expectations(mock_obj: Ptr<rt::c_void>) -> bool {
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        Self::verify_and_clear_expectations_locked(mock_obj)
    }

    /// Verifies all expectations on the given mock object and clears its
    /// default actions and expectations.  Returns true if and only if the
    /// verification was successful.
    pub unsafe fn verify_and_clear(mock_obj: Ptr<rt::c_void>) -> bool {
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
    pub unsafe fn verify_and_clear_expectations_locked(mock_obj: Ptr<rt::c_void>) -> bool {
        G_GMOCK_MUTEX.p().assert_held();
        if G_MOCK_OBJECT_REGISTRY.p().states().count_void(mock_obj.p()) == 0 {
            // No EXPECT_CALL() was set on the given mock object.
            return true;
        }
        // Verifies and clears the expectations on each mock method in the
        // given mock object.
        let mut expectations_met = true;
        let mockers = G_MOCK_OBJECT_REGISTRY.p().states().index_copy(mock_obj.p()).function_mockers.p();
        let it = mockers.begin_mut();
        while ne_tree_const_iterator(it, mockers.end_mut()) {
            if !(*it.deref()).verify_and_clear_expectations_locked() {
                expectations_met = false;
            }
            it.inc();
        }
        // We don't clear the content of mockers, as they may still be
        // needed by clear_default_actions_locked().
        expectations_met
    }

    /// Returns whether the mock was created as a naggy mock (default)
    pub unsafe fn is_naggy(mock_obj: Ptr<rt::c_void>) -> bool {
        matches!(Self::get_reaction_on_uninteresting_calls(mock_obj), CallReaction::Warn)
    }

    /// Returns whether the mock was created as a nice mock
    pub unsafe fn is_nice(mock_obj: Ptr<rt::c_void>) -> bool {
        matches!(Self::get_reaction_on_uninteresting_calls(mock_obj), CallReaction::Allow)
    }

    /// Returns whether the mock was created as a strict mock
    pub unsafe fn is_strict(mock_obj: Ptr<rt::c_void>) -> bool {
        matches!(Self::get_reaction_on_uninteresting_calls(mock_obj), CallReaction::Fail)
    }

    /// Registers a mock object and a mock method it owns.
    pub unsafe fn register(mock_obj: Ptr<rt::c_void>, mocker: Ptr<UntypedFunctionMockerBase>) {
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        G_MOCK_OBJECT_REGISTRY.p().states().index_copy(mock_obj.p()).function_mockers.insert_copy_2(mocker.p());
    }

    /// Tells Google Mock where in the source code mock_obj is used in an
    /// ON_CALL or EXPECT_CALL.  In case mock_obj is leaked, this
    /// information helps the user identify which object it is.
    pub unsafe fn register_use_by_on_call_or_expect_call(mock_obj: Ptr<rt::c_void>, file: Ptr<i8>, line: i32) {
        rt::object!(l = GTestMutexLock::construct(G_GMOCK_MUTEX.p()));
        let state = G_MOCK_OBJECT_REGISTRY.p().states().index_copy(mock_obj.p());
        if state.first_used_file.is_null() {
            state.m().first_used_file = file;
            state.m().first_used_line = line;
            let test_info = UnitTest::get_instance().current_test_info();
            if !test_info.is_null() {
                state.first_used_test_suite.assign_str_2(test_info.test_suite_name());
                state.first_used_test.assign_str_2(test_info.name());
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
    pub unsafe fn unregister_locked(mocker: Ptr<UntypedFunctionMockerBase>) {
        G_GMOCK_MUTEX.p().assert_held();
        let it = G_MOCK_OBJECT_REGISTRY.p().states().begin_mut();
        while ne(it, G_MOCK_OBJECT_REGISTRY.p().states().end_mut()) {
            let mockers = it.arrow().second.function_mockers.p();
            if mockers
                .erase_value::<__tree_node<Ptr<UntypedFunctionMockerBase>, Ptr<UntypedFunctionMockerBase>>>(mocker.p())
                > 0
            {
                // mocker was in mockers and has been just removed.
                if mockers.empty() {
                    G_MOCK_OBJECT_REGISTRY.p().states().erase_tree_iterator(it);
                }
                return;
            }
            it.inc();
        }
    }

    /// Clears all ON_CALL()s set on the given mock object.
    pub unsafe fn clear_default_actions_locked(mock_obj: Ptr<rt::c_void>) {
        G_GMOCK_MUTEX.p().assert_held();
        if G_MOCK_OBJECT_REGISTRY.p().states().count_void(mock_obj.p()) == 0 {
            // No ON_CALL() was set on the given mock object.
            return;
        }
        // Clears the default actions for each mock method in the given mock
        // object.
        let mockers = G_MOCK_OBJECT_REGISTRY.p().states().index_copy(mock_obj.p()).function_mockers.p();
        let it = mockers.begin_mut();
        while ne_tree_const_iterator(it, mockers.end_mut()) {
            (*it.deref()).clear_default_actions_locked();
            it.inc();
        }
        // We don't clear the content of mockers, as they may still be
        // needed by verify_and_clear_expectations_locked().
    }
}

impl Expectation {
    /// Constructs a null object that doesn't reference any expectation.
    pub unsafe fn construct(&self) { self.m().expectation_base = <shared_ptr<ExpectationBase>>::new(); }

    pub unsafe fn construct_from_expectation_base(&self, an_expectation_base: Ptr<shared_ptr<ExpectationBase>>) {
        self.m().expectation_base = shared_ptr::new_copy(*an_expectation_base);
    }

    pub unsafe fn destroy(&self) { self.expectation_base.destroy(); }
}

impl Sequence {
    /// Adds an expectation to this sequence.  The caller must ensure
    /// that no other thread is accessing this Sequence object.
    /// Adds an expectation to a sequence.
    pub unsafe fn add_expectation(&self, expectation: Ptr<Expectation>) {
        if (*self.last_expectation.deref()).ne(expectation) {
            if !eq_value_ptrrtcvoid(*self.last_expectation.expectation_base(), Ptr::null()) {
                expectation.expectation_base().immediate_prerequisites.add_assign(self.last_expectation.deref());
            }
            self.last_expectation.deref().assign(expectation);
        }
    }
}

impl InSequence {
    /// Creates the implicit sequence if there isn't one.
    pub unsafe fn construct(&self) {
        if (*G_GMOCK_IMPLICIT_SEQUENCE.p().get::<DefaultValueHolderFactory<Ptr<Sequence>>>()).is_null() {
            G_GMOCK_IMPLICIT_SEQUENCE.p().set::<DefaultValueHolderFactory<Ptr<Sequence>>>(rt::new_at(
                rt::operator_new(size_of::<Sequence>()).cast::<Sequence>(),
                Sequence::new(),
            ));
            self.m().sequence_created = true;
        } else {
            self.m().sequence_created = false;
        }
    }

    /// Deletes the implicit sequence if it was created by the constructor
    /// of this object.
    pub unsafe fn destroy(&self) {
        if self.sequence_created {
            let p = *G_GMOCK_IMPLICIT_SEQUENCE.p().get::<DefaultValueHolderFactory<Ptr<Sequence>>>();
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            G_GMOCK_IMPLICIT_SEQUENCE.p().set::<DefaultValueHolderFactory<Ptr<Sequence>>>(Ptr::null());
        }
    }
}
