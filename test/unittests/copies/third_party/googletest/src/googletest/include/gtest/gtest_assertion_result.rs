// Copyright 2005, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/gtest-assertion-result.h

use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::strong_alias::HasGuardRegions;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::flags::flags::FlagValue;
use crate::src::objects::swiss_hash_table_helpers::BitMask;
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;

impl AssertionResult {
    /// Used in the EXPECT_TRUE/FALSE(bool_expression).
    ///
    /// T must be contextually convertible to bool.
    ///
    /// The second parameter prevents this overload from being considered if
    /// the argument is implicitly convertible to AssertionResult. In that case
    /// we want AssertionResult's copy constructor to be used.
    #[inline]
    pub unsafe fn from_bool_vector(success: __bit_reference<VectorBool>) -> Self {
        Self { success: success.to_bool(), message: unique_ptr::<string, default_delete<string>>::new() }
    }

    #[inline]
    pub unsafe fn from_memory_region(success: *mut optional<MemoryRegion>) -> Self {
        Self {
            success: optional::<MemoryRegion>::to_bool_3(success),
            message: unique_ptr::<string, default_delete<string>>::new(),
        }
    }

    #[inline]
    pub unsafe fn from_foo_enum(success: Flags<u32, u32, u32>) -> Self {
        Self { success: success.to_u32() != 0, message: unique_ptr::<string, default_delete<string>>::new() }
    }

    #[inline]
    pub unsafe fn from_has_guard_regions(success: *mut HasGuardRegions) -> Self {
        Self {
            success: *HasGuardRegions::to_bool(success),
            message: unique_ptr::<string, default_delete<string>>::new(),
        }
    }

    #[inline]
    pub unsafe fn from_bool_flag_value(success: FlagValue<bool>) -> Self {
        Self { success: success.to_bool(), message: unique_ptr::<string, default_delete<string>>::new() }
    }

    #[inline]
    pub unsafe fn from_u32(success: BitMask<u32, 16>) -> Self {
        Self { success: success.to_bool(), message: unique_ptr::<string, default_delete<string>>::new() }
    }

    #[inline]
    pub unsafe fn from_usize(success: BitMask<usize, 8, 3>) -> Self {
        Self { success: success.to_bool(), message: unique_ptr::<string, default_delete<string>>::new() }
    }

    /// Similar to the mutable overload, but for cases where mutability is
    /// unnecessary or problematic (e.g., bitfields).
    #[inline]
    pub unsafe fn from_g_ced_with_members(
        success: *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>,
    ) -> Self {
        Self {
            success: BasicPersistent::<GCedWithMembers, WeakPersistentPolicy>::to_bool_g_ced_with_members(success),
            message: unique_ptr::<string, default_delete<string>>::new(),
        }
    }

    #[inline]
    pub unsafe fn from_i32(success: i32) -> Self {
        Self { success: success != 0, message: unique_ptr::<string, default_delete<string>>::new() }
    }

    #[inline]
    pub unsafe fn from_i8(success: i8) -> Self {
        Self { success: success != 0, message: unique_ptr::<string, default_delete<string>>::new() }
    }

    #[inline]
    pub unsafe fn from_usize_2(success: usize) -> Self {
        Self { success: success != 0, message: unique_ptr::<string, default_delete<string>>::new() }
    }

    #[inline]
    pub unsafe fn from_bool_flag_value_2(success: FlagValue<bool>) -> Self {
        Self { success: success.to_bool(), message: unique_ptr::<string, default_delete<string>>::new() }
    }
}
