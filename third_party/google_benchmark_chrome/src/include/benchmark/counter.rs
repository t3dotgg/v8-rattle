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
    pub flags: CounterFlags,
    pub one_k: OneK,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CounterFlags {
    Defaults = 0,
    IsRate = 1 << 0,
    AvgThreads = 1 << 1,
    AvgThreadsRate,
    IsIterationInvariant = 1 << 2,
    IsIterationInvariantRate,
    AvgIterations = 1 << 3,
    AvgIterationsRate,
    StringifyExponent = 1 << 4,
    Invert = 1 << 31,
}

pub type OneK = u32;
impl Counter {
    pub const IS1000: OneK = 1000;
    pub const IS1024: OneK = 1024;

    #[inline(always)]
    pub unsafe fn new(v: f64, f: CounterFlags, k: OneK) -> Self { Self { value: v, flags: f, one_k: k } }

    #[inline(always)]
    pub unsafe fn to_f64(this: *const Self) -> *const f64 { &raw const (*this).value }

    #[inline(always)]
    pub unsafe fn to_f64_ref(this: *mut Self) -> *mut f64 { &raw mut (*this).value }
}
