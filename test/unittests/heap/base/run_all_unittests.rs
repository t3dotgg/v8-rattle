// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/run-all-unittests.cc

use crate::lib::string::basic_string;
use crate::third_party::googletest::src::googlemock::src::gmock::init_google_mock_with_argc;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::run_all_tests;
use crate::third_party::googletest::src::googletest::src::gtest::FLAGS_GTEST_CATCH_EXCEPTIONS;
use crate::third_party::googletest::src::googletest::src::gtest_death_test::FLAGS_GTEST_DEATH_TEST_STYLE;

pub unsafe fn main_(mut argc: i32, argv: *mut *mut i8) -> i32 {
    // Don't catch SEH exceptions and continue as the following tests might hang
    // in an broken environment on windows.
    *FLAGS_GTEST_CATCH_EXCEPTIONS.p() = false;
    // Most unit-tests are multi-threaded, so enable thread-safe death-tests.
    <basic_string<i8>>::assign_str_2(FLAGS_GTEST_DEATH_TEST_STYLE.p(), c"threadsafe".as_ptr());
    init_google_mock_with_argc(&raw mut argc, argv);
    run_all_tests()
}
