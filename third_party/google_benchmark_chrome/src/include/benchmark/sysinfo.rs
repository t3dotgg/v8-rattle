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
// From third_party/google_benchmark_chrome/src/include/benchmark/sysinfo.h

use crate::include::v8_maybe::NewWithZone;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPUInfo {
    pub num_cpus: i32,
    pub scaling: CPUInfoScaling,
    pub cycles_per_second: f64,
    pub caches: vector<CacheInfo, allocator<CacheInfo>>,
    pub load_avg: vector<f64, allocator<f64>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CacheInfo {
    pub type_: string,
    pub level_: i32,
    pub size: i32,
    pub num_sharing: i32,
}

impl rt::Destroy for CacheInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut CacheInfo) { CacheInfo::destroy(&*this) }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CPUInfoScaling {
    UNKNOWN,
    ENABLED,
    DISABLED,
}

impl CacheInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { type_: string::new(), level_: 0, size: 0, num_sharing: 0 } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            type_: string::new_copy(other.type_.p()),
            level_: other.level_,
            size: other.size,
            num_sharing: other.num_sharing,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            type_: string::new_move(other.type_.p()),
            level_: other.level_,
            size: other.size,
            num_sharing: other.num_sharing,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.type_.destroy(); }
}

rt::forward!(CacheInfo as NewWithZone<Ptr<CacheInfo>, false, (), (), (), false>: new(other: Ptr<CacheInfo>) -> Self = Self::new_copy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SystemInfo {
    pub name: string,
    pub aslr_status: SystemInfoASLR,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SystemInfoASLR {
    UNKNOWN,
    ENABLED,
    DISABLED,
}
