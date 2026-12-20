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

use crate::lib::__atomic::atomic::atomic_isize;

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
    pub values_: [CordzUpdateTracker_Counter; CordzUpdateTracker::kNumMethods as usize],
}

/// Tracked update methods.
pub type CordzUpdateTracker_MethodIdentifier = u32;
impl CordzUpdateTracker {
    pub const kUnknown: CordzUpdateTracker_MethodIdentifier = 0;
    pub const kAppendCord: CordzUpdateTracker_MethodIdentifier = 1;
    pub const kAppendCordBuffer: CordzUpdateTracker_MethodIdentifier = 2;
    pub const kAppendExternalMemory: CordzUpdateTracker_MethodIdentifier = 3;
    pub const kAppendString: CordzUpdateTracker_MethodIdentifier = 4;
    pub const kAssignCord: CordzUpdateTracker_MethodIdentifier = 5;
    pub const kAssignString: CordzUpdateTracker_MethodIdentifier = 6;
    pub const kClear: CordzUpdateTracker_MethodIdentifier = 7;
    pub const kConstructorCord: CordzUpdateTracker_MethodIdentifier = 8;
    pub const kConstructorString: CordzUpdateTracker_MethodIdentifier = 9;
    pub const kCordReader: CordzUpdateTracker_MethodIdentifier = 10;
    pub const kFlatten: CordzUpdateTracker_MethodIdentifier = 11;
    pub const kGetAppendBuffer: CordzUpdateTracker_MethodIdentifier = 12;
    pub const kGetAppendRegion: CordzUpdateTracker_MethodIdentifier = 13;
    pub const kMakeCordFromExternal: CordzUpdateTracker_MethodIdentifier = 14;
    pub const kMoveAppendCord: CordzUpdateTracker_MethodIdentifier = 15;
    pub const kMoveAssignCord: CordzUpdateTracker_MethodIdentifier = 16;
    pub const kMovePrependCord: CordzUpdateTracker_MethodIdentifier = 17;
    pub const kPrependCord: CordzUpdateTracker_MethodIdentifier = 18;
    pub const kPrependCordBuffer: CordzUpdateTracker_MethodIdentifier = 19;
    pub const kPrependString: CordzUpdateTracker_MethodIdentifier = 20;
    pub const kRemovePrefix: CordzUpdateTracker_MethodIdentifier = 21;
    pub const kRemoveSuffix: CordzUpdateTracker_MethodIdentifier = 22;
    pub const kSetExpectedChecksum: CordzUpdateTracker_MethodIdentifier = 23;
    pub const kSubCord: CordzUpdateTracker_MethodIdentifier = 24;
    /// kNumMethods defines the number of entries: must be the last entry.
    pub const kNumMethods: CordzUpdateTracker_MethodIdentifier = 25;
}

/// Until C++20 std::atomic is not constexpr default-constructible, so we need
/// a wrapper for this class to be constexpr constructible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CordzUpdateTracker_Counter {
    pub base: atomic_isize,
}
