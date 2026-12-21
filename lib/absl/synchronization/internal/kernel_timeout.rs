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
// From third_party/abseil-cpp/absl/synchronization/internal/kernel_timeout.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// An optional timeout, with nanosecond granularity.
///
/// This is a private low-level API for use by a handful of low-level
/// components. Higher-level components should build APIs based on
/// absl::Time and absl::Duration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KernelTimeout {
    /// Internal representation.
    ///   - If the value is NO_TIMEOUT, then the timeout is infinite, and
    ///     has_timeout() will return true.
    ///   - If the low bit is 0, then the high 63 bits is the number of nanoseconds
    ///     after the unix epoch.
    ///   - If the low bit is 1, then the high 63 bits is the number of nanoseconds
    ///     after the epoch used by SteadyClockNow().
    ///
    /// In all cases the time is stored as an absolute time, the only difference is
    /// the clock epoch. The use of absolute times is important since in the case
    /// of a relative timeout with a spurious wakeup, the program would have to
    /// restart the wait, and thus needs a way of recomputing the remaining time.
    pub rep: usize,
}

impl KernelTimeout {
    /// Infinite timeout.
    #[inline]
    pub unsafe fn new() -> Self { Self { rep: Self::NO_TIMEOUT } }

    /// A more explicit factory for those who prefer it.
    /// Equivalent to `KernelTimeout()`.
    #[inline]
    pub unsafe fn never() -> Self { Self::new() }

    /// A value that represents no timeout (or an infinite timeout).
    pub const NO_TIMEOUT: usize = usize::MAX;
}
