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

use crate::lib::__vector::vector::vector_f64;
use crate::lib::string::basic_string;

pub type BigO = u32;
pub const oNone: BigO = 0;
pub const o1: BigO = 1;
pub const oN: BigO = 2;
pub const oNSquared: BigO = 3;
pub const oNCubed: BigO = 4;
pub const oLogN: BigO = 5;
pub const oNLogN: BigO = 6;
pub const oAuto: BigO = 7;
pub const oLambda: BigO = 8;

pub type StatisticUnit = u32;
pub const kTime: StatisticUnit = 0;
pub const kPercentage: StatisticUnit = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Statistics {
    pub name_: basic_string<i8>,
    pub compute_: Option<unsafe fn(*const vector_f64) -> f64>,
    pub unit_: StatisticUnit,
}

impl Statistics {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name_, &raw mut (*p1).name_);
        (*this).compute_ = (*p1).compute_;
        (*this).unit_ = (*p1).unit_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name_); }

    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        name: *const basic_string<i8>,
        compute: Option<unsafe fn(*const vector_f64) -> f64>,
        unit: StatisticUnit,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, name);
        (*this).compute_ = compute;
        (*this).unit_ = unit;
    }
}

pub type AggregationReportMode = u32;
pub const ARM_Unspecified: AggregationReportMode = 0;
pub const ARM_Default: AggregationReportMode = 1 << 0;
pub const ARM_FileReportAggregatesOnly: AggregationReportMode = 1 << 1;
pub const ARM_DisplayReportAggregatesOnly: AggregationReportMode = 1 << 2;
pub const ARM_ReportAggregatesOnly: AggregationReportMode =
    ARM_FileReportAggregatesOnly | ARM_DisplayReportAggregatesOnly;

pub type Skipped = u32;
pub const NotSkipped: Skipped = 0;
pub const SkippedWithMessage: Skipped = 1;
pub const SkippedWithError: Skipped = 2;
