// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/run-all-unittests.cc

use crate::lib::string::basic_string;
use crate::third_party::googletest::src::googlemock::src::gmock::InitGoogleMock_i32_ptr_i8_ptr_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::RUN_ALL_TESTS;
use crate::third_party::googletest::src::googletest::src::gtest::FLAGS_gtest_catch_exceptions;
use crate::third_party::googletest::src::googletest::src::gtest_death_test::FLAGS_gtest_death_test_style;

pub unsafe fn main_(mut argc: i32, argv: *mut *mut i8) -> i32 {
    // Don't catch SEH exceptions and continue as the following tests might hang
    // in an broken environment on windows.
    *FLAGS_gtest_catch_exceptions.p() = false;
    // Most unit-tests are multi-threaded, so enable thread-safe death-tests.
    <basic_string<i8>>::op_assign_i8_ptr(FLAGS_gtest_death_test_style.p(), c"threadsafe".as_ptr());
    InitGoogleMock_i32_ptr_i8_ptr_ptr(&raw mut argc, argv);
    RUN_ALL_TESTS()
}
