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

use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_maybe::Maybe;
use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_function_fn_0dc22, __Cr_function_fn_1027a, __Cr_function_fn_28431,
    __Cr_function_fn_3eedd, __Cr_function_fn_5b4b3, __Cr_function_fn_83133, __Cr_function_fn_8b189,
    __Cr_function_fn_ccfbc, __Cr_function_fn_d0930, __Cr_function_fn_d6036, __Cr_function_fn_e17d7, __policy_storage,
};
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_IdleTask};
use crate::lib::__utility::integer_sequence::{
    __Cr_integer_sequence_6d1a1, __Cr_integer_sequence_9525d, __Cr_integer_sequence_b4991, __Cr_integer_sequence_b668b,
    integer_sequence_usize_0,
};
use crate::lib::tuple::{
    __Cr_get_T_1102_891b9, __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_122e, tuple_FunctionRef_fn,
    tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_u32, tuple_Node_ptr_458a,
    tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr_u32, tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_e724,
};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::tuple::{
    get_0_470f, get_0_5180, get_0_7912, get_0_Isolate_ptr_7475, get_0_Isolate_ptr_Local_Object_1102,
    get_0_Isolate_ptr_u32_1102, get_0_Node_ptr_2148, get_0_Node_ptr_Node_ptr_1102, get_0_Node_ptr_Node_ptr_u32_1102,
    get_1_0688, get_1_Isolate_ptr_9398, get_1_Isolate_ptr_Local_Object_1102, get_1_Isolate_ptr_u32_1102,
    get_1_Node_ptr_75e1, get_1_Node_ptr_Node_ptr_1102, get_1_Node_ptr_Node_ptr_u32_1102, get_1_d87c, get_1_f7aa,
    get_2_Node_ptr_Node_ptr_u32_1102, get_2_Node_ptr_bec5, get_2_d9c6, get_3_Node_ptr_3522,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::NativeArray_u32;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::RelationToSourceReference;

/// This specialization is used when RawContainer is a native array type.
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

pub unsafe fn ApplyImpl_function_fn_ref_01ea(
    f: *const __Cr_function_fn_0dc22,
    args: *mut tuple_FunctionRef_fn,
    p3: integer_sequence_usize_0,
) -> bool {
    __Cr_function_fn_0dc22::__Cr_call_T_const_bc355(
        f,
        *__Cr_get_T_1102_891b9::<FunctionRef<unsafe fn(usize) -> bool>>(args),
    )
}

pub unsafe fn ApplyImpl_function_fn_ref_3e52(
    f: *const __Cr_function_fn_ccfbc,
    args: *mut tuple_Isolate_ptr_Local_Object,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> Maybe<bool> {
    __Cr_function_fn_ccfbc::__Cr_call_T_T_const_7d45f(
        f,
        *get_0_Isolate_ptr_Local_Object_1102(args),
        *get_1_Isolate_ptr_Local_Object_1102(args),
    )
}

pub unsafe fn ApplyImpl_function_fn_ref_61e0(
    f: *const __Cr_function_fn_1027a,
    args: *mut tuple_Isolate_ptr_8b82,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> Maybe<u32> {
    __Cr_function_fn_1027a::__Cr_call_T_T_const_7d45f(f, *get_0_Isolate_ptr_7475(args), *get_1_Isolate_ptr_9398(args))
}

pub unsafe fn ApplyImpl_function_fn_ref_0884(
    f: *const __Cr_function_fn_3eedd,
    args: *mut tuple_Isolate_ptr_u32,
    p3: __Cr_integer_sequence_9525d<usize>,
) -> MaybeLocal<SharedArrayBuffer> {
    __Cr_function_fn_3eedd::__Cr_call_T_T_const_041fd(
        f,
        *get_0_Isolate_ptr_u32_1102(args),
        *get_1_Isolate_ptr_u32_1102(args),
    )
}

pub unsafe fn ApplyImpl_function_fn_ref_tuple(
    f: *const __Cr_function_fn_d0930,
    args: __Cr_tuple_ae173,
    p3: __Cr_integer_sequence_b4991<usize>,
) {
    __Cr_function_fn_d0930::call(f);
}

pub unsafe fn ApplyImpl_function_fn_ref_tuple_GCConfig_0(
    f: *const __Cr_function_703b7<*const __policy_storage, *mut GCConfig>,
    args: *mut __Cr_tuple_39ed7<GCConfig>,
    p3: integer_sequence_usize_0,
) {
    __Cr_function_703b7::<*const __policy_storage, *mut GCConfig>::__Cr_call_T_const_031c3(
        f,
        *__Cr_get_T_1102_891b9::<GCConfig>(args),
    );
}

pub unsafe fn ApplyImpl_function_fn_ref_85c1(
    f: *const __Cr_function_fn_d6036,
    args: *mut tuple_122e,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    __Cr_function_fn_d6036::call_SourceLocation_ref(f, unique_ptr_IdleTask::new(get_0_5180(args)), get_1_0688(args));
}

pub unsafe fn ApplyImpl_function_fn_ref_3e95(
    f: *const __Cr_function_fn_83133,
    args: *mut tuple_unique_ptr_Task_e724,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    __Cr_function_fn_83133::call_SourceLocation_ref(
        f,
        __Cr_unique_ptr_Task_abff1::new(get_0_7912(args)),
        get_1_f7aa(args),
    );
}

pub unsafe fn ApplyImpl_function_fn_ref_e755(
    f: *const __Cr_function_fn_5b4b3,
    args: *mut tuple_unique_ptr_Task_cb6d,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    __Cr_function_fn_5b4b3::call_unique_ptr_Task(
        f,
        __Cr_unique_ptr_Task_abff1::new(get_0_470f(args)),
        *get_1_d87c(args),
        get_2_d9c6(args),
    );
}

pub unsafe fn ApplyImpl_function_fn_ref_c663(
    f: *const __Cr_function_fn_e17d7,
    args: *mut tuple_Node_ptr_Node_ptr,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    __Cr_function_fn_e17d7::__Cr_call_T_T_const_0e045(
        f,
        *get_0_Node_ptr_Node_ptr_1102(args),
        *get_1_Node_ptr_Node_ptr_1102(args),
    );
}

pub unsafe fn ApplyImpl_function_fn_ref_d852(
    f: *const __Cr_function_fn_8b189,
    args: *mut tuple_Node_ptr_Node_ptr_u32,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    __Cr_function_fn_8b189::__Cr_call_T_T_T_const_53249(
        f,
        *get_0_Node_ptr_Node_ptr_u32_1102(args),
        *get_1_Node_ptr_Node_ptr_u32_1102(args),
        *get_2_Node_ptr_Node_ptr_u32_1102(args),
    );
}

pub unsafe fn ApplyImpl_function_fn_ref_bbe7(
    f: *const __Cr_function_fn_28431,
    args: *mut tuple_Node_ptr_458a,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    __Cr_function_fn_28431::call(
        f,
        *get_0_Node_ptr_2148(args),
        *get_1_Node_ptr_75e1(args),
        *get_2_Node_ptr_bec5(args),
        *get_3_Node_ptr_3522(args),
    );
}

/// Apply the function to a tuple of arguments.
pub unsafe fn Apply_function_fn_ref_e862(f: *const __Cr_function_fn_0dc22, args: *mut tuple_FunctionRef_fn) -> bool {
    ApplyImpl_function_fn_ref_01ea(f, args, rt::zeroed!(integer_sequence_usize_0))
}

pub unsafe fn Apply_function_fn_ref_5f65(
    f: *const __Cr_function_fn_ccfbc,
    args: *mut tuple_Isolate_ptr_Local_Object,
) -> Maybe<bool> {
    ApplyImpl_function_fn_ref_3e52(f, args, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

pub unsafe fn Apply_function_fn_ref_5b86(
    f: *const __Cr_function_fn_1027a,
    args: *mut tuple_Isolate_ptr_8b82,
) -> Maybe<u32> {
    ApplyImpl_function_fn_ref_61e0(f, args, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

pub unsafe fn Apply_function_fn_ref_0c6c(
    f: *const __Cr_function_fn_3eedd,
    args: *mut tuple_Isolate_ptr_u32,
) -> MaybeLocal<SharedArrayBuffer> {
    ApplyImpl_function_fn_ref_0884(f, args, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

pub unsafe fn Apply_function_fn_ref_tuple(f: *const __Cr_function_fn_d0930, args: __Cr_tuple_ae173) {
    ApplyImpl_function_fn_ref_tuple(f, args, rt::zeroed!(__Cr_integer_sequence_b4991<usize>));
}

pub unsafe fn Apply_function_fn_ref_tuple_GCConfig(
    f: *const __Cr_function_703b7<*const __policy_storage, *mut GCConfig>,
    args: *mut __Cr_tuple_39ed7<GCConfig>,
) {
    ApplyImpl_function_fn_ref_tuple_GCConfig_0(f, args, rt::zeroed!(integer_sequence_usize_0));
}

pub unsafe fn Apply_function_fn_ref_8581(f: *const __Cr_function_fn_d6036, args: *mut tuple_122e) {
    ApplyImpl_function_fn_ref_85c1(f, args, rt::zeroed!(__Cr_integer_sequence_9525d<usize>));
}

pub unsafe fn Apply_function_fn_ref_35be(f: *const __Cr_function_fn_83133, args: *mut tuple_unique_ptr_Task_e724) {
    ApplyImpl_function_fn_ref_3e95(f, args, rt::zeroed!(__Cr_integer_sequence_9525d<usize>));
}

pub unsafe fn Apply_function_fn_ref_6ba3(f: *const __Cr_function_fn_5b4b3, args: *mut tuple_unique_ptr_Task_cb6d) {
    ApplyImpl_function_fn_ref_e755(f, args, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

pub unsafe fn Apply_function_fn_ref_698d(f: *const __Cr_function_fn_e17d7, args: *mut tuple_Node_ptr_Node_ptr) {
    ApplyImpl_function_fn_ref_c663(f, args, rt::zeroed!(__Cr_integer_sequence_9525d<usize>));
}

pub unsafe fn Apply_function_fn_ref_28fd(f: *const __Cr_function_fn_8b189, args: *mut tuple_Node_ptr_Node_ptr_u32) {
    ApplyImpl_function_fn_ref_d852(f, args, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

pub unsafe fn Apply_function_fn_ref_d2db(f: *const __Cr_function_fn_28431, args: *mut tuple_Node_ptr_458a) {
    ApplyImpl_function_fn_ref_bbe7(f, args, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}
