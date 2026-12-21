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
// From third_party/abseil-cpp/absl/random/internal/fastmath.h

use crate::imports::log_with_f64;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn stirling_log_factorial(n: f64) -> f64 {
    // Using Stirling's approximation.
    let log2_pi: f64 = 1.83787706640934548356;
    let logn = log_with_f64(n);
    let ninv: f64 = 1.0 / n;
    n * logn - n + 0.5 * (log2_pi + logn) + 1.0 / 12.0 * ninv - 1.0 / 360.0 * ninv * ninv * ninv
}
