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
use crate::lib::__bit_reference::__bit_reference;
use crate::lib::__memory::unique_ptr::unique_ptr_string;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::opaque::HasGuardRegionsTag;
use crate::src::base::flags::Flags;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::flags::flags::FlagValue;
use crate::src::objects::swiss_hash_table_helpers::{BitMask_u32_16, BitMask_usize_8_3};
use crate::src::torque::source_positions::SourcePosition;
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
    pub unsafe fn new___bit_reference_vector_bool_1_0(success: __bit_reference<vector_bool>) -> Self {
        Self { success_: success.to_bool(), message_: unique_ptr_string::new_157() }
    }

    #[inline]
    pub unsafe fn new_optional_MemoryRegion_ref_0(success: *mut __Cr_optional_15d95<MemoryRegion>) -> Self {
        Self {
            success_: __Cr_optional_15d95::<MemoryRegion>::__Cr_to_bool_const_58295(success),
            message_: unique_ptr_string::new_157(),
        }
    }

    #[inline]
    pub unsafe fn new_optional_SourcePosition_0(success: *mut __Cr_optional_15d95<SourcePosition>) -> Self {
        Self {
            success_: __Cr_optional_15d95::<SourcePosition>::__Cr_to_bool_const_7821f(success),
            message_: unique_ptr_string::new_157(),
        }
    }

    #[inline]
    pub unsafe fn new_Flags_Enum_u32_0(success: Flags<u32, u32>) -> Self {
        Self { success_: success.to_u32() != 0, message_: unique_ptr_string::new_157() }
    }

    #[inline]
    pub unsafe fn new_HasGuardRegions_0(success: *mut StrongAlias<HasGuardRegionsTag, bool>) -> Self {
        Self {
            success_: *StrongAlias::<HasGuardRegionsTag, bool>::to_bool_ref(success),
            message_: unique_ptr_string::new_157(),
        }
    }

    #[inline]
    pub unsafe fn new_FlagValue_bool_ref_0(success: FlagValue<bool>) -> Self {
        Self { success_: success.to_bool(), message_: unique_ptr_string::new_157() }
    }

    #[inline]
    pub unsafe fn new_BitMask_u32_16_0(success: BitMask_u32_16) -> Self {
        Self { success_: success.swiss_table_to_bool_const_34caa(), message_: unique_ptr_string::new_157() }
    }

    #[inline]
    pub unsafe fn new_BitMask_usize_8_3_0(success: BitMask_usize_8_3) -> Self {
        Self { success_: success.swiss_table_to_bool_const_ef0c3(), message_: unique_ptr_string::new_157() }
    }

    /// Similar to the mutable overload, but for cases where mutability is
    /// unnecessary or problematic (e.g., bitfields).
    #[inline]
    pub unsafe fn new_a365(success: *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>) -> Self {
        Self {
            success_: BasicPersistent::<GCedWithMembers, WeakPersistentPolicy>::internal_to_bool_const_b12c8(success),
            message_: unique_ptr_string::new_157(),
        }
    }

    #[inline]
    pub unsafe fn new_i32_0(success: i32) -> Self {
        Self { success_: success != 0, message_: unique_ptr_string::new_157() }
    }

    #[inline]
    pub unsafe fn new_i8_0(success: i8) -> Self {
        Self { success_: success != 0, message_: unique_ptr_string::new_157() }
    }

    #[inline]
    pub unsafe fn new_usize_0(success: usize) -> Self {
        Self { success_: success != 0, message_: unique_ptr_string::new_157() }
    }

    #[inline]
    pub unsafe fn new_FlagValue_bool_0(success: FlagValue<bool>) -> Self {
        Self { success_: success.to_bool(), message_: unique_ptr_string::new_157() }
    }
}
