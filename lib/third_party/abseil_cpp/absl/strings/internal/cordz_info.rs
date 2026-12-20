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

use crate::imports::MaybeTrackCordImpl;
use crate::lib::__atomic::atomic::__Cr_atomic_d8969;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::cord_internal::{CordRep, InlineData};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::cordz_handle::CordzHandle;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::cordz_update_tracker::{
    CordzUpdateTracker, CordzUpdateTracker_MethodIdentifier,
};
use crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::Mutex;
use crate::lib::third_party::abseil_cpp::absl::time::time::Time;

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
    pub list_: *mut CordzInfo_List,
    /// ci_prev_ and ci_next_ require the global list mutex to be held.
    /// Unfortunately we can't use thread annotations such that the thread safety
    /// analysis understands that list_ and GlobalList() are one and the same.
    pub ci_prev_: __Cr_atomic_d8969<*mut CordzInfo>,
    pub ci_next_: __Cr_atomic_d8969<*mut CordzInfo>,
    pub mutex_: Mutex,
    pub rep_: *mut CordRep,
    pub stack_: [*mut rt::c_void; CordzInfo::kMaxStackDepth],
    pub parent_stack_: [*mut rt::c_void; CordzInfo::kMaxStackDepth],
    pub stack_depth_: usize,
    pub parent_stack_depth_: usize,
    pub method_: CordzUpdateTracker_MethodIdentifier,
    pub parent_method_: CordzUpdateTracker_MethodIdentifier,
    pub update_tracker_: CordzUpdateTracker,
    pub create_time_: Time,
    pub sampling_stride_: isize,
}

/// Global cordz info list. CordzInfo stores a pointer to the global list
/// instance to harden against ODR violations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CordzInfo_List {
    pub mutex: Mutex,
    pub head: *mut CordzInfo,
}

impl CordzInfo {
    pub const kMaxStackDepth: usize = 64;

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
    pub unsafe fn MaybeTrackCord(
        cord: *mut InlineData,
        src: *const InlineData,
        method: CordzUpdateTracker_MethodIdentifier,
    ) {
        if InlineData::is_either_profiled(*cord, *src) {
            MaybeTrackCordImpl(cord, src, method);
        }
    }
}
