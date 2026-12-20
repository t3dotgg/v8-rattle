// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h

use crate::test_::unittests::copies::include::v8_internal::StrongRootAllocator___list_node_usize_void_ptr;
use crate::test_::unittests::copies::lib::__memory::allocator::{
    __Cr_allocator_Lambda_20cc3, __Cr_allocator_Lambda_487b5, __Cr_allocator_Lambda_790e4, __Cr_allocator_Lambda_81981,
    __Cr_allocator_Lambda_8a9e9, __Cr_allocator_Lambda_90fbc, __Cr_allocator_Lambda_9a196, __Cr_allocator_Lambda_abe67,
    __Cr_allocator_Lambda_c4585, __Cr_allocator_Lambda_d9188, __Cr_allocator_Lambda_e9ee4, __Cr_allocator_Lambda_fa120,
    __Cr_allocator_Lambda_fb430, __Cr_allocator_Lambda_fea2d, __Cr_allocator_MockTaskRunner_70191,
    __Cr_allocator_MockTaskRunner_78e73, __Cr_allocator_MockTaskRunner_dc469, __Cr_allocator_MockTaskRunner_f73bf,
    __Cr_allocator_OnceAction_fn_01d1c, __Cr_allocator_OnceAction_fn_12dd2, __Cr_allocator_OnceAction_fn_545b0,
    __Cr_allocator_OnceAction_fn_55b5d, __Cr_allocator_OnceAction_fn_8c7c9, __Cr_allocator_OnceAction_fn_9b26a,
    __Cr_allocator_OnceAction_fn_9d6ef, __Cr_allocator_OnceAction_fn_c1490, __Cr_allocator_TestResolver_5deff,
    __Cr_allocator_TestResolver_e0773, __Cr_allocator_TestResolver_fa028, allocator_046f, allocator_0b87,
    allocator_0c7a, allocator_17cc, allocator_1844, allocator_1ae5, allocator_1d39, allocator_208e, allocator_2191,
    allocator_2245, allocator_2638, allocator_2903, allocator_2d38, allocator_2d86, allocator_3b40, allocator_3cba,
    allocator_45a4, allocator_4941, allocator_4abd, allocator_4c58, allocator_514c, allocator_5206, allocator_5221,
    allocator_5460, allocator_5bcc, allocator_60f0, allocator_6132, allocator_6304, allocator_641b, allocator_6712,
    allocator_6aba, allocator_6b8a, allocator_6e22, allocator_750f, allocator_767c, allocator_7986, allocator_822b,
    allocator_8335, allocator_8b79, allocator_92fa, allocator_9669, allocator_9aa3, allocator_9c8f, allocator_9f39,
    allocator_CompileResolver, allocator_DeleteCounter, allocator_DeleteNative, allocator_EmptyResolver,
    allocator_MetricsRecorder, allocator_MockForegroundTaskRunner, allocator_OnceImpl_usize,
    allocator_WithSharedManagedTag, allocator___list_node_CopyableAny_void_ptr, allocator___list_node_i32_void_ptr,
    allocator___list_node_tuple_i8_void_ptr, allocator_a283, allocator_af17, allocator_b431, allocator_b53f,
    allocator_b5bf, allocator_baf7, allocator_be29, allocator_be62, allocator_bf8c, allocator_c329, allocator_c6eb,
    allocator_c8d9, allocator_d2f0, allocator_d865, allocator_dd0b, allocator_df2f, allocator_e2ac, allocator_e963,
    allocator_eeef, allocator_f0f8, allocator_f212, allocator_f5e3, allocator_fdb8, allocator_tuple_ParameterType_i32,
    allocator_tuple_ValueType_SharedFlag, allocator_tuple_ValueType_bool_SharedFlag, allocator_tuple_bool_bool,
    allocator_tuple_i32_TestCaseData,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_f1b3_cf1b3, allocator_traits_02c3, allocator_traits_056b, allocator_traits_139a,
    allocator_traits_1673, allocator_traits_16b3, allocator_traits_1e05, allocator_traits_233c, allocator_traits_2887,
    allocator_traits_2bea, allocator_traits_31a6, allocator_traits_3432, allocator_traits_37a4, allocator_traits_3816,
    allocator_traits_39c4, allocator_traits_3aa8, allocator_traits_3b36, allocator_traits_402f, allocator_traits_40c9,
    allocator_traits_442b, allocator_traits_4989, allocator_traits_4c40, allocator_traits_4cf6, allocator_traits_4ef9,
    allocator_traits_4f5f, allocator_traits_525b, allocator_traits_5387, allocator_traits_54bc, allocator_traits_5961,
    allocator_traits_5b9b, allocator_traits_5ed0, allocator_traits_5f1b, allocator_traits_6373, allocator_traits_6563,
    allocator_traits_6824, allocator_traits_691e, allocator_traits_6f41, allocator_traits_76c6, allocator_traits_797b,
    allocator_traits_7d93, allocator_traits_819a, allocator_traits_8403, allocator_traits_8600, allocator_traits_8c77,
    allocator_traits_92be, allocator_traits_9393, allocator_traits_a8cc, allocator_traits_b14a, allocator_traits_b4df,
    allocator_traits_b4f9, allocator_traits_b6f3, allocator_traits_b894, allocator_traits_b9f6, allocator_traits_bc3b,
    allocator_traits_c27a, allocator_traits_c2ce, allocator_traits_c451, allocator_traits_d0ed, allocator_traits_d0fa,
    allocator_traits_d584, allocator_traits_dc1e, allocator_traits_ddd8, allocator_traits_e009, allocator_traits_ea18,
    allocator_traits_ecc9, allocator_traits_ed03, allocator_traits_edd2, allocator_traits_f7d1,
};
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
    __shared_ptr_emplace_1b76, __shared_ptr_emplace_2e6a, __shared_ptr_emplace_33cf, __shared_ptr_emplace_4d27,
    __shared_ptr_emplace_5a6a, __shared_ptr_emplace_88de, __shared_ptr_emplace_8bbb, __shared_ptr_emplace_9193,
    __shared_ptr_emplace_CompileResolver_b6fb, __shared_ptr_emplace_DeleteCounter_22f4,
    __shared_ptr_emplace_DeleteNative_c9db, __shared_ptr_emplace_EmptyResolver_1b3a,
    __shared_ptr_emplace_MetricsRecorder_be78, __shared_ptr_emplace_MockTaskRunner_605d,
    __shared_ptr_emplace_MockTaskRunner_68a3, __shared_ptr_emplace_MockTaskRunner_a44e,
    __shared_ptr_emplace_MockTaskRunner_f6a6, __shared_ptr_emplace_OnceAction_fn_1cdc,
    __shared_ptr_emplace_OnceAction_fn_1e17, __shared_ptr_emplace_OnceAction_fn_3e31,
    __shared_ptr_emplace_OnceAction_fn_61c0, __shared_ptr_emplace_OnceAction_fn_6654,
    __shared_ptr_emplace_OnceAction_fn_c866, __shared_ptr_emplace_OnceAction_fn_d780,
    __shared_ptr_emplace_OnceAction_fn_e0c9, __shared_ptr_emplace_OnceImpl_usize_97bf,
    __shared_ptr_emplace_TestResolver_8383, __shared_ptr_emplace_TestResolver_86cc,
    __shared_ptr_emplace_TestResolver_e693, __shared_ptr_emplace_b5db, __shared_ptr_emplace_e102,
    __shared_ptr_emplace_f34a, __shared_ptr_emplace_tuple_bool_bool_299d,
};
use crate::test_::unittests::copies::lib::list::{
    __list_node_261e, __list_node_3656, __list_node_3af6, __list_node_4eab, __list_node_6b16, __list_node_6e62,
    __list_node_CopyableAny_void_ptr, __list_node_ElementOfImplCorpusType_void_ptr,
    __list_node_JumpTablePatcher_void_ptr, __list_node_JumpTableRunner_void_ptr,
    __list_node_ThreadWithNewIsolate_void_ptr, __list_node_a585, __list_node_ba5d, __list_node_cdb3, __list_node_df83,
    __list_node_ff9f, __list_node_i32_void_ptr, __list_node_tuple_i8_void_ptr, __list_node_usize_void_ptr,
};
use crate::test_::unittests::copies::src::zone::zone_allocator::{
    RecyclingZoneAllocator___list_node_i32_void_ptr, ZoneAllocator___list_node_i32_void_ptr,
};

// Helper class to allocate memory using an Allocator in an exception safe
// manner.
//
// The intended usage of this class is as follows:
//
// 0
// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
// 2     do_some_initialization_that_may_throw(guard.__get());
// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
// 4
//
// If line (2) throws an exception during initialization of the memory, the
// guard's destructor will be called, and the memory will be released using
// Allocator deallocation. Otherwise, we release the memory from the guard on
// line (3) in an operation that can't throw -- after that, the guard is not
// responsible for the memory anymore.
//
// This is similar to a unique_ptr, except it's easier to use with a
// custom allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_7230 {
    pub __alloc_: allocator___list_node_CopyableAny_void_ptr,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_CopyableAny_void_ptr,
}

impl rt::Destroy for __allocation_guard_7230 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7230) { __allocation_guard_7230::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_a7c7 {
    pub __alloc_: allocator_dd0b,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_ElementOfImplCorpusType_void_ptr,
}

impl rt::Destroy for __allocation_guard_a7c7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_a7c7) { __allocation_guard_a7c7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_3283 {
    pub __alloc_: allocator___list_node_i32_void_ptr,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_i32_void_ptr,
}

impl rt::Destroy for __allocation_guard_3283 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3283) { __allocation_guard_3283::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_165c {
    pub __alloc_: allocator_5206,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_261e,
}

impl rt::Destroy for __allocation_guard_165c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_165c) { __allocation_guard_165c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_1142 {
    pub __alloc_: allocator___list_node_tuple_i8_void_ptr,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_tuple_i8_void_ptr,
}

impl rt::Destroy for __allocation_guard_1142 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1142) { __allocation_guard_1142::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_8fba {
    pub __alloc_: allocator_2903,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_6b16,
}

impl rt::Destroy for __allocation_guard_8fba {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8fba) { __allocation_guard_8fba::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_6d82 {
    pub __alloc_: allocator_6b8a,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_ba5d,
}

impl rt::Destroy for __allocation_guard_6d82 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6d82) { __allocation_guard_6d82::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_acb5 {
    pub __alloc_: allocator_92fa,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_4eab,
}

impl rt::Destroy for __allocation_guard_acb5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_acb5) { __allocation_guard_acb5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_3035 {
    pub __alloc_: allocator_bf8c,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_df83,
}

impl rt::Destroy for __allocation_guard_3035 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3035) { __allocation_guard_3035::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_7665 {
    pub __alloc_: allocator_822b,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_3af6,
}

impl rt::Destroy for __allocation_guard_7665 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7665) { __allocation_guard_7665::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_6426 {
    pub __alloc_: allocator_0b87,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_3656,
}

impl rt::Destroy for __allocation_guard_6426 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6426) { __allocation_guard_6426::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_dd9d {
    pub __alloc_: allocator_5221,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_ff9f,
}

impl rt::Destroy for __allocation_guard_dd9d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_dd9d) { __allocation_guard_dd9d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_ef5a {
    pub __alloc_: allocator_6304,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_6e62,
}

impl rt::Destroy for __allocation_guard_ef5a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ef5a) { __allocation_guard_ef5a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_ea28 {
    pub __alloc_: allocator_2d38,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_a585,
}

impl rt::Destroy for __allocation_guard_ea28 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ea28) { __allocation_guard_ea28::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_700b {
    pub __alloc_: allocator_514c,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_cdb3,
}

impl rt::Destroy for __allocation_guard_700b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_700b) { __allocation_guard_700b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_0d25 {
    pub __alloc_: allocator_750f,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_JumpTablePatcher_void_ptr,
}

impl rt::Destroy for __allocation_guard_0d25 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_0d25) { __allocation_guard_0d25::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_f4ef {
    pub __alloc_: allocator_be29,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_JumpTableRunner_void_ptr,
}

impl rt::Destroy for __allocation_guard_f4ef {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_f4ef) { __allocation_guard_f4ef::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_fd03 {
    pub __alloc_: allocator_8b79,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_ThreadWithNewIsolate_void_ptr,
}

impl rt::Destroy for __allocation_guard_fd03 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_fd03) { __allocation_guard_fd03::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_2592 {
    pub __alloc_: allocator_5460,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
}

impl rt::Destroy for __allocation_guard_2592 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_2592) { __allocation_guard_2592::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_36f1 {
    pub __alloc_: allocator_9aa3,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
}

impl rt::Destroy for __allocation_guard_36f1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_36f1) { __allocation_guard_36f1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_f5bb {
    pub __alloc_: allocator_2638,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
}

impl rt::Destroy for __allocation_guard_f5bb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_f5bb) { __allocation_guard_f5bb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_60c0 {
    pub __alloc_: allocator_9c8f,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
}

impl rt::Destroy for __allocation_guard_60c0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_60c0) { __allocation_guard_60c0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_9742 {
    pub __alloc_: allocator_d865,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
}

impl rt::Destroy for __allocation_guard_9742 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_9742) { __allocation_guard_9742::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_6162 {
    pub __alloc_: allocator_af17,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
}

impl rt::Destroy for __allocation_guard_6162 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6162) { __allocation_guard_6162::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_67ea {
    pub __alloc_: allocator_f0f8,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
}

impl rt::Destroy for __allocation_guard_67ea {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_67ea) { __allocation_guard_67ea::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_5ef5 {
    pub __alloc_: allocator_2d86,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
}

impl rt::Destroy for __allocation_guard_5ef5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5ef5) { __allocation_guard_5ef5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_7103 {
    pub __alloc_: allocator_df2f,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
}

impl rt::Destroy for __allocation_guard_7103 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7103) { __allocation_guard_7103::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_e588 {
    pub __alloc_: allocator_d2f0,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
}

impl rt::Destroy for __allocation_guard_e588 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_e588) { __allocation_guard_e588::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_8f5b {
    pub __alloc_: allocator_2245,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
}

impl rt::Destroy for __allocation_guard_8f5b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8f5b) { __allocation_guard_8f5b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_3a6e {
    pub __alloc_: allocator_3b40,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
}

impl rt::Destroy for __allocation_guard_3a6e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3a6e) { __allocation_guard_3a6e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_1390 {
    pub __alloc_: allocator_1d39,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
}

impl rt::Destroy for __allocation_guard_1390 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1390) { __allocation_guard_1390::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_ca2b {
    pub __alloc_: allocator_a283,
    pub __n_: usize,
    pub __ptr_: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
}

impl rt::Destroy for __allocation_guard_ca2b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ca2b) { __allocation_guard_ca2b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_dc65 {
    pub __alloc_: allocator_17cc,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_tuple_bool_bool_299d,
}

impl rt::Destroy for __allocation_guard_dc65 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_dc65) { __allocation_guard_dc65::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_5a9d {
    pub __alloc_: allocator_208e,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_1b76,
}

impl rt::Destroy for __allocation_guard_5a9d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5a9d) { __allocation_guard_5a9d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_2ebe {
    pub __alloc_: allocator_baf7,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_b5db,
}

impl rt::Destroy for __allocation_guard_2ebe {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_2ebe) { __allocation_guard_2ebe::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_721c {
    pub __alloc_: allocator_c6eb,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_4d27,
}

impl rt::Destroy for __allocation_guard_721c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_721c) { __allocation_guard_721c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_bddf {
    pub __alloc_: allocator_be62,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_8bbb,
}

impl rt::Destroy for __allocation_guard_bddf {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_bddf) { __allocation_guard_bddf::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_ad58 {
    pub __alloc_: allocator_0c7a,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_f34a,
}

impl rt::Destroy for __allocation_guard_ad58 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ad58) { __allocation_guard_ad58::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_83c1 {
    pub __alloc_: allocator_4abd,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_33cf,
}

impl rt::Destroy for __allocation_guard_83c1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_83c1) { __allocation_guard_83c1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_629d {
    pub __alloc_: allocator_6aba,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_9193,
}

impl rt::Destroy for __allocation_guard_629d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_629d) { __allocation_guard_629d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_3fd7 {
    pub __alloc_: allocator_046f,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_OnceAction_fn_61c0,
}

impl rt::Destroy for __allocation_guard_3fd7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3fd7) { __allocation_guard_3fd7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_5775 {
    pub __alloc_: allocator_6132,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_OnceAction_fn_3e31,
}

impl rt::Destroy for __allocation_guard_5775 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5775) { __allocation_guard_5775::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_f3a7 {
    pub __alloc_: allocator_eeef,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_OnceAction_fn_6654,
}

impl rt::Destroy for __allocation_guard_f3a7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_f3a7) { __allocation_guard_f3a7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_a0ea {
    pub __alloc_: allocator_1ae5,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_OnceAction_fn_e0c9,
}

impl rt::Destroy for __allocation_guard_a0ea {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_a0ea) { __allocation_guard_a0ea::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_c509 {
    pub __alloc_: allocator_7986,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_88de,
}

impl rt::Destroy for __allocation_guard_c509 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_c509) { __allocation_guard_c509::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_5fde {
    pub __alloc_: allocator_641b,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_OnceAction_fn_1cdc,
}

impl rt::Destroy for __allocation_guard_5fde {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5fde) { __allocation_guard_5fde::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_8683 {
    pub __alloc_: allocator_6e22,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_OnceAction_fn_c866,
}

impl rt::Destroy for __allocation_guard_8683 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8683) { __allocation_guard_8683::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_1e33 {
    pub __alloc_: allocator_b5bf,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_OnceAction_fn_d780,
}

impl rt::Destroy for __allocation_guard_1e33 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1e33) { __allocation_guard_1e33::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_5102 {
    pub __alloc_: allocator_767c,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_5a6a,
}

impl rt::Destroy for __allocation_guard_5102 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5102) { __allocation_guard_5102::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_1b70 {
    pub __alloc_: allocator_e2ac,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_OnceAction_fn_1e17,
}

impl rt::Destroy for __allocation_guard_1b70 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1b70) { __allocation_guard_1b70::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_02d3 {
    pub __alloc_: allocator_4c58,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_OnceImpl_usize_97bf,
}

impl rt::Destroy for __allocation_guard_02d3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_02d3) { __allocation_guard_02d3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_ddb3 {
    pub __alloc_: allocator_3cba,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_DeleteNative_c9db,
}

impl rt::Destroy for __allocation_guard_ddb3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ddb3) { __allocation_guard_ddb3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_f984 {
    pub __alloc_: allocator_fdb8,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_e102,
}

impl rt::Destroy for __allocation_guard_f984 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_f984) { __allocation_guard_f984::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_6f6c {
    pub __alloc_: allocator_5bcc,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_MockTaskRunner_f6a6,
}

impl rt::Destroy for __allocation_guard_6f6c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6f6c) { __allocation_guard_6f6c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_9072 {
    pub __alloc_: allocator_b431,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_DeleteCounter_22f4,
}

impl rt::Destroy for __allocation_guard_9072 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_9072) { __allocation_guard_9072::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_007f {
    pub __alloc_: allocator_45a4,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_2e6a,
}

impl rt::Destroy for __allocation_guard_007f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_007f) { __allocation_guard_007f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_7354 {
    pub __alloc_: allocator_b53f,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_MockTaskRunner_605d,
}

impl rt::Destroy for __allocation_guard_7354 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7354) { __allocation_guard_7354::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_a1df {
    pub __alloc_: allocator_f212,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_CompileResolver_b6fb,
}

impl rt::Destroy for __allocation_guard_a1df {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_a1df) { __allocation_guard_a1df::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_78d4 {
    pub __alloc_: allocator_9669,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_MockTaskRunner_a44e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_c7dc {
    pub __alloc_: allocator_f5e3,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_MockTaskRunner_68a3,
}

impl rt::Destroy for __allocation_guard_78d4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_78d4) { __allocation_guard_78d4::dtor(this) }
}

impl rt::Destroy for __allocation_guard_c7dc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_c7dc) { __allocation_guard_c7dc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_6f9e {
    pub __alloc_: allocator_1844,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_TestResolver_86cc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_bf4b {
    pub __alloc_: allocator_2191,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_TestResolver_e693,
}

impl rt::Destroy for __allocation_guard_6f9e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6f9e) { __allocation_guard_6f9e::dtor(this) }
}

impl rt::Destroy for __allocation_guard_bf4b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_bf4b) { __allocation_guard_bf4b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_7fe7 {
    pub __alloc_: allocator_c329,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_EmptyResolver_1b3a,
}

impl rt::Destroy for __allocation_guard_7fe7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7fe7) { __allocation_guard_7fe7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_a792 {
    pub __alloc_: allocator_8335,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_MetricsRecorder_be78,
}

impl rt::Destroy for __allocation_guard_a792 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_a792) { __allocation_guard_a792::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_11cd {
    pub __alloc_: allocator_6712,
    pub __n_: usize,
    pub __ptr_: *mut __shared_ptr_emplace_TestResolver_8383,
}

impl rt::Destroy for __allocation_guard_11cd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_11cd) { __allocation_guard_11cd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_ec0e {
    pub __alloc_: RecyclingZoneAllocator___list_node_i32_void_ptr,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_i32_void_ptr,
}

impl rt::Destroy for __allocation_guard_ec0e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ec0e) { __allocation_guard_ec0e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_5bc4 {
    pub __alloc_: StrongRootAllocator___list_node_usize_void_ptr,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_usize_void_ptr,
}

impl rt::Destroy for __allocation_guard_5bc4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5bc4) { __allocation_guard_5bc4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_ea27 {
    pub __alloc_: ZoneAllocator___list_node_i32_void_ptr,
    pub __n_: usize,
    pub __ptr_: *mut __list_node_i32_void_ptr,
}

impl __allocation_guard_7230 {
    #[inline]
    pub unsafe fn ctor_a74c(this: *mut Self, __alloc: allocator___list_node_CopyableAny_void_ptr, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_f7d1::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_a7c7 {
    #[inline]
    pub unsafe fn ctor_4025(this: *mut Self, __alloc: allocator_dd0b, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_5ed0::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_3283 {
    #[inline]
    pub unsafe fn ctor_1924(this: *mut Self, __alloc: allocator___list_node_i32_void_ptr, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_02c3::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_165c {
    #[inline]
    pub unsafe fn ctor_470d(this: *mut Self, __alloc: allocator_5206, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_ecc9::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_1142 {
    #[inline]
    pub unsafe fn ctor_27d0(this: *mut Self, __alloc: allocator___list_node_tuple_i8_void_ptr, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_39c4::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_8fba {
    #[inline]
    pub unsafe fn ctor_077d(this: *mut Self, __alloc: allocator_2903, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_b894::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_6d82 {
    #[inline]
    pub unsafe fn ctor_df65(this: *mut Self, __alloc: allocator_6b8a, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_819a::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_acb5 {
    #[inline]
    pub unsafe fn ctor_d931(this: *mut Self, __alloc: allocator_92fa, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_ddd8::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_3035 {
    #[inline]
    pub unsafe fn ctor_cb68(this: *mut Self, __alloc: allocator_bf8c, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_edd2::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_7665 {
    #[inline]
    pub unsafe fn ctor_23f4(this: *mut Self, __alloc: allocator_822b, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_a8cc::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_6426 {
    #[inline]
    pub unsafe fn ctor_6565(this: *mut Self, __alloc: allocator_0b87, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_ed03::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_dd9d {
    #[inline]
    pub unsafe fn ctor_3883(this: *mut Self, __alloc: allocator_5221, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = __Cr_allocator_traits_f1b3_cf1b3::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_ef5a {
    #[inline]
    pub unsafe fn ctor_8559(this: *mut Self, __alloc: allocator_6304, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_8600::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_ea28 {
    #[inline]
    pub unsafe fn ctor_0fa5(this: *mut Self, __alloc: allocator_2d38, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_e009::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_700b {
    #[inline]
    pub unsafe fn ctor_89de(this: *mut Self, __alloc: allocator_514c, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_8403::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_0d25 {
    #[inline]
    pub unsafe fn ctor_519a(this: *mut Self, __alloc: allocator_750f, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_6f41::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_f4ef {
    #[inline]
    pub unsafe fn ctor_3918(this: *mut Self, __alloc: allocator_be29, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_3b36::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_fd03 {
    #[inline]
    pub unsafe fn ctor_7eb2(this: *mut Self, __alloc: allocator_8b79, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_d584::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_2592 {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_9a196, __n: usize) {
        _ = allocator_5460::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_54bc::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_36f1 {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_c4585, __n: usize) {
        _ = allocator_9aa3::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_5961::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_f5bb {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_20cc3, __n: usize) {
        _ = allocator_2638::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_c451::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_60c0 {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_487b5, __n: usize) {
        _ = allocator_9c8f::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_b6f3::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_9742 {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_8a9e9, __n: usize) {
        _ = allocator_d865::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_d0ed::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_6162 {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_90fbc, __n: usize) {
        _ = allocator_af17::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_ea18::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_67ea {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_abe67, __n: usize) {
        _ = allocator_f0f8::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_797b::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_5ef5 {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_fea2d, __n: usize) {
        _ = allocator_2d86::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_b9f6::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_7103 {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_81981, __n: usize) {
        _ = allocator_df2f::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_dc1e::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_e588 {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_e9ee4, __n: usize) {
        _ = allocator_d2f0::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_8c77::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_8f5b {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_790e4, __n: usize) {
        _ = allocator_2245::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_76c6::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_3a6e {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_d9188, __n: usize) {
        _ = allocator_3b40::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_691e::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_1390 {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_fb430, __n: usize) {
        _ = allocator_1d39::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_3432::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_ca2b {
    #[inline]
    pub unsafe fn ctor_allocator_Lambda(this: *mut Self, __alloc: __Cr_allocator_Lambda_fa120, __n: usize) {
        _ = allocator_a283::new_Lambda(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_6563::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_dc65 {
    #[inline]
    pub unsafe fn ctor_allocator_tuple_bool_bool(this: *mut Self, __alloc: allocator_tuple_bool_bool, __n: usize) {
        _ = allocator_17cc::new_tuple_bool_bool(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_b4f9::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_5a9d {
    #[inline]
    pub unsafe fn ctor_allocator_tuple_i32_TestCaseData(
        this: *mut Self,
        __alloc: allocator_tuple_i32_TestCaseData,
        __n: usize,
    ) {
        _ = allocator_208e::new_tuple_i32_TestCaseData(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_40c9::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_2ebe {
    #[inline]
    pub unsafe fn ctor_db5d(this: *mut Self, __alloc: allocator_c8d9, __n: usize) {
        _ = allocator_baf7::new_a349(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_233c::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_721c {
    #[inline]
    pub unsafe fn ctor_09f4(this: *mut Self, __alloc: allocator_60f0, __n: usize) {
        _ = allocator_c6eb::new_c2c6(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_402f::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_bddf {
    #[inline]
    pub unsafe fn ctor_0164(this: *mut Self, __alloc: allocator_9f39, __n: usize) {
        _ = allocator_be62::new_ee30(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_6373::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_ad58 {
    #[inline]
    pub unsafe fn ctor_48d5(this: *mut Self, __alloc: allocator_tuple_ParameterType_i32, __n: usize) {
        _ = allocator_0c7a::new_tuple_ParameterType_i32(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_bc3b::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_83c1 {
    #[inline]
    pub unsafe fn ctor_1051(this: *mut Self, __alloc: allocator_tuple_ValueType_bool_SharedFlag, __n: usize) {
        _ = allocator_4abd::new_tuple_ValueType_bool_SharedFlag(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_b14a::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_629d {
    #[inline]
    pub unsafe fn ctor_5186(this: *mut Self, __alloc: allocator_tuple_ValueType_SharedFlag, __n: usize) {
        _ = allocator_6aba::new_tuple_ValueType_SharedFlag(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_31a6::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_3fd7 {
    #[inline]
    pub unsafe fn ctor_allocator_OnceAction_fn(
        this: *mut Self,
        __alloc: __Cr_allocator_OnceAction_fn_12dd2,
        __n: usize,
    ) {
        _ = allocator_046f::new_OnceAction_fn(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_4989::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_5775 {
    #[inline]
    pub unsafe fn ctor_allocator_OnceAction_fn(
        this: *mut Self,
        __alloc: __Cr_allocator_OnceAction_fn_01d1c,
        __n: usize,
    ) {
        _ = allocator_6132::new_OnceAction_fn(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_1673::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_f3a7 {
    #[inline]
    pub unsafe fn ctor_allocator_OnceAction_fn(
        this: *mut Self,
        __alloc: __Cr_allocator_OnceAction_fn_c1490,
        __n: usize,
    ) {
        _ = allocator_eeef::new_OnceAction_fn(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_5387::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_a0ea {
    #[inline]
    pub unsafe fn ctor_allocator_OnceAction_fn(
        this: *mut Self,
        __alloc: __Cr_allocator_OnceAction_fn_9d6ef,
        __n: usize,
    ) {
        _ = allocator_1ae5::new_OnceAction_fn(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_b4df::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_c509 {
    #[inline]
    pub unsafe fn ctor_f241(this: *mut Self, __alloc: allocator_4941, __n: usize) {
        _ = allocator_7986::new_96d7(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_6824::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_5fde {
    #[inline]
    pub unsafe fn ctor_allocator_OnceAction_fn(
        this: *mut Self,
        __alloc: __Cr_allocator_OnceAction_fn_55b5d,
        __n: usize,
    ) {
        _ = allocator_641b::new_OnceAction_fn(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_92be::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_8683 {
    #[inline]
    pub unsafe fn ctor_allocator_OnceAction_fn(
        this: *mut Self,
        __alloc: __Cr_allocator_OnceAction_fn_545b0,
        __n: usize,
    ) {
        _ = allocator_6e22::new_OnceAction_fn(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_16b3::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_1e33 {
    #[inline]
    pub unsafe fn ctor_allocator_OnceAction_fn(
        this: *mut Self,
        __alloc: __Cr_allocator_OnceAction_fn_9b26a,
        __n: usize,
    ) {
        _ = allocator_b5bf::new_OnceAction_fn(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_5b9b::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_5102 {
    #[inline]
    pub unsafe fn ctor_ca55(this: *mut Self, __alloc: allocator_e963, __n: usize) {
        _ = allocator_767c::new_2be2(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_525b::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_1b70 {
    #[inline]
    pub unsafe fn ctor_allocator_OnceAction_fn(
        this: *mut Self,
        __alloc: __Cr_allocator_OnceAction_fn_8c7c9,
        __n: usize,
    ) {
        _ = allocator_e2ac::new_OnceAction_fn(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_3816::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_02d3 {
    #[inline]
    pub unsafe fn ctor_allocator_OnceImpl_usize(this: *mut Self, __alloc: allocator_OnceImpl_usize, __n: usize) {
        _ = allocator_4c58::new_OnceImpl_usize(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_d0fa::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_ddb3 {
    #[inline]
    pub unsafe fn ctor_allocator_DeleteNative(this: *mut Self, __alloc: allocator_DeleteNative, __n: usize) {
        _ = allocator_3cba::new_DeleteNative(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_5f1b::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_f984 {
    #[inline]
    pub unsafe fn ctor_4388(this: *mut Self, __alloc: allocator_MockForegroundTaskRunner, __n: usize) {
        _ = allocator_fdb8::new_MockForegroundTaskRunner(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_2bea::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_6f6c {
    #[inline]
    pub unsafe fn ctor_allocator_MockTaskRunner(
        this: *mut Self,
        __alloc: __Cr_allocator_MockTaskRunner_f73bf,
        __n: usize,
    ) {
        _ = allocator_5bcc::new_MockTaskRunner(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_37a4::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_9072 {
    #[inline]
    pub unsafe fn ctor_allocator_DeleteCounter(this: *mut Self, __alloc: allocator_DeleteCounter, __n: usize) {
        _ = allocator_b431::new_DeleteCounter(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_139a::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_007f {
    #[inline]
    pub unsafe fn ctor_allocator_WithSharedManagedTag(
        this: *mut Self,
        __alloc: allocator_WithSharedManagedTag,
        __n: usize,
    ) {
        _ = allocator_45a4::new_WithSharedManagedTag(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_4f5f::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_7354 {
    #[inline]
    pub unsafe fn ctor_allocator_MockTaskRunner(
        this: *mut Self,
        __alloc: __Cr_allocator_MockTaskRunner_78e73,
        __n: usize,
    ) {
        _ = allocator_b53f::new_MockTaskRunner(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_c27a::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_a1df {
    #[inline]
    pub unsafe fn ctor_allocator_CompileResolver(this: *mut Self, __alloc: allocator_CompileResolver, __n: usize) {
        _ = allocator_f212::new_CompileResolver(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_1e05::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_78d4 {
    #[inline]
    pub unsafe fn ctor_allocator_MockTaskRunner(
        this: *mut Self,
        __alloc: __Cr_allocator_MockTaskRunner_70191,
        __n: usize,
    ) {
        _ = allocator_9669::new_MockTaskRunner(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_2887::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_c7dc {
    #[inline]
    pub unsafe fn ctor_allocator_MockTaskRunner(
        this: *mut Self,
        __alloc: __Cr_allocator_MockTaskRunner_dc469,
        __n: usize,
    ) {
        _ = allocator_f5e3::new_MockTaskRunner(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_4cf6::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_6f9e {
    #[inline]
    pub unsafe fn ctor_allocator_TestResolver(this: *mut Self, __alloc: __Cr_allocator_TestResolver_5deff, __n: usize) {
        _ = allocator_1844::new_TestResolver(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_3aa8::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_bf4b {
    #[inline]
    pub unsafe fn ctor_allocator_TestResolver(this: *mut Self, __alloc: __Cr_allocator_TestResolver_e0773, __n: usize) {
        _ = allocator_2191::new_TestResolver(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_4c40::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_7fe7 {
    #[inline]
    pub unsafe fn ctor_allocator_EmptyResolver(this: *mut Self, __alloc: allocator_EmptyResolver, __n: usize) {
        _ = allocator_c329::new_EmptyResolver(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_4ef9::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_a792 {
    #[inline]
    pub unsafe fn ctor_allocator_MetricsRecorder(this: *mut Self, __alloc: allocator_MetricsRecorder, __n: usize) {
        _ = allocator_8335::new_MetricsRecorder(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_9393::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_11cd {
    #[inline]
    pub unsafe fn ctor_allocator_TestResolver(this: *mut Self, __alloc: __Cr_allocator_TestResolver_fa028, __n: usize) {
        _ = allocator_6712::new_TestResolver(__alloc);
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_c2ce::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_ec0e {
    #[inline]
    pub unsafe fn ctor_91b8(this: *mut Self, __alloc: RecyclingZoneAllocator___list_node_i32_void_ptr, __n: usize) {
        (*this).__alloc_ = __alloc;
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_442b::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_5bc4 {
    #[inline]
    pub unsafe fn ctor_80b1(this: *mut Self, __alloc: StrongRootAllocator___list_node_usize_void_ptr, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_056b::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_ea27 {
    #[inline]
    pub unsafe fn ctor_6f77(this: *mut Self, __alloc: ZoneAllocator___list_node_i32_void_ptr, __n: usize) {
        (*this).__alloc_ = __alloc;
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_7d93::allocate(&raw mut (*this).__alloc_, (*this).__n_);
    }
}

impl __allocation_guard_7230 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_a7c7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_3283 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_165c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_1142 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_8fba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_6d82 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_acb5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_3035 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_7665 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_6426 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_dd9d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_ef5a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_ea28 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_700b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_0d25 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_f4ef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_fd03 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_2592 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_36f1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_f5bb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_60c0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_9742 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_6162 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_67ea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_5ef5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_7103 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_e588 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_8f5b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_3a6e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_1390 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_ca2b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_dc65 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_5a9d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_2ebe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_721c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_bddf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_ad58 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_83c1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_629d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_3fd7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_5775 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_f3a7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_a0ea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_c509 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_5fde {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_8683 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_1e33 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_5102 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_1b70 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_02d3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_ddb3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_f984 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_6f6c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_9072 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_007f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_7354 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_a1df {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_78d4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_c7dc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_6f9e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_bf4b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_7fe7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_a792 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_11cd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_ec0e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_5bc4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }
}

impl __allocation_guard_7230 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_CopyableAny_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_CopyableAny_void_ptr>();
        tmp
    }
}

impl __allocation_guard_a7c7 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_ElementOfImplCorpusType_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_ElementOfImplCorpusType_void_ptr>();
        tmp
    }
}

impl __allocation_guard_3283 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_i32_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_i32_void_ptr>();
        tmp
    }
}

impl __allocation_guard_165c {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_261e {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_261e>();
        tmp
    }
}

impl __allocation_guard_1142 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_tuple_i8_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_tuple_i8_void_ptr>();
        tmp
    }
}

impl __allocation_guard_8fba {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_6b16 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_6b16>();
        tmp
    }
}

impl __allocation_guard_6d82 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_ba5d {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_ba5d>();
        tmp
    }
}

impl __allocation_guard_acb5 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_4eab {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_4eab>();
        tmp
    }
}

impl __allocation_guard_3035 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_df83 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_df83>();
        tmp
    }
}

impl __allocation_guard_7665 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_3af6 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_3af6>();
        tmp
    }
}

impl __allocation_guard_6426 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_3656 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_3656>();
        tmp
    }
}

impl __allocation_guard_dd9d {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_ff9f {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_ff9f>();
        tmp
    }
}

impl __allocation_guard_ef5a {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_6e62 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_6e62>();
        tmp
    }
}

impl __allocation_guard_ea28 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_a585 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_a585>();
        tmp
    }
}

impl __allocation_guard_700b {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_cdb3 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_cdb3>();
        tmp
    }
}

impl __allocation_guard_0d25 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_JumpTablePatcher_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_JumpTablePatcher_void_ptr>();
        tmp
    }
}

impl __allocation_guard_f4ef {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_JumpTableRunner_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_JumpTableRunner_void_ptr>();
        tmp
    }
}

impl __allocation_guard_fd03 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_ThreadWithNewIsolate_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_ThreadWithNewIsolate_void_ptr>();
        tmp
    }
}

impl __allocation_guard_2592 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b>();
        tmp
    }
}

impl __allocation_guard_36f1 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2>();
        tmp
    }
}

impl __allocation_guard_f5bb {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178>();
        tmp
    }
}

impl __allocation_guard_60c0 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe>();
        tmp
    }
}

impl __allocation_guard_9742 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc>();
        tmp
    }
}

impl __allocation_guard_6162 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9>();
        tmp
    }
}

impl __allocation_guard_67ea {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715>();
        tmp
    }
}

impl __allocation_guard_5ef5 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0>();
        tmp
    }
}

impl __allocation_guard_7103 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c>();
        tmp
    }
}

impl __allocation_guard_e588 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779>();
        tmp
    }
}

impl __allocation_guard_8f5b {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7>();
        tmp
    }
}

impl __allocation_guard_3a6e {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df>();
        tmp
    }
}

impl __allocation_guard_1390 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd>();
        tmp
    }
}

impl __allocation_guard_ca2b {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004>();
        tmp
    }
}

impl __allocation_guard_dc65 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_tuple_bool_bool_299d {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_tuple_bool_bool_299d>();
        tmp
    }
}

impl __allocation_guard_5a9d {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_1b76 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_1b76>();
        tmp
    }
}

impl __allocation_guard_2ebe {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_b5db {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_b5db>();
        tmp
    }
}

impl __allocation_guard_721c {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_4d27 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_4d27>();
        tmp
    }
}

impl __allocation_guard_bddf {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_8bbb {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_8bbb>();
        tmp
    }
}

impl __allocation_guard_ad58 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_f34a {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_f34a>();
        tmp
    }
}

impl __allocation_guard_83c1 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_33cf {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_33cf>();
        tmp
    }
}

impl __allocation_guard_629d {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_9193 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_9193>();
        tmp
    }
}

impl __allocation_guard_3fd7 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_OnceAction_fn_61c0 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_OnceAction_fn_61c0>();
        tmp
    }
}

impl __allocation_guard_5775 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_OnceAction_fn_3e31 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_OnceAction_fn_3e31>();
        tmp
    }
}

impl __allocation_guard_f3a7 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_OnceAction_fn_6654 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_OnceAction_fn_6654>();
        tmp
    }
}

impl __allocation_guard_a0ea {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_OnceAction_fn_e0c9 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_OnceAction_fn_e0c9>();
        tmp
    }
}

impl __allocation_guard_c509 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_88de {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_88de>();
        tmp
    }
}

impl __allocation_guard_5fde {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_OnceAction_fn_1cdc {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_OnceAction_fn_1cdc>();
        tmp
    }
}

impl __allocation_guard_8683 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_OnceAction_fn_c866 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_OnceAction_fn_c866>();
        tmp
    }
}

impl __allocation_guard_1e33 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_OnceAction_fn_d780 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_OnceAction_fn_d780>();
        tmp
    }
}

impl __allocation_guard_5102 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_5a6a {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_5a6a>();
        tmp
    }
}

impl __allocation_guard_1b70 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_OnceAction_fn_1e17 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_OnceAction_fn_1e17>();
        tmp
    }
}

impl __allocation_guard_02d3 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_OnceImpl_usize_97bf {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_OnceImpl_usize_97bf>();
        tmp
    }
}

impl __allocation_guard_ddb3 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_DeleteNative_c9db {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_DeleteNative_c9db>();
        tmp
    }
}

impl __allocation_guard_f984 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_e102 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_e102>();
        tmp
    }
}

impl __allocation_guard_6f6c {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_MockTaskRunner_f6a6 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_MockTaskRunner_f6a6>();
        tmp
    }
}

impl __allocation_guard_9072 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_DeleteCounter_22f4 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_DeleteCounter_22f4>();
        tmp
    }
}

impl __allocation_guard_007f {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_2e6a {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_2e6a>();
        tmp
    }
}

impl __allocation_guard_7354 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_MockTaskRunner_605d {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_MockTaskRunner_605d>();
        tmp
    }
}

impl __allocation_guard_a1df {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_CompileResolver_b6fb {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_CompileResolver_b6fb>();
        tmp
    }
}

impl __allocation_guard_78d4 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_MockTaskRunner_a44e {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_MockTaskRunner_a44e>();
        tmp
    }
}

impl __allocation_guard_c7dc {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_MockTaskRunner_68a3 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_MockTaskRunner_68a3>();
        tmp
    }
}

impl __allocation_guard_6f9e {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_TestResolver_86cc {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_TestResolver_86cc>();
        tmp
    }
}

impl __allocation_guard_bf4b {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_TestResolver_e693 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_TestResolver_e693>();
        tmp
    }
}

impl __allocation_guard_7fe7 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_EmptyResolver_1b3a {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_EmptyResolver_1b3a>();
        tmp
    }
}

impl __allocation_guard_a792 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_MetricsRecorder_be78 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_MetricsRecorder_be78>();
        tmp
    }
}

impl __allocation_guard_11cd {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __shared_ptr_emplace_TestResolver_8383 {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__shared_ptr_emplace_TestResolver_8383>();
        tmp
    }
}

impl __allocation_guard_ec0e {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_i32_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_i32_void_ptr>();
        tmp
    }
}

impl __allocation_guard_5bc4 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_usize_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_usize_void_ptr>();
        tmp
    }
}

impl __allocation_guard_ea27 {
    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node_i32_void_ptr {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node_i32_void_ptr>();
        tmp
    }
}

impl __allocation_guard_7230 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_CopyableAny_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_a7c7 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_ElementOfImplCorpusType_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_3283 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_i32_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_165c {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_261e { (*this).__ptr_ }
}

impl __allocation_guard_1142 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_tuple_i8_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_8fba {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_6b16 { (*this).__ptr_ }
}

impl __allocation_guard_6d82 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_ba5d { (*this).__ptr_ }
}

impl __allocation_guard_acb5 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_4eab { (*this).__ptr_ }
}

impl __allocation_guard_3035 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_df83 { (*this).__ptr_ }
}

impl __allocation_guard_7665 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_3af6 { (*this).__ptr_ }
}

impl __allocation_guard_6426 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_3656 { (*this).__ptr_ }
}

impl __allocation_guard_dd9d {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_ff9f { (*this).__ptr_ }
}

impl __allocation_guard_ef5a {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_6e62 { (*this).__ptr_ }
}

impl __allocation_guard_ea28 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_a585 { (*this).__ptr_ }
}

impl __allocation_guard_700b {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_cdb3 { (*this).__ptr_ }
}

impl __allocation_guard_0d25 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_JumpTablePatcher_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_f4ef {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_JumpTableRunner_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_fd03 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_ThreadWithNewIsolate_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_2592 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
        (*this).__ptr_
    }
}

impl __allocation_guard_36f1 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
        (*this).__ptr_
    }
}

impl __allocation_guard_f5bb {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
        (*this).__ptr_
    }
}

impl __allocation_guard_60c0 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
        (*this).__ptr_
    }
}

impl __allocation_guard_9742 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
        (*this).__ptr_
    }
}

impl __allocation_guard_6162 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
        (*this).__ptr_
    }
}

impl __allocation_guard_67ea {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
        (*this).__ptr_
    }
}

impl __allocation_guard_5ef5 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
        (*this).__ptr_
    }
}

impl __allocation_guard_7103 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
        (*this).__ptr_
    }
}

impl __allocation_guard_e588 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
        (*this).__ptr_
    }
}

impl __allocation_guard_8f5b {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
        (*this).__ptr_
    }
}

impl __allocation_guard_3a6e {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
        (*this).__ptr_
    }
}

impl __allocation_guard_1390 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
        (*this).__ptr_
    }
}

impl __allocation_guard_ca2b {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
        (*this).__ptr_
    }
}

impl __allocation_guard_dc65 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_tuple_bool_bool_299d { (*this).__ptr_ }
}

impl __allocation_guard_5a9d {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_1b76 { (*this).__ptr_ }
}

impl __allocation_guard_2ebe {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_b5db { (*this).__ptr_ }
}

impl __allocation_guard_721c {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_4d27 { (*this).__ptr_ }
}

impl __allocation_guard_bddf {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_8bbb { (*this).__ptr_ }
}

impl __allocation_guard_ad58 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_f34a { (*this).__ptr_ }
}

impl __allocation_guard_83c1 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_33cf { (*this).__ptr_ }
}

impl __allocation_guard_629d {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_9193 { (*this).__ptr_ }
}

impl __allocation_guard_3fd7 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_OnceAction_fn_61c0 { (*this).__ptr_ }
}

impl __allocation_guard_5775 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_OnceAction_fn_3e31 { (*this).__ptr_ }
}

impl __allocation_guard_f3a7 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_OnceAction_fn_6654 { (*this).__ptr_ }
}

impl __allocation_guard_a0ea {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_OnceAction_fn_e0c9 { (*this).__ptr_ }
}

impl __allocation_guard_c509 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_88de { (*this).__ptr_ }
}

impl __allocation_guard_5fde {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_OnceAction_fn_1cdc { (*this).__ptr_ }
}

impl __allocation_guard_8683 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_OnceAction_fn_c866 { (*this).__ptr_ }
}

impl __allocation_guard_1e33 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_OnceAction_fn_d780 { (*this).__ptr_ }
}

impl __allocation_guard_5102 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_5a6a { (*this).__ptr_ }
}

impl __allocation_guard_1b70 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_OnceAction_fn_1e17 { (*this).__ptr_ }
}

impl __allocation_guard_02d3 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_OnceImpl_usize_97bf { (*this).__ptr_ }
}

impl __allocation_guard_ddb3 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_DeleteNative_c9db { (*this).__ptr_ }
}

impl __allocation_guard_f984 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_e102 { (*this).__ptr_ }
}

impl __allocation_guard_6f6c {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_MockTaskRunner_f6a6 { (*this).__ptr_ }
}

impl __allocation_guard_9072 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_DeleteCounter_22f4 { (*this).__ptr_ }
}

impl __allocation_guard_007f {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_2e6a { (*this).__ptr_ }
}

impl __allocation_guard_7354 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_MockTaskRunner_605d { (*this).__ptr_ }
}

impl __allocation_guard_a1df {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_CompileResolver_b6fb { (*this).__ptr_ }
}

impl __allocation_guard_78d4 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_MockTaskRunner_a44e { (*this).__ptr_ }
}

impl __allocation_guard_c7dc {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_MockTaskRunner_68a3 { (*this).__ptr_ }
}

impl __allocation_guard_6f9e {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_TestResolver_86cc { (*this).__ptr_ }
}

impl __allocation_guard_bf4b {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_TestResolver_e693 { (*this).__ptr_ }
}

impl __allocation_guard_7fe7 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_EmptyResolver_1b3a { (*this).__ptr_ }
}

impl __allocation_guard_a792 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_MetricsRecorder_be78 { (*this).__ptr_ }
}

impl __allocation_guard_11cd {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __shared_ptr_emplace_TestResolver_8383 { (*this).__ptr_ }
}

impl __allocation_guard_ec0e {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_i32_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_5bc4 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_usize_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_ea27 {
    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node_i32_void_ptr { (*this).__ptr_ }
}

impl __allocation_guard_7230 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_f7d1::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_a7c7 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_5ed0::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_3283 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_02c3::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_165c {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_ecc9::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_1142 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_39c4::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_8fba {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_b894::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_6d82 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_819a::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_acb5 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_ddd8::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_3035 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_edd2::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_7665 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_a8cc::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_6426 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_ed03::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_dd9d {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            __Cr_allocator_traits_f1b3_cf1b3::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_ef5a {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_8600::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_ea28 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_e009::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_700b {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_8403::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_0d25 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_6f41::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_f4ef {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_3b36::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_fd03 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_d584::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_2592 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_54bc::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_36f1 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_5961::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_f5bb {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_c451::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_60c0 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_b6f3::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_9742 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_d0ed::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_6162 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_ea18::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_67ea {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_797b::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_5ef5 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_b9f6::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_7103 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_dc1e::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_e588 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_8c77::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_8f5b {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_76c6::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_3a6e {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_691e::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_1390 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_3432::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_ca2b {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_6563::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_dc65 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_b4f9::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_5a9d {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_40c9::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_2ebe {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_233c::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_721c {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_402f::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_bddf {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_6373::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_ad58 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_bc3b::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_83c1 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_b14a::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_629d {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_31a6::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_3fd7 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_4989::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_5775 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_1673::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_f3a7 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_5387::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_a0ea {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_b4df::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_c509 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_6824::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_5fde {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_92be::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_8683 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_16b3::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_1e33 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_5b9b::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_5102 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_525b::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_1b70 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_3816::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_02d3 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_d0fa::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_ddb3 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_5f1b::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_f984 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_2bea::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_6f6c {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_37a4::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_9072 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_139a::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_007f {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_4f5f::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_7354 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_c27a::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_a1df {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_1e05::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_78d4 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_2887::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_c7dc {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_4cf6::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_6f9e {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_3aa8::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_bf4b {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_4c40::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_7fe7 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_4ef9::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_a792 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_9393::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_11cd {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_c2ce::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_ec0e {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_442b::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}

impl __allocation_guard_5bc4 {
    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_056b::deallocate(&raw mut (*this).__alloc_, (*this).__ptr_, (*this).__n_);
        }
    }
}
