// Copyright 2017 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: clock.h
// -----------------------------------------------------------------------------
//
// This header file contains utility functions for working with the system-wide
// realtime clock. For descriptions of the main time abstractions used within
// this header file, consult the time.h header file.
//
// From third_party/abseil-cpp/absl/time/clock.h

use crate::imports::absl_internal_sleep_for;
use crate::lib::absl::time::time::Duration;
use rt::{Place as _, Ptr, Text as _};

/// sleep_for()
///
/// Sleeps for the specified duration, expressed as an `absl::Duration`.
///
/// Notes:
/// * Signal interruptions will not reduce the sleep duration.
/// * Returns immediately when passed a nonpositive duration.
#[inline]
pub unsafe fn sleep_for(duration: Duration) { absl_internal_sleep_for(duration); }
