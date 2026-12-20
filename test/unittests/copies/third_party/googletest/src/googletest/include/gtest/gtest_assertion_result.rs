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

use crate::lib::__bit_reference::__bit_reference_vector_bool_1;
use crate::lib::__memory::unique_ptr::unique_ptr_VirtualAddressSpace;
use crate::lib::__optional::optional::optional_MemoryRegion;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::strong_alias::HasGuardRegions;
use crate::src::flags::flags::FlagValue_bool;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::objects::swiss_hash_table_helpers::BitMask_u32_16;
use crate::src::profiler::heap_snapshot_generator::HeapGraphEdge;
use crate::src::torque::copies::lib::__optional::optional::optional_SourcePosition;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_string;
use crate::test_::unittests::copies::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent_3b10, BasicCrossThreadPersistent_GCed_1_1c30, BasicCrossThreadPersistent_GCed_1_85ff,
    BasicCrossThreadPersistent_GCed_7daa, BasicCrossThreadPersistent_GCed_9b4e, BasicCrossThreadPersistent_cf97,
};
use crate::test_::unittests::copies::include::cppgc::member::{
    BasicMember_GCed_4afd, BasicMember_GCed_50b4, BasicMember_GCed_990e,
};
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_35e6, BasicPersistent_6970, BasicPersistent_TraceCounter_c6bd,
    BasicPersistent_Wrappable_WeakPersistentPolicy, BasicPersistent_a45b, BasicPersistent_e05b,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3, internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_CompactionSpace;
use crate::test_::unittests::copies::src::base::flags::Flags_Enum_u32;
use crate::test_::unittests::copies::src::objects::swiss_hash_table_helpers::BitMask_usize_8_3;
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner_CrossThreadPersistent, Cloner_Persistent, Cloner_WeakCrossThreadPersistent, Cloner_WeakPersistent, Foo,
};
use crate::test_::unittests::heap::cppgc::marker_unittest::GCed;
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::inspector_protocol::crdtp::find_by_first_test::TestObject;

impl AssertionResult {
    // Used in the EXPECT_TRUE/FALSE(bool_expression).
    //
    // T must be contextually convertible to bool.
    //
    // The second parameter prevents this overload from being considered if
    // the argument is implicitly convertible to AssertionResult. In that case
    // we want AssertionResult's copy constructor to be used.
    #[inline]
    pub unsafe fn new_a3dc(success: *mut BasicCrossThreadPersistent_cf97) -> Self {
        Self {
            success_: BasicCrossThreadPersistent_cf97::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_9735(success: *mut BasicCrossThreadPersistent_3b10) -> Self {
        Self {
            success_: BasicCrossThreadPersistent_3b10::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_b15f(success: *mut BasicCrossThreadPersistent_GCed_9b4e) -> Self {
        Self {
            success_: BasicCrossThreadPersistent_GCed_9b4e::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_5c6f(success: *mut BasicCrossThreadPersistent_GCed_7daa) -> Self {
        Self {
            success_: BasicCrossThreadPersistent_GCed_7daa::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_ba53(success: *mut BasicCrossThreadPersistent_GCed_1_85ff) -> Self {
        Self {
            success_: BasicCrossThreadPersistent_GCed_1_85ff::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_3e63(success: *mut BasicCrossThreadPersistent_GCed_1_1c30) -> Self {
        Self {
            success_: BasicCrossThreadPersistent_GCed_1_1c30::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_80b6(success: *mut BasicMember_GCed_990e) -> Self {
        Self {
            success_: BasicMember_GCed_990e::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_8128(success: *mut BasicMember_GCed_50b4) -> Self {
        Self {
            success_: BasicMember_GCed_50b4::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_a3f8(success: *mut BasicMember_GCed_4afd) -> Self {
        Self {
            success_: BasicMember_GCed_4afd::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_b982(success: *mut BasicPersistent_a45b) -> Self {
        Self {
            success_: BasicPersistent_a45b::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_130b(success: *mut BasicPersistent_35e6) -> Self {
        Self {
            success_: BasicPersistent_35e6::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_22c4(success: *mut BasicPersistent_6970) -> Self {
        Self {
            success_: BasicPersistent_6970::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_718c(success: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3) -> Self {
        Self {
            success_: internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_3258(success: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878) -> Self {
        Self {
            success_: internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_a6ae(success: *mut BasicPersistent_TraceCounter_c6bd) -> Self {
        Self {
            success_: BasicPersistent_TraceCounter_c6bd::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_928c(success: *mut BasicPersistent_Wrappable_WeakPersistentPolicy) -> Self {
        Self {
            success_: BasicPersistent_Wrappable_WeakPersistentPolicy::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new___bit_reference_vector_bool_1_0(success: __bit_reference_vector_bool_1) -> Self {
        Self { success_: success.to_bool(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_optional_MemoryRegion_ref_0(success: *mut optional_MemoryRegion) -> Self {
        Self {
            success_: optional_MemoryRegion::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_optional_SourcePosition_0(success: *mut optional_SourcePosition) -> Self {
        Self {
            success_: optional_SourcePosition::__Cr_to_bool_const_ed1f0(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_4283(success: unique_ptr_VirtualAddressSpace) -> Self {
        Self { success_: success.to_bool(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_unique_ptr_CompactionSpace_ref_0(success: unique_ptr_CompactionSpace) -> Self {
        Self { success_: success.to_bool(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_Flags_Enum_u32_0(success: Flags_Enum_u32) -> Self {
        Self { success_: success.to_u32() != 0, message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_HasGuardRegions_0(success: *mut HasGuardRegions) -> Self {
        Self {
            success_: *HasGuardRegions::to_bool_ref(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_FlagValue_bool_ref_0(success: FlagValue_bool) -> Self {
        Self { success_: success.to_bool(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_BitMask_u32_16_0(success: BitMask_u32_16) -> Self {
        Self { success_: success.to_bool(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_BitMask_usize_8_3_0(success: BitMask_usize_8_3) -> Self {
        Self { success_: success.to_bool(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    // Similar to the mutable overload, but for cases where mutability is
    // unnecessary or problematic (e.g., bitfields).
    #[inline]
    pub unsafe fn new__IO_FILE_ptr_0(success: *mut _IO_FILE) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_const_GCedWithMembers_ptr_0(success: *const GCedWithMembers) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_const_HeapGraphEdge_ptr_0(success: *const HeapGraphEdge) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_Cloner_Persistent_ptr_0(success: *mut Cloner_Persistent) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_Cloner_WeakPersistent_ptr_0(success: *mut Cloner_WeakPersistent) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_89cc(success: *mut Cloner_CrossThreadPersistent) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_68fc(success: *mut Cloner_WeakCrossThreadPersistent) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_Foo_ptr_0(success: *mut Foo) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn testing_new_GCed_ptr_0_GCed_ptr_ref_168_77b34(success: *mut GCed) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn testing_new_GCed_ptr_0_GCed_ptr_ref_168_11298(
        success: *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed,
    ) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_a365(success: *const BasicPersistent_e05b) -> Self {
        Self {
            success_: BasicPersistent_e05b::to_bool(success),
            message_: unique_ptr_string::new_default_delete_string_0(),
        }
    }

    #[inline]
    pub unsafe fn new_PageMemoryRegion_ptr_0(success: *mut PageMemoryRegion) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_i32_0(success: i32) -> Self {
        Self { success_: success != 0, message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_i8_0(success: i8) -> Self {
        Self { success_: success != 0, message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_u8_ptr_0(success: *mut u8) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_usize_0(success: usize) -> Self {
        Self { success_: success != 0, message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_FlagValue_bool_0(success: FlagValue_bool) -> Self {
        Self { success_: success.to_bool(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_TestObject_ptr_0(success: *mut TestObject) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    #[inline]
    pub unsafe fn new_void_ptr_0(success: *mut rt::c_void) -> Self {
        Self { success_: !success.is_null(), message_: unique_ptr_string::new_default_delete_string_0() }
    }

    // Streams a custom failure message into this object.
    #[inline]
    pub unsafe fn testing_op_shl_i8_array_i8_array_ref_196_2aedd(this: *mut Self, value: *const [i8; 28]) -> *mut Self {
        {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Self::AppendMessage(this, Message::testing_op_shl_i8_array_i8_array_ref_132_a256a(t_1.live(), value));
        }
        this
    }
}
