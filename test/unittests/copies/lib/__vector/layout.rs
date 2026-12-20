//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::experimental::fuzztests::modules_fuzztest::SourceModuleSpec;
use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
use crate::include::cppgc::persistent::BasicPersistent_GCed_240_StrongPersistentPolicy;
use crate::include::v8_object::Object;
use crate::include::v8_traced_handle::TracedReference;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ASTNode_0};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_size_layout_4213_34213, __Cr___split_buffer_size_layout_7fc1_47fc1,
    __split_buffer_21ff, __split_buffer_2e03, __split_buffer_5b4d, __split_buffer_7d83, __split_buffer_8334,
    __split_buffer_AnyInvocable_fn_7b9a, __split_buffer_Matcher_Node_ptr_22a5, __split_buffer_Matcher_u16_ref_0fb9,
    __split_buffer_Matcher_u32_ref_1a64, __split_buffer_Matcher_u8_ref_4f84, __split_buffer_cea7, __split_buffer_e277,
    __split_buffer_fe6c, __split_buffer_size_layout_00ca, __split_buffer_size_layout_04d8,
    __split_buffer_size_layout_04e4, __split_buffer_size_layout_0956, __split_buffer_size_layout_09b0,
    __split_buffer_size_layout_0b0b, __split_buffer_size_layout_0d47, __split_buffer_size_layout_0e77,
    __split_buffer_size_layout_0fa5, __split_buffer_size_layout_1403, __split_buffer_size_layout_150c,
    __split_buffer_size_layout_18e9, __split_buffer_size_layout_19de, __split_buffer_size_layout_1a1e,
    __split_buffer_size_layout_1d76, __split_buffer_size_layout_1e35, __split_buffer_size_layout_1e9b,
    __split_buffer_size_layout_2271, __split_buffer_size_layout_2beb, __split_buffer_size_layout_358c,
    __split_buffer_size_layout_35f7, __split_buffer_size_layout_37cc, __split_buffer_size_layout_39e2,
    __split_buffer_size_layout_3a03, __split_buffer_size_layout_3c82, __split_buffer_size_layout_3f8c,
    __split_buffer_size_layout_43cb, __split_buffer_size_layout_4445, __split_buffer_size_layout_4496,
    __split_buffer_size_layout_5240, __split_buffer_size_layout_5663, __split_buffer_size_layout_5781,
    __split_buffer_size_layout_59b6, __split_buffer_size_layout_64df, __split_buffer_size_layout_659c,
    __split_buffer_size_layout_6846, __split_buffer_size_layout_6c02, __split_buffer_size_layout_6d1e,
    __split_buffer_size_layout_6fe3, __split_buffer_size_layout_7163, __split_buffer_size_layout_7195,
    __split_buffer_size_layout_7243, __split_buffer_size_layout_745d, __split_buffer_size_layout_76c1,
    __split_buffer_size_layout_7942, __split_buffer_size_layout_79ff, __split_buffer_size_layout_7c22,
    __split_buffer_size_layout_7f58, __split_buffer_size_layout_833f, __split_buffer_size_layout_859b,
    __split_buffer_size_layout_8913, __split_buffer_size_layout_a065, __split_buffer_size_layout_a643,
    __split_buffer_size_layout_ae08, __split_buffer_size_layout_aec3, __split_buffer_size_layout_b6c5,
    __split_buffer_size_layout_bcc0, __split_buffer_size_layout_bdf2, __split_buffer_size_layout_c786,
    __split_buffer_size_layout_c930, __split_buffer_size_layout_cb77, __split_buffer_size_layout_cc22,
    __split_buffer_size_layout_cd98, __split_buffer_size_layout_cf28, __split_buffer_size_layout_d011,
    __split_buffer_size_layout_d05d, __split_buffer_size_layout_d37c, __split_buffer_size_layout_e6d6,
    __split_buffer_size_layout_e71c, __split_buffer_size_layout_e911, __split_buffer_size_layout_ebae,
    __split_buffer_size_layout_ee0d, __split_buffer_size_layout_f398, __split_buffer_size_layout_f8b9,
    __split_buffer_size_layout_fa19,
};
use crate::lib::__utility::exchange::{__Cr___exchange_T_mutrtcvoid_ref_32_ca139, __exchange_usize_ref};
use crate::lib::__vector::layout::{
    __Cr___vector_layout_Block_allocator_Block_d7422, __Cr___vector_layout_Entry_allocator_Entry_b2dff,
    __Cr___vector_layout_Value_allocator_Value_6e8a4, __Cr___vector_layout_f97a_4f97a, __vector_layout_05a5,
    __vector_layout_080f, __vector_layout_0a6e, __vector_layout_0cd9, __vector_layout_0fc1, __vector_layout_2a6d,
    __vector_layout_33cf, __vector_layout_3d20, __vector_layout_3d99, __vector_layout_43a6, __vector_layout_4751,
    __vector_layout_49ae, __vector_layout_4efa, __vector_layout_4f4e, __vector_layout_5516, __vector_layout_5672,
    __vector_layout_57ab, __vector_layout_5826, __vector_layout_5ac8, __vector_layout_5f8e, __vector_layout_6824,
    __vector_layout_6c29, __vector_layout_6d17, __vector_layout_7064, __vector_layout_8606, __vector_layout_8cf9,
    __vector_layout_9015, __vector_layout_91fb, __vector_layout_9e5d, __vector_layout_ASTNode_allocator_ASTNode,
    __vector_layout_AnyInvocable_fn_92e9, __vector_layout_CopyableAny_ef50, __vector_layout_FilePathAndData_c6a3,
    __vector_layout_Frame_allocator_Frame, __vector_layout_GoldenCase_allocator_GoldenCase,
    __vector_layout_IRObject_allocator_IRObject, __vector_layout_Input_allocator_Input,
    __vector_layout_Matcher_Node_ptr_18a0, __vector_layout_Matcher_i32_ref_97a0, __vector_layout_Matcher_u16_ref_18e0,
    __vector_layout_Matcher_u32_ref_c0bf, __vector_layout_Matcher_u8_ref_6220, __vector_layout_Module_allocator_Module,
    __vector_layout_RecursionGroup_f360, __vector_layout_SourceModuleSpec_9c22, __vector_layout_StateTransition_41f1,
    __vector_layout_State_allocator_State, __vector_layout_SubType_allocator_SubType, __vector_layout_a0bf,
    __vector_layout_ad12, __vector_layout_b12d, __vector_layout_b1be, __vector_layout_b27f, __vector_layout_b7d3,
    __vector_layout_ba69, __vector_layout_bbaa, __vector_layout_c39f, __vector_layout_d141, __vector_layout_d879,
    __vector_layout_dc70, __vector_layout_e0a2, __vector_layout_e9a9, __vector_layout_ec0e, __vector_layout_f1e1,
    __vector_layout_f46c, __vector_layout_f54d, __vector_layout_f623, __vector_layout_fa22, __vector_layout_fc1e,
    __vector_layout_list_CopyableAny_fc8e, __vector_layout_map_i32_i32_2a6f, __vector_layout_optional_ASTNode_bbc6,
};
use crate::lib::json::value::Value;
use crate::lib::list::{list_6dd3, list_CopyableAny, list_c7b7, list_c801, list_tuple_string_CopyableAny};
use crate::lib::map::map_i32_i32;
use crate::lib::string::string;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, tuple_1705, tuple_292b, tuple_4b37, tuple_5abf, tuple_5bd2, tuple_7018, tuple_8356, tuple_8723,
    tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_aefe, tuple_b38f, tuple_c20e,
    tuple_d73d, tuple_fff1, tuple_list_i32_list_i32, tuple_string_CopyableAny,
};
use crate::lib::variant::{
    variant_00fe, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_d3fa, variant_e1d0,
};
use crate::src::compiler::node::Node;
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_TryAbortResult_ref, Matcher_i32_ref,
};
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::interpreter::bytecode_generator_unittest::GoldenCase;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotSourceScopeData, VariableDefinition};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Module, RecursionGroup, SubType};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_State, RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, Matcher_f37d, Matcher_string_ref,
};
use crate::third_party::re2::src::re2::parse::Frame;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;

/// Defines `std::vector`'s storage layout and any operations that are affected by a change in the
/// layout.
///
/// `std::vector` can be represented in a variety of ways. Each representation strongly influences
/// the codegen when calling vector operations, which can significantly impact runtime performance
/// and memory utilisation. libc++ provides two alternative layouts for `std::vector`, although only
/// one can be active for an entire binary:
///
///   * pointer-based layout (stable ABI default)
///   * size-based layout (unstable ABI alternative)
///
/// We describe these layouts below. All vector representations have a pointer that points to where
/// the memory is allocated (called `__begin_`).
///
/// **Pointer-based layout**
///
/// The pointer-based layout uses two more pointers in addition to `__begin_`. The second pointer
/// (called `__end_`) points past the end of the part of the buffer that holds valid elements.
/// Another pointer (called `__capacity_`) points past the end of the allocated buffer. The original
/// libc++ `std::vector` implementation only provided the pointer-based layout. libc++ continues to
/// use the pointer-based layout, by default, in order to maintain binary compatibility with
/// existing software.
///
/// The `__end_` pointer has three primary use-cases:
///   * to compute the size of the vector; and
///   * to construct the past-the-end iterator; and
///   * to indicate where the next element should be appended.
///
/// The `__capacity_` is used to compute the capacity of the vector, which lets the vector know how
/// many elements can be added to the vector before a reallocation is necessary.
///
///    __begin_ = 0xE4FD0, __end_ = 0xE4FF0, __capacity_ = 0xE5000
///                 0xE4FD0                             0xE4FF0           0xE5000
///                    v                                   v                 v
///    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
///    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
///    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
///                    ^                                   ^                 ^
///                __begin_                             __end_          __capacity_
///
///    Figure 1: A visual representation of a pointer-based `std::vector<short>`. This vector has
///    four elements, with the capacity to store six. Boxes with numbers are valid elements within
///    the vector, and boxes with `xx` have been allocated, but aren't being used as elements right
///    now.
///
/// This is the default layout for libc++.
///
/// **Size-based layout**
///
/// The size-based layout uses integers to track its size and capacity, and computes pointers to
/// past-the-end of the valid range and the whole buffer only when it's necessary. Programs using
/// the size-based layout have been measured to yield improved compute and memory performance over
/// the pointer-based layout. Despite these promising measurements, the size-based layout is opt-in,
/// to preserve ABI compatibility with prebuilt binaries. Given the improved performance, we
/// recommend preferring the size-based layout in the absence of such ABI constraints.
///
///    __begin_ = 0xE4FD0, __size_ = 4, __capacity_ = 6
///                 0xE4FD0
///                    v
///    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
///    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
///    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
///                    ^
///                __begin_
///
///    Figure 2: A visual representation of this a size-based layout. Blank boxes are not a part
///    of the vector's allocated buffer.
///
/// **Class design**
///
/// __vector_layout was designed with the following goals:
///    1. to abstractly represent the buffer's boundaries; and
///    2. to limit the number of `#ifdef` blocks that a reader needs to pass through; and
///    3. given (1) and (2), to have no logically identical components in multiple `#ifdef` clauses.
///
/// To facilitate these goals, there is a single `__vector_layout` definition. Users must choose
/// their vector's layout when libc++ is being configured, so there is no need to manage multiple
/// vector layout types (e.g. `__vector_size_layout`, `__vector_pointer_layout`, etc.). In doing so,
/// we reduce a significant portion of duplicate code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_35c1 {
    pub __begin_: *mut variant_37e9,
    pub __size_: usize,
    pub __capacity_: usize,
}

impl __vector_layout_35c1 {
    /// Cannot be defaulted, since `_LIBCPP_COMPRESSED_PAIR` isn't an aggregate before C++14.
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<variant_37e9>(), __size_: 0, __capacity_: 0 } }

    #[inline]
    pub unsafe fn new_allocator_1975_ref(__a: allocator<variant_37e9>) -> Self {
        Self { __begin_: std::ptr::null_mut::<variant_37e9>(), __size_: 0, __capacity_: 0 }
    }

    /// Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator<variant_37e9> { this as *mut allocator<variant_37e9> }

    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator<variant_37e9> {
        this as *const allocator<variant_37e9>
    }

    /// Returns a pointer to the beginning of the buffer.
    ///
    /// `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    /// is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut variant_37e9 { (*this).__begin_ }

    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const variant_37e9 { (*this).__begin_ }

    /// Tells how many elements are there now that weren't, or with a negative number how many are gone.
    #[inline]
    pub unsafe fn __change_size(this: *mut Self, __more: isize) {
        (*this).__size_ = (*this).__size_.wrapping_add(__more as usize);
    }

    #[inline]
    pub unsafe fn new___vector_layout_35c1_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __Cr___exchange_T_mutrtcvoid_ref_32_ca139::<variant_37e9>(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_ref(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_ref(&raw mut (*__other).__capacity_, 0),
        }
    }

    /// Sets the member pointing to the first element in the vector to `__new_begin`, the member used
    /// to obtain the vector's bound to the equivalent of `__new_size`, and the member that represents
    /// the vector's capacity to the equivalent to `__new_capacity`.
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut variant_37e9,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }

    /// Sets the member used to obtain the vector's bound to the equivalent of `__ptr`.
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut variant_37e9) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }

    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __Cr___split_buffer_03b59<variant_37e9>) {
        __split_buffer_size_layout_6c02::__relocate_variant_37e9_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_6c02,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }

    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }

    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }

    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut variant_37e9 { (*this).__begin_.add((*this).__size_) }

    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const variant_37e9 { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_AnyInvocable_fn_92e9 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_AnyInvocable_fn_7b9a_ref(
        this: *mut Self,
        __buffer: *mut __split_buffer_AnyInvocable_fn_7b9a,
    ) {
        __split_buffer_size_layout_859b::__relocate_AnyInvocable_fn_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_859b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __Cr___vector_layout_Block_allocator_Block_d7422 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Block_09be_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Block>,
    ) {
        __split_buffer_size_layout_d011::__relocate_Block_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_d011,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ec0e {
    #[inline]
    pub unsafe fn __relocate___split_buffer_7d83_ref(this: *mut Self, __buffer: *mut __split_buffer_7d83) {
        __split_buffer_size_layout_0e77::__relocate_BasicCrossThreadPersistent_GCed_69a7_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_0e77,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_b12d {
    #[inline]
    pub unsafe fn __relocate___split_buffer_e277_ref(this: *mut Self, __buffer: *mut __split_buffer_e277) {
        __split_buffer_size_layout_7942::__relocate_BasicCrossThreadPersistent_GCed_e4e9_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_7942,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_bbaa {
    #[inline]
    pub unsafe fn __relocate___split_buffer_9cec_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<BasicMember_const_GCed_a77d>,
    ) {
        __split_buffer_size_layout_0956::__relocate_BasicMember_GCed_50b4_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_0956,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_5ac8 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_cea7_ref(this: *mut Self, __buffer: *mut __split_buffer_cea7) {
        __split_buffer_size_layout_bcc0::__relocate_BasicPersistent_GCed_StrongPersistentPolicy_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_bcc0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_5516 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_8334_ref(this: *mut Self, __buffer: *mut __split_buffer_8334) {
        __split_buffer_size_layout_7f58::__relocate_BasicPersistent_GCed_WeakPersistentPolicy_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_7f58,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __Cr___vector_layout_f97a_4f97a {
    #[inline]
    pub unsafe fn __relocate___split_buffer_5875_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<BasicPersistent_GCed_240_StrongPersistentPolicy>,
    ) {
        __split_buffer_size_layout_00ca::__relocate_BasicPersistent_GCed_240_StrongPersistentPolicy_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_00ca,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_4efa {
    #[inline]
    pub unsafe fn __relocate___split_buffer_5b4d_ref(this: *mut Self, __buffer: *mut __split_buffer_5b4d) {
        __split_buffer_size_layout_358c::__relocate_BasicPersistent_EphemeronKey_9f7d_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_358c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_CopyableAny_ef50 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_CopyableAny_08cf_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<CopyableAny>,
    ) {
        __split_buffer_size_layout_833f::__relocate_CopyableAny_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_833f,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_CopyableAny_08cf_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<CopyableAny>,
        __pivot: *mut CopyableAny,
    ) -> *mut CopyableAny {
        let result = __split_buffer_size_layout_833f::__relocate_with_pivot_CopyableAny_ptr(
            __buffer as *mut __split_buffer_size_layout_833f,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_6c29 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_e7e6_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DictionaryEntry<string>>,
    ) {
        __split_buffer_size_layout_150c::__relocate_DictionaryEntry_string_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_150c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_e7e6_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DictionaryEntry<string>>,
        __pivot: *mut DictionaryEntry<string>,
    ) -> *mut DictionaryEntry<string> {
        let result = __split_buffer_size_layout_150c::__relocate_with_pivot_DictionaryEntry_string_ptr(
            __buffer as *mut __split_buffer_size_layout_150c,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_FilePathAndData_c6a3 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_FilePathAndData_255e_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<FilePathAndData>,
    ) {
        __split_buffer_size_layout_59b6::__relocate_FilePathAndData_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_59b6,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Input_allocator_Input {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Input_b841_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<FuzzTestFuzzerImpl_Input>,
    ) {
        __split_buffer_size_layout_8913::__relocate_Input_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_8913,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_State_allocator_State {
    #[inline]
    pub unsafe fn __relocate___split_buffer_State_b0d2_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<RegexpDFA_State>,
    ) {
        __split_buffer_size_layout_0b0b::__relocate_State_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_0b0b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_StateTransition_41f1 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_StateTransition_0fd4_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<RegexpDFA_State_StateTransition>,
    ) {
        __split_buffer_size_layout_e6d6::__relocate_StateTransition_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_e6d6,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ASTNode_allocator_ASTNode {
    #[inline]
    pub unsafe fn __relocate___split_buffer_ASTNode_503d_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<ASTNode>,
    ) {
        __split_buffer_size_layout_3a03::__relocate_ASTNode_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_3a03,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_IRObject_allocator_IRObject {
    #[inline]
    pub unsafe fn __relocate___split_buffer_IRObject_4bea_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<IRObject>,
    ) {
        __split_buffer_size_layout_cb77::__relocate_IRObject_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_cb77,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Frame_allocator_Frame {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Frame_18f5_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Frame>,
    ) {
        __split_buffer_size_layout_7c22::__relocate_Frame_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_7c22,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __Cr___vector_layout_Entry_allocator_Entry_b2dff {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Entry_ca08_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<PrefilterTree_Entry>,
    ) {
        __split_buffer_size_layout_ee0d::__Cr___relocate_Entry_ptr_ref_usize_ref_usize_ref_d6a68(
            __buffer as *mut __split_buffer_size_layout_ee0d,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_list_CopyableAny_fc8e {
    #[inline]
    pub unsafe fn __relocate___split_buffer_list_CopyableAny_2ca6_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<list_CopyableAny>,
    ) {
        __split_buffer_size_layout_37cc::__relocate_list_CopyableAny_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_37cc,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_d141 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_e460_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<list_6dd3>,
    ) {
        __split_buffer_size_layout_1d76::__relocate_list_6dd3_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_1d76,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_0fc1 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_7c13_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<list_tuple_string_CopyableAny>,
    ) {
        __split_buffer_size_layout_5240::__relocate_list_tuple_string_CopyableAny_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_5240,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_05a5 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_b2c9_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<list_c7b7>,
    ) {
        __split_buffer_size_layout_1e35::__relocate_list_c7b7_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_1e35,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_d879 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_a46f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<list_24c3>,
    ) {
        __split_buffer_size_layout_3c82::__relocate_list_24c3_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_3c82,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_map_i32_i32_2a6f {
    #[inline]
    pub unsafe fn __relocate___split_buffer_map_i32_i32_3fdc_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<map_i32_i32>,
    ) {
        __split_buffer_size_layout_b6c5::__relocate_map_i32_i32_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_b6c5,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_optional_ASTNode_bbc6 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_optional_ASTNode_dbb1_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<__Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>>,
    ) {
        __split_buffer_size_layout_aec3::__relocate_optional_ASTNode_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_aec3,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_b27f {
    #[inline]
    pub unsafe fn __relocate___split_buffer_f09f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_CopyableAny_7dda>,
    ) {
        __split_buffer_size_layout_5781::__relocate_tuple_CopyableAny_7dda_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_5781,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ba69 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_e3b2_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_CopyableAny_aefe>,
    ) {
        __Cr___split_buffer_size_layout_4213_34213::__relocate_tuple_CopyableAny_aefe_ptr_ref(
            __buffer as *mut __Cr___split_buffer_size_layout_4213_34213,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_49ae {
    #[inline]
    pub unsafe fn __relocate___split_buffer_2e03_ref(this: *mut Self, __buffer: *mut __split_buffer_2e03) {
        __split_buffer_size_layout_35f7::__relocate_tuple_CopyableAny_CopyableAny_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_35f7,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_3d99 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_6ea2_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<CopyableAny>>,
    ) {
        __split_buffer_size_layout_f8b9::__relocate_tuple_CopyableAny_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_f8b9,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_f54d {
    #[inline]
    pub unsafe fn __relocate___split_buffer_604b_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_b38f>,
    ) {
        __split_buffer_size_layout_09b0::__relocate_tuple_b38f_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_09b0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_5672 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_c18b_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_1705>,
    ) {
        __split_buffer_size_layout_19de::__relocate_tuple_1705_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_19de,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_8cf9 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_2f7d_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_c20e>,
    ) {
        __split_buffer_size_layout_c786::__relocate_tuple_c20e_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_c786,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_6d17 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_8d7d_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_5abf>,
    ) {
        __split_buffer_size_layout_4496::__relocate_tuple_5abf_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_4496,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_080f {
    #[inline]
    pub unsafe fn __relocate___split_buffer_f1da_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_8723>,
    ) {
        __split_buffer_size_layout_e71c::__relocate_tuple_8723_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_e71c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ad12 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_1338_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_292b>,
    ) {
        __split_buffer_size_layout_76c1::__relocate_tuple_292b_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_76c1,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_0a6e {
    #[inline]
    pub unsafe fn __relocate___split_buffer_db0f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_ASTNode_CopyableAny_CopyableAny>,
    ) {
        __split_buffer_size_layout_7243::__relocate_tuple_ASTNode_CopyableAny_CopyableAny_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_7243,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_c39f {
    #[inline]
    pub unsafe fn __relocate___split_buffer_67e9_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_CopyableAny>>,
    ) {
        __split_buffer_size_layout_04d8::__relocate_tuple_list_CopyableAny_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_04d8,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_9e5d {
    #[inline]
    pub unsafe fn __relocate___split_buffer_47ea_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_list_i32_list_i32>,
    ) {
        __split_buffer_size_layout_659c::__relocate_tuple_list_i32_list_i32_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_659c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_5f8e {
    #[inline]
    pub unsafe fn __relocate___split_buffer_74a0_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_fff1>,
    ) {
        __split_buffer_size_layout_2beb::__relocate_tuple_fff1_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_2beb,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_fc1e {
    #[inline]
    pub unsafe fn __relocate___split_buffer_f20c_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
    ) {
        __split_buffer_size_layout_a643::__relocate_tuple_list_tuple_string_CopyableAny_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_a643,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_dc70 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_8fdd_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_4b37>,
    ) {
        __split_buffer_size_layout_6fe3::__relocate_tuple_4b37_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_6fe3,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_e0a2 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_4b67_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_7018>,
    ) {
        __split_buffer_size_layout_04e4::__relocate_tuple_7018_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_04e4,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_f623 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_a143_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_c801>>,
    ) {
        __split_buffer_size_layout_cf28::__relocate_tuple_a178_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_cf28,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_7064 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_5481_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_5bd2>,
    ) {
        __split_buffer_size_layout_2271::__relocate_tuple_5bd2_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_2271,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_33cf {
    #[inline]
    pub unsafe fn __relocate___split_buffer_a400_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_24c3>>,
    ) {
        __split_buffer_size_layout_cc22::__relocate_tuple_44cc_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_cc22,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_5826 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_2b2b_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_string_CopyableAny>,
    ) {
        __split_buffer_size_layout_e911::__relocate_tuple_string_CopyableAny_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_e911,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_e9a9 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_40ca_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_8356>,
    ) {
        __split_buffer_size_layout_43cb::__relocate_tuple_8356_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_43cb,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_4751 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_21ff_ref(this: *mut Self, __buffer: *mut __split_buffer_21ff) {
        __split_buffer_size_layout_0d47::__relocate_tuple_tuple_CopyableAny_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_0d47,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_f1e1 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_0a8a_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<tuple_fff1>>,
    ) {
        __split_buffer_size_layout_5663::__relocate_tuple_59d1_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_5663,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_57ab {
    #[inline]
    pub unsafe fn __relocate___split_buffer_0adb_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<tuple_d73d>,
    ) {
        __split_buffer_size_layout_fa19::__relocate_tuple_d73d_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_fa19,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_8606 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_b68e_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<variant_CopyableAny_dc04>,
    ) {
        __split_buffer_size_layout_d37c::__relocate_variant_CopyableAny_dc04_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_d37c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_3d20 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_26ff_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<variant_CopyableAny_f486>,
    ) {
        __split_buffer_size_layout_1403::__relocate_variant_CopyableAny_f486_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_1403,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_9015 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_a26b_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<variant_d3fa>,
    ) {
        __split_buffer_size_layout_c930::__relocate_variant_d3fa_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_c930,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_0cd9 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_d1d7_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<variant_e1d0>,
    ) {
        __split_buffer_size_layout_7195::__relocate_variant_e1d0_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_7195,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_43a6 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_2186_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<variant_00fe>,
    ) {
        __split_buffer_size_layout_1e9b::__relocate_variant_00fe_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_1e9b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Matcher_i32_ref_97a0 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Matcher_i32_ref_88f7_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Matcher_i32_ref>,
    ) {
        __split_buffer_size_layout_18e9::__relocate_Matcher_i32_ref_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_18e9,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_4f4e {
    #[inline]
    pub unsafe fn __relocate___split_buffer_54dd_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Matcher_f37d>,
    ) {
        __split_buffer_size_layout_f398::__relocate_Matcher_f37d_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_f398,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_b7d3 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_c728_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Matcher_string_ref>,
    ) {
        __split_buffer_size_layout_6846::__relocate_Matcher_string_ref_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_6846,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Matcher_u8_ref_6220 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Matcher_u8_ref_4f84_ref(
        this: *mut Self,
        __buffer: *mut __split_buffer_Matcher_u8_ref_4f84,
    ) {
        __split_buffer_size_layout_3f8c::__relocate_Matcher_u8_ref_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_3f8c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Matcher_u32_ref_c0bf {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Matcher_u32_ref_1a64_ref(
        this: *mut Self,
        __buffer: *mut __split_buffer_Matcher_u32_ref_1a64,
    ) {
        __split_buffer_size_layout_d05d::__relocate_Matcher_u32_ref_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_d05d,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Matcher_u16_ref_18e0 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Matcher_u16_ref_0fb9_ref(
        this: *mut Self,
        __buffer: *mut __split_buffer_Matcher_u16_ref_0fb9,
    ) {
        __split_buffer_size_layout_4445::__relocate_Matcher_u16_ref_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_4445,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_f46c {
    #[inline]
    pub unsafe fn __relocate___split_buffer_4374_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Matcher_TryAbortResult_ref>,
    ) {
        __split_buffer_size_layout_ebae::__relocate_Matcher_TryAbortResult_ref_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_ebae,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_b1be {
    #[inline]
    pub unsafe fn __relocate___split_buffer_fe6c_ref(this: *mut Self, __buffer: *mut __split_buffer_fe6c) {
        __split_buffer_size_layout_ae08::__relocate_Matcher_BasicBlock_ptr_ref_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_ae08,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Matcher_Node_ptr_18a0 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Matcher_Node_ptr_22a5_ref(
        this: *mut Self,
        __buffer: *mut __split_buffer_Matcher_Node_ptr_22a5,
    ) {
        __split_buffer_size_layout_39e2::__relocate_Matcher_Node_ptr_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_39e2,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_fa22 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_b19e_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Matcher<*const *mut Node, *mut Node>>,
    ) {
        __split_buffer_size_layout_64df::__relocate_Matcher_Node_ptr_ref_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_64df,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_6824 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_bed3_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<TracedReference<Object>>,
    ) {
        __split_buffer_size_layout_a065::__relocate_TracedReference_Object_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_a065,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_a0bf {
    #[inline]
    pub unsafe fn __relocate___split_buffer_abc4_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<SnapshotSourceScopeData>,
    ) {
        __split_buffer_size_layout_bdf2::__relocate_SnapshotSourceScopeData_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_bdf2,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_91fb {
    #[inline]
    pub unsafe fn __relocate___split_buffer_ec1a_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<VariableDefinition>,
    ) {
        __split_buffer_size_layout_6d1e::__relocate_VariableDefinition_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_6d1e,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_GoldenCase_allocator_GoldenCase {
    #[inline]
    pub unsafe fn __relocate___split_buffer_GoldenCase_3e72_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<GoldenCase>,
    ) {
        __split_buffer_size_layout_7163::__relocate_GoldenCase_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_7163,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_2a6d {
    #[inline]
    pub unsafe fn __relocate___split_buffer_2a9d_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DebugSideTableEntry>,
    ) {
        __split_buffer_size_layout_cd98::__relocate_DebugSideTableEntry_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_cd98,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __Cr___vector_layout_Value_allocator_Value_6e8a4 {
    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_Value_cf02_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Value>,
        __pivot: *mut Value,
    ) -> *mut Value {
        let result = __split_buffer_size_layout_1a1e::__relocate_with_pivot_Value_ptr(
            __buffer as *mut __split_buffer_size_layout_1a1e,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_SourceModuleSpec_9c22 {
    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_SourceModuleSpec_ebf9_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<SourceModuleSpec>,
        __pivot: *mut SourceModuleSpec,
    ) -> *mut SourceModuleSpec {
        let result = __split_buffer_size_layout_745d::__relocate_with_pivot_SourceModuleSpec_ptr(
            __buffer as *mut __split_buffer_size_layout_745d,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_Module_allocator_Module {
    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_Module_6210_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Module>,
        __pivot: *mut Module,
    ) -> *mut Module {
        let result = __Cr___split_buffer_size_layout_7fc1_47fc1::__relocate_with_pivot_Module_ptr(
            __buffer as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_RecursionGroup_f360 {
    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_RecursionGroup_aaa8_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<RecursionGroup>,
        __pivot: *mut RecursionGroup,
    ) -> *mut RecursionGroup {
        let result = __split_buffer_size_layout_79ff::__relocate_with_pivot_RecursionGroup_ptr(
            __buffer as *mut __split_buffer_size_layout_79ff,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_SubType_allocator_SubType {
    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_SubType_0904_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<SubType>,
        __pivot: *mut SubType,
    ) -> *mut SubType {
        let result = __split_buffer_size_layout_0fa5::__relocate_with_pivot_SubType_ptr(
            __buffer as *mut __split_buffer_size_layout_0fa5,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}
