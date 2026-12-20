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

use crate::lib::__vector::vector::{vector_CacheInfo, vector_f64};
use crate::lib::string::basic_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPUInfo {
    pub num_cpus: i32,
    pub scaling: CPUInfo_Scaling,
    pub cycles_per_second: f64,
    pub caches: vector_CacheInfo,
    pub load_avg: vector_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPUInfo_CacheInfo {
    pub type_: basic_string<i8>,
    pub level_: i32,
    pub size: i32,
    pub num_sharing: i32,
}

impl rt::Destroy for CPUInfo_CacheInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut CPUInfo_CacheInfo) { CPUInfo_CacheInfo::dtor(this) }
}

impl CPUInfo_CacheInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { <basic_string<i8>>::ctor(&raw mut (*this).type_); }

    #[inline]
    pub unsafe fn benchmark_ctor_CacheInfo_ref_13c62(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).type_, &raw const (*p1).type_);
        (*this).level_ = (*p1).level_;
        (*this).size = (*p1).size;
        (*this).num_sharing = (*p1).num_sharing;
    }

    #[inline]
    pub unsafe fn benchmark_ctor_CacheInfo_ref_deb8e(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).type_, &raw mut (*p1).type_);
        (*this).level_ = (*p1).level_;
        (*this).size = (*p1).size;
        (*this).num_sharing = (*p1).num_sharing;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).type_); }
}

pub type CPUInfo_Scaling = u32;
impl CPUInfo {
    pub const UNKNOWN: CPUInfo_Scaling = 0;
    pub const ENABLED: CPUInfo_Scaling = 1;
    pub const DISABLED: CPUInfo_Scaling = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SystemInfo {
    pub name: basic_string<i8>,
    pub ASLRStatus: SystemInfo_ASLR,
}

pub type SystemInfo_ASLR = i32;
pub mod system_info_aslr {
    pub const UNKNOWN: i32 = 0;
    pub const ENABLED: i32 = 1;
    pub const DISABLED: i32 = 2;
}
