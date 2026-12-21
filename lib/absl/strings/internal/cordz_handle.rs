// Copyright 2019 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/strings/internal/cordz_handle.h

use rt::{Place as _, Ptr, Text as _};

/// This base class allows multiple types of object (CordzInfo and
/// CordzSampleToken) to exist simultaneously on the delete queue (pointed to by
/// global_dq_tail and traversed using dq_prev and dq_next). The
/// delete queue guarantees that once a profiler creates a CordzSampleToken and
/// has gained visibility into a CordzInfo object, that CordzInfo object will not
/// be deleted prematurely. This allows the profiler to inspect all CordzInfo
/// objects that are alive without needing to hold a global lock.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CordzHandle {
    pub vptr: Ptr<rt::Table>,
    pub is_snapshot: bool,
    /// dq_prev and dq_next require the global queue mutex to be held.
    /// Unfortunately we can't use thread annotations such that the thread safety
    /// analysis understands that queue and global_queue are one and the same.
    pub dq_prev: Ptr<CordzHandle>,
    pub dq_next: Ptr<CordzHandle>,
}
