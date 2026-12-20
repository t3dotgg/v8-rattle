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
    Initialize, MaybeReenterWithoutASLR, PrintDefaultHelp, ReportUnrecognizedArguments, RunSpecifiedBenchmarks,
    Shutdown,
};

pub unsafe fn main_(mut argc: i32, mut argv: *mut *mut i8) -> i32 {
    MaybeReenterWithoutASLR(argc, argv);
    let mut arg0_default: [i8; 10] = const { rt::chars(b"benchmark") };
    let mut args_default = &raw mut arg0_default as *mut i8;
    if argv.is_null() {
        argc = 1;
        argv = &raw mut args_default;
    }
    Initialize(&raw mut argc, argv, Some(PrintDefaultHelp));
    if ReportUnrecognizedArguments(argc, argv) {
        return 1;
    }
    RunSpecifiedBenchmarks();
    Shutdown();
    0
}
