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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorCacheInfo, VectorF64Allocator};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPUInfo {
    pub num_cpus: i32,
    pub scaling: CPUInfoScaling,
    pub cycles_per_second: f64,
    pub caches: VectorCacheInfo,
    pub load_avg: VectorF64Allocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CacheInfo {
    pub type_: basic_string<i8>,
    pub level_: i32,
    pub size: i32,
    pub num_sharing: i32,
}

impl rt::Destroy for CacheInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut CacheInfo) { CacheInfo::destroy(this) }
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
    pub unsafe fn construct(this: *mut Self) { <basic_string<i8>>::construct(&raw mut (*this).type_); }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).type_, &raw const (*p1).type_);
        (*this).level_ = (*p1).level_;
        (*this).size = (*p1).size;
        (*this).num_sharing = (*p1).num_sharing;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).type_, &raw mut (*p1).type_);
        (*this).level_ = (*p1).level_;
        (*this).size = (*p1).size;
        (*this).num_sharing = (*p1).num_sharing;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).type_); }
}

impl ConstructCopy<*const CacheInfo, 0, (), (), (), (), (), (), (), (), (), (), 0> for CacheInfo {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { CacheInfo::construct_copy(this, p1) }
}

impl ConstructCopy<*mut CacheInfo, 0, (), (), (), (), (), (), (), (), (), (), 0> for CacheInfo {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { CacheInfo::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for CacheInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CacheInfo::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SystemInfo {
    pub name: basic_string<i8>,
    pub aslr_status: SystemInfoASLR,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SystemInfoASLR {
    UNKNOWN,
    ENABLED,
    DISABLED,
}
