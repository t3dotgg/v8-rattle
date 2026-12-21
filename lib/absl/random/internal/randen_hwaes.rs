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
// From third_party/abseil-cpp/absl/random/internal/randen_hwaes.h

use rt::{Place as _, Ptr, Text as _};

/// RANDen = RANDom generator or beetroots in Swiss High German.
/// 'Strong' (well-distributed, unpredictable, backtracking-resistant) random
/// generator, faster in some benchmarks than std::mt19937_64 and pcg64_c32.
///
/// RandenHwAes implements the basic state manipulation methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandenHwAes {
    pub _empty: u8,
}
