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
// From third_party/google_benchmark_chrome/src/include/benchmark/counter.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Counter {
    pub value: f64,
    pub flags: Counter_Flags,
    pub oneK: Counter_OneK,
}

pub type Counter_Flags = i32;
impl Counter {
    pub const kDefaults: Counter_Flags = 0;
    pub const kIsRate: Counter_Flags = 1 << 0;
    pub const kAvgThreads: Counter_Flags = 1 << 1;
    pub const kAvgThreadsRate: Counter_Flags = Counter::kIsRate | Counter::kAvgThreads;
    pub const kIsIterationInvariant: Counter_Flags = 1 << 2;
    pub const kIsIterationInvariantRate: Counter_Flags = Counter::kIsRate | Counter::kIsIterationInvariant;
    pub const kAvgIterations: Counter_Flags = 1 << 3;
    pub const kAvgIterationsRate: Counter_Flags = Counter::kIsRate | Counter::kAvgIterations;
    pub const kStringifyExponent: Counter_Flags = 1 << 4;
    pub const kInvert: Counter_Flags = 1 << 31;
}

pub type Counter_OneK = u32;
impl Counter {
    pub const kIs1000: Counter_OneK = 1000;
    pub const kIs1024: Counter_OneK = 1024;

    #[inline(always)]
    pub unsafe fn new(v: f64, f: Counter_Flags, k: Counter_OneK) -> Self { Self { value: v, flags: f, oneK: k } }

    #[inline(always)]
    pub unsafe fn to_f64_ref_const(this: *const Self) -> *const f64 { &raw const (*this).value }

    #[inline(always)]
    pub unsafe fn to_f64_ref(this: *mut Self) -> *mut f64 { &raw mut (*this).value }
}
