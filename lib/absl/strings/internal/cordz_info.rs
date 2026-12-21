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
// From third_party/abseil-cpp/absl/strings/internal/cordz_info.h

use crate::imports::maybe_track_cord_impl;
use crate::lib::absl::strings::internal::cord_internal::{CordRep, InlineData};
use crate::lib::absl::strings::internal::cordz_handle::CordzHandle;
use crate::lib::absl::strings::internal::cordz_update_tracker::{CordzUpdateTracker, MethodIdentifier};
use crate::lib::absl::synchronization::mutex::Mutex;
use crate::lib::absl::time::time::Time;
use crate::lib::atomic::AtomicPtr;
use rt::{Place as _, Ptr, Text as _};

#[cfg(not(feature = "libv8.so"))]
/// CordzInfo tracks a profiled Cord. Each of these objects can be in two places.
/// If a Cord is alive, the CordzInfo will be in the global_cordz_infos map, and
/// can also be retrieved via the linked list starting with
/// global_cordz_infos_head and continued via the cordz_info_next() method. When
/// a Cord has reached the end of its lifespan, the CordzInfo object will be
/// migrated out of the global_cordz_infos list and the global_cordz_infos_map,
/// and will either be deleted or appended to the global_delete_queue. If it is
/// placed on the global_delete_queue, the CordzInfo object will be cleaned in
/// the destructor of a CordzSampleToken object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CordzInfo {
    pub base: CordzHandle,
    pub list: Ptr<CordzInfoList>,
    /// ci_prev and ci_next require the global list mutex to be held.
    /// Unfortunately we can't use thread annotations such that the thread safety
    /// analysis understands that list and GlobalList() are one and the same.
    pub ci_prev: AtomicPtr<Ptr<CordzInfo>>,
    pub ci_next: AtomicPtr<Ptr<CordzInfo>>,
    pub mutex: Mutex,
    pub rep: Ptr<CordRep>,
    pub stack: [Ptr<rt::c_void>; CordzInfo::MAX_STACK_DEPTH],
    pub parent_stack: [Ptr<rt::c_void>; CordzInfo::MAX_STACK_DEPTH],
    pub stack_depth: usize,
    pub parent_stack_depth: usize,
    pub method: MethodIdentifier,
    pub parent_method: MethodIdentifier,
    pub update_tracker: CordzUpdateTracker,
    pub create_time: Time,
    pub sampling_stride: isize,
}

rt::derives!(CordzInfo, base: CordzHandle);

/// Global cordz info list. CordzInfo stores a pointer to the global list
/// instance to harden against ODR violations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CordzInfoList {
    pub mutex: Mutex,
    pub head: Ptr<CordzInfo>,
}

impl CordzInfo {
    pub const MAX_STACK_DEPTH: usize = 64;

    /// Maybe sample the cord identified by 'cord' for method 'method'.
    /// `src` identifies a 'parent' cord which is assigned to `cord`, typically the
    /// input cord for a copy constructor, or an assign method such as `operator=`
    /// `cord` will be sampled if (and only if) `src` is sampled.
    /// If `cord` is currently being sampled and `src` is not being sampled, then
    /// this function will stop sampling the cord and reset the cord's cordz_info.
    ///
    /// Previously this function defined that `cord` will be sampled if either
    /// `src` is sampled, or if `cord` is randomly picked for sampling. However,
    /// this can cause issues, as there may be paths where some cord is assigned an
    /// indirect copy of it's own value. As such a 'string of copies' would then
    /// remain sampled (`src.is_profiled`), then assigning such a cord back to
    /// 'itself' creates a cycle where the cord will converge to 'always sampled`.
    ///
    /// For example:
    ///
    ///   Cord x;
    ///   for (...) {
    ///     // Copy ctor --> y.is_profiled := x.is_profiled | random(...)
    ///     Cord y = x;
    ///     ...
    ///     // Assign x = y --> x.is_profiled = y.is_profiled | random(...)
    ///     //              ==> x.is_profiled |= random(...)
    ///     //              ==> x converges to 'always profiled'
    ///     x = y;
    ///   }
    #[inline(always)]
    pub unsafe fn maybe_track_cord(cord: Ptr<InlineData>, src: Ptr<InlineData>, method: MethodIdentifier) {
        if InlineData::is_either_profiled(*cord, *src) {
            maybe_track_cord_impl(cord.raw(), src.raw(), method);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/lib/absl/strings/internal/cordz_info.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
