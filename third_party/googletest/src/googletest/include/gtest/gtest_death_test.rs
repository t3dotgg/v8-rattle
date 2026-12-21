// Copyright 2005, Google Inc.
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
// From third_party/googletest/src/googletest/include/gtest/gtest-death-test.h

use rt::{Place as _, Ptr, Text as _};

// Two predicate classes that can be used in {ASSERT,EXPECT}_EXIT*:

/// Tests that an exit code describes a normal exit with a given exit code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitedWithCode {
    pub exit_code: i32,
}

/// Tests that an exit code describes an exit due to termination by a
/// given signal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KilledBySignal {
    pub signum: i32,
}

#[cfg(feature = "unittests")]
macro_rules! expect_death_if_supported {
    ($statement:expr, $regex:expr, $jump:expr, $text:literal, $text_2:literal, $n:literal) => {
        loop {
            if $jump == 0 && crate::third_party::googletest::src::googletest::src::gtest::always_true() {
                let mut gtest_dt = Ptr::<crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest>::null();
                if {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString, t = crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::make_death_test_matcher($regex));
                    !crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest::create($text.p(), t, $text_2.p(), $n, gtest_dt.p())
                } {
                    $jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(crate::lib::memory::unique_ptr::<crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest, crate::lib::memory::default_delete<crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::TestRole::OVERSEE_TEST => {
                            if !gtest_dt.cast::<crate::third_party::googletest::src::googletest::src::gtest_death_test::DeathTestImpl>().passed(crate::third_party::googletest::src::googletest::src::gtest_death_test::exited_unsuccessfully(gtest_dt.cast::<crate::third_party::googletest::src::googletest::src::gtest_death_test::ForkingDeathTest>().wait())) {
                                $jump = 1;
                                continue;
                            }
                        }
                        crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::ReturnSentinel::new(gtest_dt));
                            if crate::third_party::googletest::src::googletest::src::gtest::always_true() {
                                $statement;
                            }
                            gtest_dt.cast::<crate::third_party::googletest::src::googletest::src::gtest_death_test::DeathTestImpl>().abort(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                $jump = 0;
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest::last_message()));
                t_2.assign(t);
            }
            break;
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_death_if_supported;

#[cfg(feature = "unittests")]
macro_rules! assert_death_if_supported {
    ($statement:expr, $regex:expr, $jump:expr, $text:literal, $text_2:literal, $n:literal) => {
        loop {
            if $jump == 0 && crate::third_party::googletest::src::googletest::src::gtest::always_true() {
                let mut gtest_dt = Ptr::<crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest>::null();
                if {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString, t = crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::make_death_test_matcher($regex));
                    !crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest::create($text.p(), t, $text_2.p(), $n, gtest_dt.p())
                } {
                    $jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(crate::lib::memory::unique_ptr::<crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest, crate::lib::memory::default_delete<crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::TestRole::OVERSEE_TEST => {
                            if !gtest_dt.cast::<crate::third_party::googletest::src::googletest::src::gtest_death_test::DeathTestImpl>().passed(crate::third_party::googletest::src::googletest::src::gtest_death_test::exited_unsuccessfully(gtest_dt.cast::<crate::third_party::googletest::src::googletest::src::gtest_death_test::ForkingDeathTest>().wait())) {
                                $jump = 1;
                                continue;
                            }
                        }
                        crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::ReturnSentinel::new(gtest_dt));
                            if crate::third_party::googletest::src::googletest::src::gtest::always_true() {
                                $statement;
                            }
                            gtest_dt.cast::<crate::third_party::googletest::src::googletest::src::gtest_death_test::DeathTestImpl>().abort(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                $jump = 0;
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_2.p(), $n, crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest::last_message()));
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_death_if_supported;

#[cfg(feature = "unittests")]
macro_rules! assert_death_if_supported_2 {
    ($statement:expr, $regex:expr, $jump:expr, $text:literal, $text_2:literal, $n:literal) => {
        loop {
            if $jump == 0 && crate::third_party::googletest::src::googletest::src::gtest::always_true() {
                let mut gtest_dt = Ptr::<crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest>::null();
                if {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString, t = crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::make_death_test_matcher($regex));
                    !crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest::create($text.p(), t, $text_2.p(), $n, gtest_dt.p())
                } {
                    $jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(crate::lib::memory::unique_ptr::<crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest, crate::lib::memory::default_delete<crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::TestRole::OVERSEE_TEST => {
                            if !gtest_dt.cast::<crate::third_party::googletest::src::googletest::src::gtest_death_test::DeathTestImpl>().passed(crate::third_party::googletest::src::googletest::src::gtest_death_test::exited_unsuccessfully(gtest_dt.cast::<crate::third_party::googletest::src::googletest::src::gtest_death_test::ForkingDeathTest>().wait())) {
                                $jump = 2;
                                continue;
                            }
                        }
                        crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::ReturnSentinel::new(gtest_dt));
                            if crate::third_party::googletest::src::googletest::src::gtest::always_true() {
                                $statement;
                            }
                            gtest_dt.cast::<crate::third_party::googletest::src::googletest::src::gtest_death_test::DeathTestImpl>().abort(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                $jump = 0;
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_2.p(), $n, crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest::last_message()));
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_death_if_supported_2;

#[cfg(feature = "unittests")]
macro_rules! assert_death_if_supported_3 {
    ($statement:expr, $regex:expr, $jump:expr, $text:literal, $text_2:literal, $n:literal) => {
        loop {
            if $jump == 0 && crate::third_party::googletest::src::googletest::src::gtest::always_true() {
                let mut gtest_dt = Ptr::<crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest>::null();
                if {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString, t = crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::make_death_test_matcher($regex));
                    !crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest::create($text.p(), t, $text_2.p(), $n, gtest_dt.p())
                } {
                    $jump = 3;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(crate::lib::memory::unique_ptr::<crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest, crate::lib::memory::default_delete<crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::TestRole::OVERSEE_TEST => {
                            if !gtest_dt.cast::<crate::third_party::googletest::src::googletest::src::gtest_death_test::DeathTestImpl>().passed(crate::third_party::googletest::src::googletest::src::gtest_death_test::exited_unsuccessfully(gtest_dt.cast::<crate::third_party::googletest::src::googletest::src::gtest_death_test::ForkingDeathTest>().wait())) {
                                $jump = 3;
                                continue;
                            }
                        }
                        crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::ReturnSentinel::new(gtest_dt));
                            if crate::third_party::googletest::src::googletest::src::gtest::always_true() {
                                $statement;
                            }
                            gtest_dt.cast::<crate::third_party::googletest::src::googletest::src::gtest_death_test::DeathTestImpl>().abort(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                $jump = 0;
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, $text_2.p(), $n, crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::DeathTest::last_message()));
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_death_if_supported_3;
