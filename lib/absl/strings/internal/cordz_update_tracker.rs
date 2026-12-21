// Copyright 2021 The Abseil Authors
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
// From third_party/abseil-cpp/absl/strings/internal/cordz_update_tracker.h

use crate::lib::atomic::{__atomic_base, atomic};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// CordzUpdateTracker tracks counters for Cord update methods.
///
/// The purpose of CordzUpdateTracker is to track the number of calls to methods
/// updating Cord data for sampled cords. The class internally uses 'lossy'
/// atomic operations: Cord is thread-compatible, so there is no need to
/// synchronize updates. However, Cordz collection threads may call 'Value()' at
/// any point, so the class needs to provide thread safe access.
///
/// This class is thread-safe. But as per above comments, all non-const methods
/// should be used single-threaded only: updates are thread-safe but lossy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CordzUpdateTracker {
    pub values: [CordzUpdateTrackerCounter; CordzUpdateTracker::NUM_METHODS as usize],
}

/// Tracked update methods.
pub type MethodIdentifier = u32;
impl CordzUpdateTracker {
    pub const UNKNOWN: MethodIdentifier = 0;
    pub const APPEND_CORD: MethodIdentifier = 1;
    pub const APPEND_CORD_BUFFER: MethodIdentifier = 2;
    pub const APPEND_EXTERNAL_MEMORY: MethodIdentifier = 3;
    pub const APPEND_STRING: MethodIdentifier = 4;
    pub const ASSIGN_CORD: MethodIdentifier = 5;
    pub const ASSIGN_STRING: MethodIdentifier = 6;
    pub const CLEAR: MethodIdentifier = 7;
    pub const CONSTRUCTOR_CORD: MethodIdentifier = 8;
    pub const CONSTRUCTOR_STRING: MethodIdentifier = 9;
    pub const CORD_READER: MethodIdentifier = 10;
    pub const FLATTEN: MethodIdentifier = 11;
    pub const GET_APPEND_BUFFER: MethodIdentifier = 12;
    pub const GET_APPEND_REGION: MethodIdentifier = 13;
    pub const MAKE_CORD_FROM_EXTERNAL: MethodIdentifier = 14;
    pub const MOVE_APPEND_CORD: MethodIdentifier = 15;
    pub const MOVE_ASSIGN_CORD: MethodIdentifier = 16;
    pub const MOVE_PREPEND_CORD: MethodIdentifier = 17;
    pub const PREPEND_CORD: MethodIdentifier = 18;
    pub const PREPEND_CORD_BUFFER: MethodIdentifier = 19;
    pub const PREPEND_STRING: MethodIdentifier = 20;
    pub const REMOVE_PREFIX: MethodIdentifier = 21;
    pub const REMOVE_SUFFIX: MethodIdentifier = 22;
    pub const SET_EXPECTED_CHECKSUM: MethodIdentifier = 23;
    pub const SUB_CORD: MethodIdentifier = 24;
    /// NUM_METHODS defines the number of entries: must be the last entry.
    pub const NUM_METHODS: MethodIdentifier = 25;
}

/// Until C++20 std::atomic is not constexpr default-constructible, so we need
/// a wrapper for this class to be constexpr constructible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CordzUpdateTrackerCounter {
    pub base: atomic<isize, __atomic_base<isize>>,
}

rt::derives!(CordzUpdateTrackerCounter, base: atomic<isize, __atomic_base<isize>>);
