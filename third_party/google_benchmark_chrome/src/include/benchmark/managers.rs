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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryManager_vtable {
    pub destroy: unsafe fn(*mut MemoryManager),
    pub delete: unsafe fn(*mut MemoryManager),
    pub Start: unsafe fn(*mut MemoryManager),
    pub Stop: unsafe fn(*mut MemoryManager, *mut MemoryManager_Result_),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryManager {
    pub vptr: *const rt::Table,
}

impl MemoryManager {
    pub const TombstoneValue: isize = isize::MAX;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryManager_Result_ {
    pub num_allocs: isize,
    pub max_bytes_used: isize,
    pub total_allocated_bytes: isize,
    pub net_heap_growth: isize,
    pub memory_iterations: isize,
}

impl MemoryManager_Result_ {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            num_allocs: 0,
            max_bytes_used: 0,
            total_allocated_bytes: MemoryManager::TombstoneValue,
            net_heap_growth: MemoryManager::TombstoneValue,
            memory_iterations: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerManager_vtable {
    pub destroy: unsafe fn(*mut ProfilerManager),
    pub delete: unsafe fn(*mut ProfilerManager),
    pub AfterSetupStart: unsafe fn(*mut ProfilerManager),
    pub BeforeTeardownStop: unsafe fn(*mut ProfilerManager),
    pub AfterSetupStartWithState: unsafe fn(*mut ProfilerManager, *const State),
    pub BeforeTeardownStopWithState: unsafe fn(*mut ProfilerManager, *const State),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerManager {
    pub vptr: *const rt::Table,
}
