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
// From third_party/google_benchmark_chrome/src/include/benchmark/state.h

use std::ptr;
use crate::lib::map::{LazySynthThreeWayComparatorCounterString, UserCounters};
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeCounter, __tree_node_destructor};
use crate::lib::vector::vector;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::ProfilerManager;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Skipped;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::ThreadManager;
use crate::third_party::google_benchmark_chrome::src::src::thread_timer::ThreadTimer;

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct State {
    pub total_iterations: isize,
    pub batch_leftover: isize,
    pub max_iterations: isize,
    pub started: bool,
    pub finished: bool,
    pub skipped: Skipped,
    pub range: vector<isize, allocator<isize>>,
    pub complexity_n: isize,
    pub counters: UserCounters,
    pub name: string,
    pub thread_index: i32,
    pub threads: i32,
    pub timer: *mut ThreadTimer,
    pub manager: *mut ThreadManager,
    pub perf_counters_measurement: *mut PerfCountersMeasurement,
    pub profiler_manager: *mut ProfilerManager,
}

impl State {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).name);
        UserCounters::destroy_3(&raw mut (*this).counters);
        vector::destroy(&raw mut (*this).range);
    }

    /// Only valid while the benchmark loop is running.
    ///
    /// Forced inline so the assertion is compiled with the caller's NDEBUG.
    /// State is exported, and MSVC otherwise calls the copy of this function
    /// inside benchmark.dll, which was built with the library's NDEBUG.
    #[inline(always)]
    pub unsafe fn pause_timing(this: *mut Self) { Self::pause_timing_impl(this); }

    /// Only valid while the benchmark loop is running. Forced inline for the
    /// same reason as pause_timing().
    #[inline(always)]
    pub unsafe fn resume_timing(this: *mut Self) { Self::resume_timing_impl(this); }

    #[inline]
    pub unsafe fn skipped(this: *const Self) -> bool { !matches!((*this).skipped, Skipped::NotSkipped) }

    #[cfg(feature = "cppgc_benchmarks")]
    #[inline(always)]
    pub unsafe fn set_bytes_processed(this: *mut Self, bytes: isize) {
        *UserCounters::index::<
            unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>,
            *mut string,
            LazySynthThreeWayComparatorCounterString,
        >(
            &raw mut (*this).counters,
            &mut rt::scoped(string::with_value(c"bytes_per_second".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = Counter::new(bytes as f64, CounterFlags::IsRate, Counter::IS1024);
    }

    #[inline(always)]
    pub unsafe fn complexity_length_n(this: *const Self) -> isize { (*this).complexity_n }

    #[inline(always)]
    pub unsafe fn iterations(this: *const Self) -> isize {
        if !(*this).started {
            return 0;
        }
        (*this).max_iterations.wrapping_sub((*this).total_iterations).wrapping_add((*this).batch_leftover)
    }
}

impl rt::Destroy for State {
    #[inline(always)]
    unsafe fn destroy(this: *mut State) { State::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateIterator {
    pub cached: isize,
    pub parent: *mut State,
}

impl StateIterator {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { cached: 0, parent: ptr::null_mut() } }

    #[inline(always)]
    pub unsafe fn with_st(st: *mut State) -> Self {
        Self { cached: if State::skipped(st) { 0 } else { (*st).max_iterations }, parent: st }
    }

    #[inline(always)]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).cached = (*this).cached.wrapping_sub(1);
        this
    }

    #[inline(always)]
    pub unsafe fn ne(self, other: *const Self) -> bool {
        if self.cached != 0 {
            return true;
        }
        State::finish_keep_running(self.parent);
        false
    }
}

impl State {
    #[inline(always)]
    pub unsafe fn begin(this: *mut Self) -> StateIterator { StateIterator::with_st(this) }

    #[inline(always)]
    pub unsafe fn end(this: *mut Self) -> StateIterator {
        Self::start_keep_running(this);
        StateIterator::new()
    }
}
