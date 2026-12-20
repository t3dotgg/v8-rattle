// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/run-all-wasm-api-tests.cc

use crate::include::v8_initialization::V8;
use crate::src::base::logging::V8_Fatal;
use crate::third_party::googletest::src::googlemock::src::gmock::InitGoogleMock_i32_ptr_i8_ptr_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::RUN_ALL_TESTS;
use crate::third_party::googletest::src::googletest::src::gtest::FLAGS_gtest_catch_exceptions;

pub unsafe fn main_(mut argc: i32, argv: *mut *mut i8) -> i32 {
    // Don't catch SEH exceptions and continue as the following tests might hang
    // in an broken environment on windows.
    *FLAGS_gtest_catch_exceptions.p() = false;
    InitGoogleMock_i32_ptr_i8_ptr_ptr(&raw mut argc, argv);
    // TODO(350324877): Investigate enabling sandbox hardware support here.
    V8::SetFlagsFromCommandLine(&raw mut argc, argv, true);
    V8::InitializeExternalStartupData(*argv.add(0));
    let kUseDefaultTrapHandler = true;
    if !V8::EnableWebAssemblyTrapHandler(kUseDefaultTrapHandler) {
        rt::fatal!(V8_Fatal, c"Could not register trap handler");
    }
    RUN_ALL_TESTS()
}
