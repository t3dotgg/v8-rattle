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
// From third_party/google_benchmark_chrome/src/include/benchmark/managers.h

use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryManager {
    pub vptr: Ptr<rt::Table>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryManagerResult {
    pub num_allocs: isize,
    pub max_bytes_used: isize,
    pub total_allocated_bytes: isize,
    pub net_heap_growth: isize,
    pub memory_iterations: isize,
}

impl MemoryManagerResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            num_allocs: 0,
            max_bytes_used: 0,
            total_allocated_bytes: MemoryManager::TOMBSTONE_VALUE,
            net_heap_growth: MemoryManager::TOMBSTONE_VALUE,
            memory_iterations: 0,
        }
    }
}

impl MemoryManager {
    pub const TOMBSTONE_VALUE: isize = isize::MAX;

    #[inline(always)]
    pub unsafe fn start(&self) { ((*self.p().cast::<Ptr<MemoryManagerVtable>>()).start)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn stop(&self, result: Ptr<MemoryManagerResult>) {
        ((*self.p().cast::<Ptr<MemoryManagerVtable>>()).stop)(self.p().raw(), result.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryManagerVtable {
    pub destroy: unsafe fn(*mut MemoryManager),
    pub delete: unsafe fn(*mut MemoryManager),
    pub start: unsafe fn(*mut MemoryManager),
    pub stop: unsafe fn(*mut MemoryManager, *mut MemoryManagerResult),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerManager {
    pub vptr: Ptr<rt::Table>,
}

impl ProfilerManager {
    #[inline(always)]
    pub unsafe fn dyn_after_setup_start_with_state(&self, p1: Ptr<State>) {
        ((*self.p().cast::<Ptr<ProfilerManagerVtable>>()).after_setup_start_with_state)(self.p().raw(), p1.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_before_teardown_stop_with_state(&self, p1: Ptr<State>) {
        ((*self.p().cast::<Ptr<ProfilerManagerVtable>>()).before_teardown_stop_with_state)(self.p().raw(), p1.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerManagerVtable {
    pub destroy: unsafe fn(*mut ProfilerManager),
    pub delete: unsafe fn(*mut ProfilerManager),
    pub after_setup_start: unsafe fn(*mut ProfilerManager),
    pub before_teardown_stop: unsafe fn(*mut ProfilerManager),
    pub after_setup_start_with_state: unsafe fn(*mut ProfilerManager, *const State),
    pub before_teardown_stop_with_state: unsafe fn(*mut ProfilerManager, *const State),
}
