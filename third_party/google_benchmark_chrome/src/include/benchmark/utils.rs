// Copyright 2015 Google Inc. All rights reserved.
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
// From third_party/google_benchmark_chrome/src/include/benchmark/utils.h

use crate::lib::atomic::{MEMORY_ORDER_ACQ_REL, atomic_signal_fence};
use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn clobber_memory() { atomic_signal_fence(MEMORY_ORDER_ACQ_REL); }

#[inline(always)]
pub unsafe fn do_not_optimize<Tp: Copy>(value: Ptr<Tp>) { rt::atomic_signal_fence(5i32); }
