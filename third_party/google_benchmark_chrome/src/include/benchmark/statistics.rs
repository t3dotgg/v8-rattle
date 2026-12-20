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
// From third_party/google_benchmark_chrome/src/include/benchmark/statistics.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::string::basic_string;
use crate::lib::vector::VectorF64Allocator;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BigO {
    oNone,
    o1,
    oN,
    oNSquared,
    oNCubed,
    oLogN,
    oNLogN,
    oAuto,
    oLambda,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatisticUnit {
    Time,
    Percentage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Statistics {
    pub name: basic_string<i8>,
    pub compute: Option<unsafe fn(*const VectorF64Allocator) -> f64>,
    pub unit: StatisticUnit,
}

impl Statistics {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).compute = (*p1).compute;
        (*this).unit = (*p1).unit;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).name); }
}

impl ConstructCopy<*mut Statistics, 0, (), (), (), (), (), (), (), (), (), (), 0> for Statistics {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { Statistics::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for Statistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Statistics::destroy(this) }
}

impl Statistics {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *const basic_string<i8>,
        compute: Option<unsafe fn(*const VectorF64Allocator) -> f64>,
        unit: StatisticUnit,
    ) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, name);
        (*this).compute = compute;
        (*this).unit = unit;
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AggregationReportMode {
    ARM_Unspecified = 0,
    ARM_Default = 1 << 0,
    ARM_FileReportAggregatesOnly = 1 << 1,
    ARM_DisplayReportAggregatesOnly = 1 << 2,
    ARM_ReportAggregatesOnly = 6,
}

impl AggregationReportMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn aggregation_report_mode(number: u32) -> Self {
        if !matches!(number, 0..=2 | 4 | 6) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Skipped {
    NotSkipped = 0,
    SkippedWithMessage,
    SkippedWithError,
}
