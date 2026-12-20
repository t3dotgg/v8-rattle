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

use crate::include::v8_maybe::{Dtor, NewWithZone};
use crate::lib::memory::{NewWith3Values, allocator};
use crate::lib::string::string;
use crate::lib::vector::vector;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BigO {
    ONone,
    O1,
    ON,
    ONSquared,
    ONCubed,
    OLogN,
    ONLogN,
    OAuto,
    OLambda,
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
    pub name: string,
    pub compute: Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>,
    pub unit: StatisticUnit,
}

impl Statistics {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { name: string::new_move(&raw mut (*other).name), compute: (*other).compute, unit: (*other).unit }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).name); }
}

rt::forward!(Statistics as NewWithZone<*mut Statistics, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(Statistics as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl Statistics {
    #[inline]
    pub unsafe fn new(
        name: *const string,
        compute: Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>,
        unit: StatisticUnit,
    ) -> Self {
        Self { name: string::new_copy(name), compute, unit }
    }
}

rt::forward!(Statistics as NewWith3Values<*const string, Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>, StatisticUnit, (), ()>: new(name: *const string, compute: Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>, unit: StatisticUnit) -> Self = Self::new);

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
    pub const fn from_raw(number: u32) -> Self {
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
