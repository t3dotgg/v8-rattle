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
// What libv8.so has in another form than lib/absl/strings/internal/cordz_info.rs, or alone.

use super::*;
use crate::lib::atomic::__cxx_atomic_base_impl;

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
    pub ci_prev: AtomicPtr<Ptr<CordzInfo>, __cxx_atomic_base_impl<Ptr<CordzInfo>>>,
    pub ci_next: AtomicPtr<Ptr<CordzInfo>, __cxx_atomic_base_impl<Ptr<CordzInfo>>>,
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
