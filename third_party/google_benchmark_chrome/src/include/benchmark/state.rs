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

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::copies::lib::__vector::vector::vector_isize;
use crate::test_::benchmarks::cpp::copies::lib::map::UserCounters;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::ProfilerManager;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{NotSkipped, Skipped};
use crate::third_party::google_benchmark_chrome::src::src::perf_counters::PerfCountersMeasurement;
use crate::third_party::google_benchmark_chrome::src::src::thread_manager::ThreadManager;
use crate::third_party::google_benchmark_chrome::src::src::thread_timer::ThreadTimer;

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct State {
    pub total_iterations_: isize,
    pub batch_leftover_: isize,
    pub max_iterations: isize,
    pub started_: bool,
    pub finished_: bool,
    pub skipped_: Skipped,
    pub range_: vector_isize,
    pub complexity_n_: isize,
    pub counters: UserCounters,
    pub name_: string,
    pub thread_index_: i32,
    pub threads_: i32,
    pub timer_: *mut ThreadTimer,
    pub manager_: *mut ThreadManager,
    pub perf_counters_measurement_: *mut PerfCountersMeasurement,
    pub profiler_manager_: *mut ProfilerManager,
}

impl rt::Destroy for State {
    #[inline(always)]
    unsafe fn destroy(this: *mut State) { State::dtor(this) }
}

impl State {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).name_);
        UserCounters::dtor(&raw mut (*this).counters);
        vector_isize::dtor(&raw mut (*this).range_);
    }

    // Only valid while the benchmark loop is running.
    //
    // Forced inline so the assertion is compiled with the caller's NDEBUG.
    // State is exported, and MSVC otherwise calls the copy of this function
    // inside benchmark.dll, which was built with the library's NDEBUG.
    #[inline(always)]
    pub unsafe fn PauseTiming(this: *mut Self) { Self::PauseTimingImpl(this); }

    // Only valid while the benchmark loop is running. Forced inline for the
    // same reason as PauseTiming().
    #[inline(always)]
    pub unsafe fn ResumeTiming(this: *mut Self) { Self::ResumeTimingImpl(this); }

    #[inline]
    pub unsafe fn skipped(this: *const Self) -> bool { NotSkipped != (*this).skipped_ }

    #[cfg(feature = "cppgc_benchmarks")]
    #[inline(always)]
    pub unsafe fn SetBytesProcessed(this: *mut Self, bytes: isize) {
        {
            rt::temp!(t_1, string);
            *UserCounters::__Cr_op_index_string_ref_222e3(&raw mut (*this).counters, {
                string::ctor_0(t_1.p(), c"bytes_per_second".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            }) = Counter::new(bytes as f64, Counter::kIsRate, Counter::kIs1024);
        }
    }

    #[inline(always)]
    pub unsafe fn complexity_length_n(this: *const Self) -> isize { (*this).complexity_n_ }

    #[inline(always)]
    pub unsafe fn iterations(this: *const Self) -> isize {
        if !(*this).started_ {
            return 0;
        }
        (*this).max_iterations.wrapping_sub((*this).total_iterations_).wrapping_add((*this).batch_leftover_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct State_StateIterator {
    pub cached_: isize,
    pub parent_: *mut State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct State_StateIterator_Value {
    pub _empty: u8,
}

impl State_StateIterator {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { cached_: 0, parent_: std::ptr::null_mut::<State>() } }

    #[inline(always)]
    pub unsafe fn new_State_ptr(st: *mut State) -> Self {
        Self { cached_: if State::skipped(st) { 0 } else { (*st).max_iterations }, parent_: st }
    }

    #[inline(always)]
    pub unsafe fn op_deref(self) -> State_StateIterator_Value { rt::zeroed!(State_StateIterator_Value) }

    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).cached_ = (*this).cached_.wrapping_sub(1);
        this
    }

    #[inline(always)]
    pub unsafe fn op_ne(self, p1: *const Self) -> bool {
        if self.cached_ != 0 {
            return true;
        }
        State::FinishKeepRunning(self.parent_);
        false
    }
}

impl State {
    #[inline(always)]
    pub unsafe fn begin(this: *mut Self) -> State_StateIterator { State_StateIterator::new_State_ptr(this) }

    #[inline(always)]
    pub unsafe fn end(this: *mut Self) -> State_StateIterator {
        Self::StartKeepRunning(this);
        State_StateIterator::new()
    }
}
