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
// From third_party/abseil-cpp/absl/random/mocking_access.h

use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;

/// RandomMockingAccess must be a friend of any class which exposes an InvokeMock
/// method. All calls to InvokeMock should be made through RandomMockingAccess.
///
/// Any URBG type which wants to participate in mocking should declare
/// RandomMockingAccess as a friend and have a protected or private method with
/// the signature:
///
/// bool InvokeMock(absl::FastTypeIdType key_id, void* args_tuple, void* result)
///
/// This method returns false when mocking is not enabled, otherwise it will
/// apply the mock.  Typically this will involve forwarding to an underlying
/// URBG such as absl::MockingBitGen by calling RandomMockingAccess::InvokeMock
/// after checking that RandomMockingAccess::HasInvokeMock<URBG> is true for the
/// underlying URBG type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomMockingAccess {
    pub _empty: u8,
}

impl RandomMockingAccess {
    /// InvokeMock is private; calls to InvokeMock are proxied by MockingAccess.
    #[inline]
    pub unsafe fn InvokeMock_BitGenRef(
        urbg: *mut BitGenRef,
        key_id: FastTypeIdType,
        args_tuple: *mut rt::c_void,
        result: *mut rt::c_void,
    ) -> bool {
        BitGenRef::InvokeMock(urbg, key_id, args_tuple, result)
    }
}
