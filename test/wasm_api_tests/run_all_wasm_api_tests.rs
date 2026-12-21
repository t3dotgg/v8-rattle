// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/run-all-wasm-api-tests.cc

use crate::include::v8_initialization::V8;
use crate::src::base::logging::fatal;
use crate::third_party::googletest::src::googlemock::src::gmock::init_google_mock_with_argc;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::run_all_tests;
use crate::third_party::googletest::src::googletest::src::gtest::FLAGS_GTEST_CATCH_EXCEPTIONS;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn main_(mut argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    // Don't catch SEH exceptions and continue as the following tests might hang
    // in an broken environment on windows.
    *FLAGS_GTEST_CATCH_EXCEPTIONS.p().m() = false;
    init_google_mock_with_argc(argc.p(), argv);
    // TODO(350324877): Investigate enabling sandbox hardware support here.
    V8::set_flags_from_command_line(argc.p(), argv, true);
    V8::initialize_external_startup_data(*argv.add(0));
    let use_default_trap_handler = true;
    if !V8::enable_web_assembly_trap_handler(use_default_trap_handler) {
        fatal!(c"Could not register trap handler");
    }
    run_all_tests()
}
