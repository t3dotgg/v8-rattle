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

use crate::include::v8_local_handle::Local_Value;
use crate::lib::__atomic::fence::atomic_signal_fence;
use crate::lib::__atomic::memory_order::memory_order_acq_rel;

#[inline(always)]
pub unsafe fn ClobberMemory() { atomic_signal_fence(memory_order_acq_rel); }

#[inline(always)]
pub unsafe fn DoNotOptimize_usize(value: *mut usize) { rt::atomic_signal_fence(5i32); }

#[inline(always)]
pub unsafe fn DoNotOptimize_Local_Value(value: *mut Local_Value) { rt::atomic_signal_fence(5i32); }
