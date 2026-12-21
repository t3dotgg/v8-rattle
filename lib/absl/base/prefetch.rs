// Copyright 2023 The Abseil Authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: prefetch.h
// -----------------------------------------------------------------------------
//
// This header file defines prefetch functions to prefetch memory contents
// into the first level cache (L1) for the current CPU. The prefetch logic
// offered in this header is limited to prefetching first level cachelines
// only, and is aimed at relatively 'simple' prefetching logic.
//
// From third_party/abseil-cpp/absl/base/prefetch.h

use rt::{Place as _, Ptr, Text as _};

/// Moves data into the L1 cache before it is read, or "prefetches" it.
///
/// The value of `addr` is the address of the memory to prefetch. If
/// the target and compiler support it, data prefetch instructions are
/// generated. If the prefetch is done some time before the memory is
/// read, it may be in the cache by the time the read occurs.
///
/// This method prefetches data with the highest degree of temporal locality;
/// data is prefetched where possible into all levels of the cache.
///
/// Incorrect or gratuitous use of this function can degrade performance.
/// Use this function only when representative benchmarks show an improvement.
///
/// Example:
///
///  // Computes incremental checksum for `data`.
///  int ComputeChecksum(int sum, absl::string_view data);
///
///  // Computes cumulative checksum for all values in `data`
///  int ComputeChecksum(absl::Span<const std::string> data) {
///    int sum = 0;
///    auto it = data.begin();
///    auto pit = data.begin();
///    auto end = data.end();
///    for (int dist = 8; dist > 0 && pit != data.end(); --dist, ++pit) {
///      absl::prefetch_to_local_cache(pit->data());
///    }
///    for (; pit != end; ++pit, ++it) {
///      sum = ComputeChecksum(sum, *it);
///      absl::prefetch_to_local_cache(pit->data());
///    }
///    for (; it != end; ++it) {
///      sum = ComputeChecksum(sum, *it);
///    }
///    return sum;
///  }
/// See __builtin_prefetch:
/// https://gcc.gnu.org/onlinedocs/gcc/Other-Builtins.html.
#[inline(always)]
pub unsafe fn prefetch_to_local_cache(addr: Ptr<rt::c_void>) {}
