// Copyright 2018 Google Inc. All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/google_benchmark_chrome/src/src/benchmark_main.cc

use crate::third_party::google_benchmark_chrome::src::src::benchmark::{
    initialize, maybe_reenter_without_aslr, print_default_help, report_unrecognized_arguments,
    run_specified_benchmarks, shutdown,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn main_(mut argc: i32, mut argv: Ptr<Ptr<i8>>) -> i32 {
    maybe_reenter_without_aslr(argc, argv);
    let mut arg0_default: [i8; 10] = const { rt::chars(b"benchmark") };
    let mut args_default = arg0_default.p().cast::<i8>();
    if argv.is_null() {
        argc = 1;
        argv = args_default.p();
    }
    initialize(argc.p(), argv, Some(print_default_help));
    if report_unrecognized_arguments(argc, argv) {
        return 1;
    }
    run_specified_benchmarks();
    shutdown();
    0
}
