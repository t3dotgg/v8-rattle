// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/run-all-unittests.cc

use crate::third_party::googletest::src::googlemock::src::gmock::init_google_mock_with_argc;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::run_all_tests;
use crate::third_party::googletest::src::googletest::src::gtest::FLAGS_GTEST_CATCH_EXCEPTIONS;
use crate::third_party::googletest::src::googletest::src::gtest_death_test::FLAGS_GTEST_DEATH_TEST_STYLE;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn main_(mut argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    // Don't catch SEH exceptions and continue as the following tests might hang
    // in an broken environment on windows.
    *FLAGS_GTEST_CATCH_EXCEPTIONS.p().m() = false;
    // Most unit-tests are multi-threaded, so enable thread-safe death-tests.
    FLAGS_GTEST_DEATH_TEST_STYLE.p().assign_str_2(c"threadsafe".p());
    init_google_mock_with_argc(argc.p(), argv);
    run_all_tests()
}
