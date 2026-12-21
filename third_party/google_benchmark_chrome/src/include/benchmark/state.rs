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

use crate::lib::map::UserCounters;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::ProfilerManager;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Skipped;
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::ThreadManager;
use crate::third_party::google_benchmark_chrome::src::src::thread_timer::ThreadTimer;
use rt::{Place as _, Ptr, Text as _};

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
    pub timer: Ptr<ThreadTimer>,
    pub manager: Ptr<ThreadManager>,
    pub perf_counters_measurement: Ptr<PerfCountersMeasurement>,
    pub profiler_manager: Ptr<ProfilerManager>,
}

impl State {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.name.destroy();
        self.counters.destroy();
        self.range.destroy();
    }

    /// Only valid while the benchmark loop is running.
    ///
    /// Forced inline so the assertion is compiled with the caller's NDEBUG.
    /// State is exported, and MSVC otherwise calls the copy of this function
    /// inside benchmark.dll, which was built with the library's NDEBUG.
    #[inline(always)]
    pub unsafe fn pause_timing(&self) { self.pause_timing_impl(); }

    /// Only valid while the benchmark loop is running. Forced inline for the
    /// same reason as pause_timing().
    #[inline(always)]
    pub unsafe fn resume_timing(&self) { self.resume_timing_impl(); }

    #[inline]
    pub unsafe fn skipped(&self) -> bool { !matches!(self.skipped, Skipped::NotSkipped) }

    #[cfg(feature = "cppgc_benchmarks")]
    #[inline(always)]
    pub unsafe fn set_bytes_processed(&self, bytes: isize) {
        *self
            .counters
            .index_counter(Ptr::to(
                &mut rt::scoped(string::with_value(c"bytes_per_second".p(), rt::zeroed!(allocator<i8>))).0,
            ))
            .m() = Counter::new(bytes as f64, CounterFlags::IsRate, Counter::IS1024);
    }

    #[inline(always)]
    pub unsafe fn complexity_length_n(&self) -> isize { self.complexity_n }

    #[inline(always)]
    pub unsafe fn iterations(&self) -> isize {
        if !self.started {
            return 0;
        }
        self.max_iterations.wrapping_sub(self.total_iterations).wrapping_add(self.batch_leftover)
    }
}

impl rt::Destroy for State {
    #[inline(always)]
    unsafe fn destroy(this: *mut State) { State::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateIterator {
    pub cached: isize,
    pub parent: Ptr<State>,
}

impl StateIterator {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { cached: 0, parent: Ptr::null() } }

    #[inline(always)]
    pub unsafe fn with_st(st: Ptr<State>) -> Self {
        Self { cached: if st.skipped() { 0 } else { st.max_iterations }, parent: st }
    }

    #[inline(always)]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().cached = self.cached.wrapping_sub(1);
        self.p()
    }

    #[inline(always)]
    pub unsafe fn ne(self, other: Ptr<Self>) -> bool {
        if self.cached != 0 {
            return true;
        }
        self.parent.finish_keep_running();
        false
    }
}

impl State {
    #[inline(always)]
    pub unsafe fn begin(&self) -> StateIterator { StateIterator::with_st(self.p()) }

    #[inline(always)]
    pub unsafe fn end(&self) -> StateIterator {
        self.start_keep_running();
        StateIterator::new()
    }
}
