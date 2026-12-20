// Copyright 2007, Google Inc.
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
// From third_party/googletest/src/googlemock/include/gmock/internal/gmock-internal-utils.h

use crate::include::v8_local_handle::{MaybeLocal_Object, MaybeLocal_SharedArrayBuffer};
use crate::include::v8_maybe::{Maybe_bool, Maybe_u32};
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__utility::integer_sequence::integer_sequence_usize_0;
use crate::lib::__vector::vector::vector_string;
use crate::lib::tuple::tuple;
use crate::src::base::vector::{Vector_const_i32, Vector_i32};
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::{Node_Inputs, Node_Uses};
use crate::src::compiler::schedule::BasicBlock;
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_0d7c3, __Cr_function_fn_44e11, __Cr_function_fn_93622,
};
use crate::src::copies::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_IdleTask};
use crate::src::copies::lib::__optional::optional::optional_EmbedderStackState;
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize, integer_sequence_usize_0_1, integer_sequence_usize_0_1_2, integer_sequence_usize_0_1_2_3,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32, vector_u8};
use crate::src::copies::lib::span::{span_const_i32, span_i32};
use crate::src::copies::lib::tuple::{tuple_Node_ptr_Node_ptr, tuple_usize};
use crate::src::objects::swiss_hash_table_helpers::BitMask_u32_16;
use crate::src::zone::zone_containers::{internal_ZoneVector_BasicBlock_ptr_6b328, internal_ZoneVector_Node_ptr_45226};
use crate::test_::unittests::copies::lib::__functional::function::{
    __Cr_function_fn_0dc22, __Cr_function_fn_1027a, __Cr_function_fn_19cb2, __Cr_function_fn_1b0d8,
    __Cr_function_fn_28431, __Cr_function_fn_32119, __Cr_function_fn_3eedd, __Cr_function_fn_5b4b3,
    __Cr_function_fn_83133, __Cr_function_fn_8b189, __Cr_function_fn_8dcd8, __Cr_function_fn_96194,
    __Cr_function_fn_9bdde, __Cr_function_fn_af1d5, __Cr_function_fn_c3995, __Cr_function_fn_ccfbc,
    __Cr_function_fn_d6036, __Cr_function_fn_e17d7, __Cr_function_fn_f1fea,
};
use crate::test_::unittests::copies::lib::map::map_UseCounterFeature_i32;
use crate::test_::unittests::copies::lib::tuple::{
    get_0_470f, get_0_5180, get_0_7912, get_0_EmbedderStackState_1102, get_0_FunctionRef_fn_1102, get_0_GCConfig_1102,
    get_0_Isolate_ptr_1102, get_0_Isolate_ptr_7475, get_0_Isolate_ptr_Local_Object_1102, get_0_Isolate_ptr_u32_1102,
    get_0_Node_ptr_1102, get_0_Node_ptr_2148, get_0_Node_ptr_Node_ptr_1102, get_0_Node_ptr_Node_ptr_u32_1102,
    get_0_f64_1102, get_0_usize, get_1_0688, get_1_Isolate_ptr_9398, get_1_Isolate_ptr_Local_Object_1102,
    get_1_Isolate_ptr_u32_1102, get_1_Node_ptr_75e1, get_1_Node_ptr_Node_ptr_1102, get_1_Node_ptr_Node_ptr_u32_1102,
    get_1_d87c, get_1_f7aa, get_2_Node_ptr_Node_ptr_u32_1102, get_2_Node_ptr_bec5, get_2_d9c6, get_3_Node_ptr_3522,
    tuple_122e, tuple_EmbedderStackState, tuple_FunctionRef_fn, tuple_GCConfig, tuple_Isolate_ptr,
    tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_u32, tuple_Node_ptr, tuple_Node_ptr_458a,
    tuple_Node_ptr_Node_ptr_u32, tuple_f64, tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_e724,
};
use crate::test_::unittests::copies::src::objects::swiss_hash_table_helpers::BitMask_usize_8_3;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::NativeArray_u32;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::RelationToSourceReference;

// Given a raw type (i.e. having no top-level reference or const
// modifier) RawContainer that's either an STL-style container or a
// native array, class StlContainerView<RawContainer> has the
// following members:
//
//   - type is a type that provides an STL-style container view to
//     (i.e. implements the STL container concept for) RawContainer;
//   - const_reference is a type that provides a reference to a const
//     RawContainer;
//   - ConstReference(raw_container) returns a const reference to an STL-style
//     container view to raw_container, which is a RawContainer.
//   - Copy(raw_container) returns an STL-style container view of a
//     copy of raw_container, which is a RawContainer.
//
// This generic version is used when RawContainer itself is already an
// STL-style container.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_map_UseCounterFeature_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_span_const_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_span_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_vector_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_Vector_const_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_Vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_ZoneVector_BasicBlock_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_ZoneVector_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_BasicBlock {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_Inputs {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_Uses {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_BitMask_u32_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_BitMask_usize_8_3 {
    pub _empty: u8,
}

impl StlContainerView_map_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn ConstReference(container: *const map_UseCounterFeature_i32) -> *const map_UseCounterFeature_i32 {
        container
    }
}

impl StlContainerView_span_const_i32 {
    #[inline]
    pub unsafe fn ConstReference(container: *const span_const_i32) -> *const span_const_i32 { container }
}

impl StlContainerView_span_i32 {
    #[inline]
    pub unsafe fn ConstReference(container: *const span_i32) -> *const span_i32 { container }
}

impl StlContainerView_vector_i32 {
    #[inline]
    pub unsafe fn ConstReference(container: *const vector_i32) -> *const vector_i32 { container }
}

impl StlContainerView_vector_string {
    #[inline]
    pub unsafe fn ConstReference(container: *const vector_string) -> *const vector_string { container }
}

impl StlContainerView_vector_u8 {
    #[inline]
    pub unsafe fn ConstReference(container: *const vector_u8) -> *const vector_u8 { container }
}

impl StlContainerView_vector_u16 {
    #[inline]
    pub unsafe fn ConstReference(container: *const __Cr_vector_u16_afb8d) -> *const __Cr_vector_u16_afb8d { container }
}

impl StlContainerView_Vector_const_i32 {
    #[inline]
    pub unsafe fn ConstReference(container: *const Vector_const_i32) -> *const Vector_const_i32 { container }
}

impl StlContainerView_Vector_i32 {
    #[inline]
    pub unsafe fn ConstReference(container: *const Vector_i32) -> *const Vector_i32 { container }
}

impl StlContainerView_ZoneVector_BasicBlock_ptr {
    #[inline]
    pub unsafe fn ConstReference(
        container: *const internal_ZoneVector_BasicBlock_ptr_6b328,
    ) -> *const internal_ZoneVector_BasicBlock_ptr_6b328 {
        container
    }
}

impl StlContainerView_ZoneVector_Node_ptr {
    #[inline]
    pub unsafe fn ConstReference(
        container: *const internal_ZoneVector_Node_ptr_45226,
    ) -> *const internal_ZoneVector_Node_ptr_45226 {
        container
    }
}

impl StlContainerView_BasicBlock {
    #[inline]
    pub unsafe fn ConstReference(container: *const BasicBlock) -> *const BasicBlock { container }
}

impl StlContainerView_Inputs {
    #[inline]
    pub unsafe fn ConstReference(container: *const Node_Inputs) -> *const Node_Inputs { container }
}

impl StlContainerView_Uses {
    #[inline]
    pub unsafe fn ConstReference(container: *const Node_Uses) -> *const Node_Uses { container }
}

impl StlContainerView_BitMask_u32_16 {
    #[inline]
    pub unsafe fn ConstReference(container: *const BitMask_u32_16) -> *const BitMask_u32_16 { container }
}

impl StlContainerView_BitMask_usize_8_3 {
    #[inline]
    pub unsafe fn ConstReference(container: *const BitMask_usize_8_3) -> *const BitMask_usize_8_3 { container }
}

// This specialization is used when RawContainer is a native array type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StlContainerView_u32_array {
    pub _empty: u8,
}

impl StlContainerView_u32_array {
    #[inline]
    pub unsafe fn ConstReference(ret: *mut NativeArray_u32, array: *const [u32; 4]) {
        *ret = NativeArray_u32::new(array as *const u32, 4, rt::zeroed!(RelationToSourceReference));
    }
}

pub unsafe fn ApplyImpl_function_fn_ref_0d26(
    f: *const __Cr_function_fn_32119,
    args: *mut tuple_Isolate_ptr,
    p3: integer_sequence_usize_0,
) -> bool {
    __Cr_function_fn_32119::call(f, *get_0_Isolate_ptr_1102(args))
}

pub unsafe fn ApplyImpl_function_fn_ref_01ea(
    f: *const __Cr_function_fn_0dc22,
    args: *mut tuple_FunctionRef_fn,
    p3: integer_sequence_usize_0,
) -> bool {
    __Cr_function_fn_0dc22::call(f, *get_0_FunctionRef_fn_1102(args))
}

pub unsafe fn internal_ApplyImpl_function_fn_ref_tuple_function_fn_ref_tuple_ref_integer_sequence_usiz_41cca(
    f: *const __Cr_function_fn_19cb2,
    args: tuple,
    p3: integer_sequence_usize,
) -> *const i8 {
    __Cr_function_fn_19cb2::call(f)
}

pub unsafe fn internal_ApplyImpl_function_fn_ref_tuple_function_fn_ref_tuple_ref_integer_sequence_usiz_047d4(
    f: *const __Cr_function_fn_1b0d8,
    args: tuple,
    p3: integer_sequence_usize,
) -> optional_EmbedderStackState {
    __Cr_function_fn_1b0d8::call(f)
}

pub unsafe fn internal_ApplyImpl_function_fn_ref_tuple_function_fn_ref_tuple_ref_integer_sequence_usiz_9b959(
    f: *const __Cr_function_fn_c3995,
    args: tuple,
    p3: integer_sequence_usize,
) -> optional_i32 {
    __Cr_function_fn_c3995::call(f)
}

pub unsafe fn internal_ApplyImpl_function_fn_ref_tuple_function_fn_ref_tuple_ref_integer_sequence_usiz_23bcd(
    f: *const __Cr_function_fn_44e11,
    args: tuple,
    p3: integer_sequence_usize,
) -> usize {
    __Cr_function_fn_44e11::call(f)
}

pub unsafe fn ApplyImpl_function_fn_ref_3e52(
    f: *const __Cr_function_fn_ccfbc,
    args: *mut tuple_Isolate_ptr_Local_Object,
    p3: integer_sequence_usize_0_1,
) -> Maybe_bool {
    __Cr_function_fn_ccfbc::call(
        f,
        *get_0_Isolate_ptr_Local_Object_1102(args),
        *get_1_Isolate_ptr_Local_Object_1102(args),
    )
}

pub unsafe fn ApplyImpl_function_fn_ref_61e0(
    f: *const __Cr_function_fn_1027a,
    args: *mut tuple_Isolate_ptr_8b82,
    p3: integer_sequence_usize_0_1,
) -> Maybe_u32 {
    __Cr_function_fn_1027a::call(f, *get_0_Isolate_ptr_7475(args), *get_1_Isolate_ptr_9398(args))
}

pub unsafe fn ApplyImpl_function_fn_ref_61d9(
    f: *const __Cr_function_fn_96194,
    args: *mut tuple_Isolate_ptr,
    p3: integer_sequence_usize_0,
) -> MaybeLocal_Object {
    __Cr_function_fn_96194::call(f, *get_0_Isolate_ptr_1102(args))
}

pub unsafe fn ApplyImpl_function_fn_ref_0884(
    f: *const __Cr_function_fn_3eedd,
    args: *mut tuple_Isolate_ptr_u32,
    p3: integer_sequence_usize_0_1,
) -> MaybeLocal_SharedArrayBuffer {
    __Cr_function_fn_3eedd::call(f, *get_0_Isolate_ptr_u32_1102(args), *get_1_Isolate_ptr_u32_1102(args))
}

pub unsafe fn internal_ApplyImpl_function_fn_ref_tuple_Node_ptr_0_function_fn_ref_tuple_Node_ptr_ref_integer_sequ_5dc27(
    f: *const __Cr_function_fn_f1fea,
    args: *mut tuple_Node_ptr,
    p3: integer_sequence_usize_0,
) -> Reduction {
    __Cr_function_fn_f1fea::call(f, *get_0_Node_ptr_1102(args))
}

pub unsafe fn internal_ApplyImpl_function_fn_ref_tuple_function_fn_ref_tuple_ref_integer_sequence_usiz_4da23(
    f: *const __Cr_function_fn_d0930,
    args: tuple,
    p3: integer_sequence_usize,
) {
    __Cr_function_fn_d0930::call(f);
}

pub unsafe fn ApplyImpl_function_fn_ref_7c99(
    f: *const __Cr_function_fn_8dcd8,
    args: *mut tuple_EmbedderStackState,
    p3: integer_sequence_usize_0,
) {
    __Cr_function_fn_8dcd8::call(f, *get_0_EmbedderStackState_1102(args));
}

pub unsafe fn ApplyImpl_function_fn_ref_tuple_GCConfig_0(
    f: *const __Cr_function_fn_9bdde,
    args: *mut tuple_GCConfig,
    p3: integer_sequence_usize_0,
) {
    __Cr_function_fn_9bdde::call(f, *get_0_GCConfig_1102(args));
}

pub unsafe fn ApplyImpl_function_fn_ref_tuple_f64_0(
    f: *const __Cr_function_fn_0d7c3,
    args: *mut tuple_f64,
    p3: integer_sequence_usize_0,
) {
    __Cr_function_fn_0d7c3::call(f, *get_0_f64_1102(args));
}

pub unsafe fn ApplyImpl_function_fn_ref_85c1(
    f: *const __Cr_function_fn_d6036,
    args: *mut tuple_122e,
    p3: integer_sequence_usize_0_1,
) {
    __Cr_function_fn_d6036::call(f, unique_ptr_IdleTask::new(get_0_5180(args)), get_1_0688(args));
}

pub unsafe fn ApplyImpl_function_fn_ref_3e95(
    f: *const __Cr_function_fn_83133,
    args: *mut tuple_unique_ptr_Task_e724,
    p3: integer_sequence_usize_0_1,
) {
    __Cr_function_fn_83133::call(f, __Cr_unique_ptr_Task_abff1::new(get_0_7912(args)), get_1_f7aa(args));
}

pub unsafe fn ApplyImpl_function_fn_ref_e755(
    f: *const __Cr_function_fn_5b4b3,
    args: *mut tuple_unique_ptr_Task_cb6d,
    p3: integer_sequence_usize_0_1_2,
) {
    __Cr_function_fn_5b4b3::call(
        f,
        __Cr_unique_ptr_Task_abff1::new(get_0_470f(args)),
        *get_1_d87c(args),
        get_2_d9c6(args),
    );
}

pub unsafe fn ApplyImpl_function_fn_ref_tuple_usize_0(
    f: *const __Cr_function_fn_af1d5,
    args: *mut tuple_usize,
    p3: integer_sequence_usize_0,
) {
    __Cr_function_fn_af1d5::call(f, *get_0_usize(args));
}

pub unsafe fn internal_ApplyImpl_function_fn_ref_tuple_Node_ptr_0_function_fn_ref_tuple_Node_ptr_ref_integer_sequ_e5f03(
    f: *const __Cr_function_fn_93622,
    args: *mut tuple_Node_ptr,
    p3: integer_sequence_usize_0,
) {
    __Cr_function_fn_93622::call(f, *get_0_Node_ptr_1102(args));
}

pub unsafe fn ApplyImpl_function_fn_ref_c663(
    f: *const __Cr_function_fn_e17d7,
    args: *mut tuple_Node_ptr_Node_ptr,
    p3: integer_sequence_usize_0_1,
) {
    __Cr_function_fn_e17d7::call(f, *get_0_Node_ptr_Node_ptr_1102(args), *get_1_Node_ptr_Node_ptr_1102(args));
}

pub unsafe fn ApplyImpl_function_fn_ref_d852(
    f: *const __Cr_function_fn_8b189,
    args: *mut tuple_Node_ptr_Node_ptr_u32,
    p3: integer_sequence_usize_0_1_2,
) {
    __Cr_function_fn_8b189::call(
        f,
        *get_0_Node_ptr_Node_ptr_u32_1102(args),
        *get_1_Node_ptr_Node_ptr_u32_1102(args),
        *get_2_Node_ptr_Node_ptr_u32_1102(args),
    );
}

pub unsafe fn ApplyImpl_function_fn_ref_bbe7(
    f: *const __Cr_function_fn_28431,
    args: *mut tuple_Node_ptr_458a,
    p3: integer_sequence_usize_0_1_2_3,
) {
    __Cr_function_fn_28431::call(
        f,
        *get_0_Node_ptr_2148(args),
        *get_1_Node_ptr_75e1(args),
        *get_2_Node_ptr_bec5(args),
        *get_3_Node_ptr_3522(args),
    );
}

// Apply the function to a tuple of arguments.
pub unsafe fn Apply_function_fn_ref_62cf(f: *const __Cr_function_fn_32119, args: *mut tuple_Isolate_ptr) -> bool {
    ApplyImpl_function_fn_ref_0d26(f, args, rt::zeroed!(integer_sequence_usize_0))
}

pub unsafe fn Apply_function_fn_ref_e862(f: *const __Cr_function_fn_0dc22, args: *mut tuple_FunctionRef_fn) -> bool {
    ApplyImpl_function_fn_ref_01ea(f, args, rt::zeroed!(integer_sequence_usize_0))
}

pub unsafe fn internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_88694(
    f: *const __Cr_function_fn_19cb2,
    args: tuple,
) -> *const i8 {
    internal_ApplyImpl_function_fn_ref_tuple_function_fn_ref_tuple_ref_integer_sequence_usiz_41cca(
        f,
        args,
        rt::zeroed!(integer_sequence_usize),
    )
}

pub unsafe fn internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_2cd3c(
    f: *const __Cr_function_fn_1b0d8,
    args: tuple,
) -> optional_EmbedderStackState {
    internal_ApplyImpl_function_fn_ref_tuple_function_fn_ref_tuple_ref_integer_sequence_usiz_047d4(
        f,
        args,
        rt::zeroed!(integer_sequence_usize),
    )
}

pub unsafe fn internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_ff629(
    f: *const __Cr_function_fn_c3995,
    args: tuple,
) -> optional_i32 {
    internal_ApplyImpl_function_fn_ref_tuple_function_fn_ref_tuple_ref_integer_sequence_usiz_9b959(
        f,
        args,
        rt::zeroed!(integer_sequence_usize),
    )
}

pub unsafe fn internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_5d871(
    f: *const __Cr_function_fn_44e11,
    args: tuple,
) -> usize {
    internal_ApplyImpl_function_fn_ref_tuple_function_fn_ref_tuple_ref_integer_sequence_usiz_23bcd(
        f,
        args,
        rt::zeroed!(integer_sequence_usize),
    )
}

pub unsafe fn Apply_function_fn_ref_5f65(
    f: *const __Cr_function_fn_ccfbc,
    args: *mut tuple_Isolate_ptr_Local_Object,
) -> Maybe_bool {
    ApplyImpl_function_fn_ref_3e52(f, args, rt::zeroed!(integer_sequence_usize_0_1))
}

pub unsafe fn Apply_function_fn_ref_5b86(
    f: *const __Cr_function_fn_1027a,
    args: *mut tuple_Isolate_ptr_8b82,
) -> Maybe_u32 {
    ApplyImpl_function_fn_ref_61e0(f, args, rt::zeroed!(integer_sequence_usize_0_1))
}

pub unsafe fn Apply_function_fn_ref_dec5(
    f: *const __Cr_function_fn_96194,
    args: *mut tuple_Isolate_ptr,
) -> MaybeLocal_Object {
    ApplyImpl_function_fn_ref_61d9(f, args, rt::zeroed!(integer_sequence_usize_0))
}

pub unsafe fn Apply_function_fn_ref_0c6c(
    f: *const __Cr_function_fn_3eedd,
    args: *mut tuple_Isolate_ptr_u32,
) -> MaybeLocal_SharedArrayBuffer {
    ApplyImpl_function_fn_ref_0884(f, args, rt::zeroed!(integer_sequence_usize_0_1))
}

pub unsafe fn internal_Apply_function_fn_ref_tuple_Node_ptr_function_fn_ref_tuple_Node_ptr_ref_440_b930f(
    f: *const __Cr_function_fn_f1fea,
    args: *mut tuple_Node_ptr,
) -> Reduction {
    internal_ApplyImpl_function_fn_ref_tuple_Node_ptr_0_function_fn_ref_tuple_Node_ptr_ref_integer_sequ_5dc27(
        f,
        args,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

pub unsafe fn internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_04f62(
    f: *const __Cr_function_fn_d0930,
    args: tuple,
) {
    internal_ApplyImpl_function_fn_ref_tuple_function_fn_ref_tuple_ref_integer_sequence_usiz_4da23(
        f,
        args,
        rt::zeroed!(integer_sequence_usize),
    );
}

pub unsafe fn Apply_function_fn_ref_015c(f: *const __Cr_function_fn_8dcd8, args: *mut tuple_EmbedderStackState) {
    ApplyImpl_function_fn_ref_7c99(f, args, rt::zeroed!(integer_sequence_usize_0));
}

pub unsafe fn Apply_function_fn_ref_tuple_GCConfig(f: *const __Cr_function_fn_9bdde, args: *mut tuple_GCConfig) {
    ApplyImpl_function_fn_ref_tuple_GCConfig_0(f, args, rt::zeroed!(integer_sequence_usize_0));
}

pub unsafe fn Apply_function_fn_ref_tuple_f64(f: *const __Cr_function_fn_0d7c3, args: *mut tuple_f64) {
    ApplyImpl_function_fn_ref_tuple_f64_0(f, args, rt::zeroed!(integer_sequence_usize_0));
}

pub unsafe fn Apply_function_fn_ref_8581(f: *const __Cr_function_fn_d6036, args: *mut tuple_122e) {
    ApplyImpl_function_fn_ref_85c1(f, args, rt::zeroed!(integer_sequence_usize_0_1));
}

pub unsafe fn Apply_function_fn_ref_35be(f: *const __Cr_function_fn_83133, args: *mut tuple_unique_ptr_Task_e724) {
    ApplyImpl_function_fn_ref_3e95(f, args, rt::zeroed!(integer_sequence_usize_0_1));
}

pub unsafe fn Apply_function_fn_ref_6ba3(f: *const __Cr_function_fn_5b4b3, args: *mut tuple_unique_ptr_Task_cb6d) {
    ApplyImpl_function_fn_ref_e755(f, args, rt::zeroed!(integer_sequence_usize_0_1_2));
}

pub unsafe fn Apply_function_fn_ref_tuple_usize(f: *const __Cr_function_fn_af1d5, args: *mut tuple_usize) {
    ApplyImpl_function_fn_ref_tuple_usize_0(f, args, rt::zeroed!(integer_sequence_usize_0));
}

pub unsafe fn internal_Apply_function_fn_ref_tuple_Node_ptr_function_fn_ref_tuple_Node_ptr_ref_440_1510d(
    f: *const __Cr_function_fn_93622,
    args: *mut tuple_Node_ptr,
) {
    internal_ApplyImpl_function_fn_ref_tuple_Node_ptr_0_function_fn_ref_tuple_Node_ptr_ref_integer_sequ_e5f03(
        f,
        args,
        rt::zeroed!(integer_sequence_usize_0),
    );
}

pub unsafe fn Apply_function_fn_ref_698d(f: *const __Cr_function_fn_e17d7, args: *mut tuple_Node_ptr_Node_ptr) {
    ApplyImpl_function_fn_ref_c663(f, args, rt::zeroed!(integer_sequence_usize_0_1));
}

pub unsafe fn Apply_function_fn_ref_28fd(f: *const __Cr_function_fn_8b189, args: *mut tuple_Node_ptr_Node_ptr_u32) {
    ApplyImpl_function_fn_ref_d852(f, args, rt::zeroed!(integer_sequence_usize_0_1_2));
}

pub unsafe fn Apply_function_fn_ref_d2db(f: *const __Cr_function_fn_28431, args: *mut tuple_Node_ptr_458a) {
    ApplyImpl_function_fn_ref_bbe7(f, args, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Function_fn_27f47 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Function_fn_7a8b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Function_fn_64065 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Function_fn_9514a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Function_fn_e86e0 {
    pub _empty: u8,
}
