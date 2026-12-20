//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::include::v8_debug::StackTrace_ScriptIdAndContext;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::lib::__utility::pair::{__get_pair_0, __get_pair_1, pair_const_string_usize, pair_e210};
use crate::lib::string::string;
use crate::src::builtins::copies::lib::__utility::pair::{pair_MachineType_TNode_IntPtrT, pair_MachineType_TNode_Smi};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{TNode_IntPtrT, TNode_Smi};
use crate::src::copies::lib::__utility::pair::{pair_const_i32_usize, pair_i32_usize, pair_u32_i32};
use crate::src::copies::lib::map::__map_iterator_4b37;
use crate::src::profiler::profile_generator::CodeEntry;
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::copies::lib::__hash_table::{
    __hash_const_iterator___hash_node_isize_void_ptr_ptr, __hash_iterator___hash_node_isize_void_ptr_ptr,
};
use crate::test_::cctest::copies::lib::__tree::{
    __tree_iterator_5673, __tree_iterator_72c6, __tree_iterator_7aa8, __tree_iterator_a890,
};
use crate::test_::cctest::copies::lib::map::{
    __map_iterator_4e54, __map_iterator_85f7, __map_iterator_da0a, __map_iterator_f2ba,
};
use crate::test_::cctest::copies::src::heap::local_heap::LocalHeap_ExecuteWhileParked_Lambda_Lambda;
use crate::test_::cctest::test_api::ApiTestFuzzer_ContextSwitch_Lambda;
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolInfo;
use crate::test_::cctest::test_sampler_api::SamplingTestHelper_CodeEventEntry;
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b20f {
    pub first: *const DefineNamedOwnICInterceptorConfig,
    pub second: *const DefineNamedOwnICInterceptorConfig,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ada5 {
    pub first: *const pair_u32_i32,
    pub second: *const pair_u32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_CcTest_ptr {
    pub first: string,
    pub second: *mut CcTest,
}

impl pair_const_string_CcTest_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_SymbolInfo {
    pub first: string,
    pub second: RegexParser_SymbolInfo,
}

impl pair_const_string_SymbolInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RegexParser_SymbolInfo::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6ba3 {
    pub first: *const StackTrace_ScriptIdAndContext,
    pub second: *const StackTrace_ScriptIdAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6 {
    pub first: *const rt::c_void,
    pub second: SamplingTestHelper_CodeEventEntry,
}

impl rt::Destroy for __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6) {
        __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6::dtor(this)
    }
}

impl __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SamplingTestHelper_CodeEventEntry::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_void_ptr_CodeEventEntry_1e306 {
    pub first: *const rt::c_void,
    pub second: SamplingTestHelper_CodeEventEntry,
}

impl __Cr_pair_const_void_ptr_CodeEventEntry_1e306 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SamplingTestHelper_CodeEventEntry::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_i32_Lambda_ptr_62c7c {
    pub first: i32,
    pub second: *mut LocalHeap_ExecuteWhileParked_Lambda_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_i32_Lambda_ptr_9e57d {
    pub first: i32,
    pub second: *mut ApiTestFuzzer_ContextSwitch_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8cbb {
    pub first: __hash_const_iterator___hash_node_isize_void_ptr_ptr,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_13e6 {
    pub first: __hash_iterator___hash_node_isize_void_ptr_ptr,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3665 {
    pub first: __map_iterator_da0a,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_91d8 {
    pub first: __map_iterator_f2ba,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fd39 {
    pub first: __map_iterator_85f7,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7d89 {
    pub first: __map_iterator_4b37,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7df4 {
    pub first: __map_iterator_4e54,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c6e2 {
    pub first: __tree_iterator_72c6,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4420 {
    pub first: __tree_iterator_a890,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4dcc {
    pub first: __tree_iterator_7aa8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ed71 {
    pub first: __tree_iterator_5673,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_333a {
    pub first: *const *mut AllocationProfile_Node,
    pub second: *const *mut AllocationProfile_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f5d5 {
    pub first: *mut *mut CodeEntry,
    pub second: *mut *mut CodeEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b744 {
    pub first: *const *mut CodeEntry,
    pub second: *const *mut CodeEntry,
}

impl pair_b20f {
    #[inline]
    pub unsafe fn new_9101(
        __u1: *const DefineNamedOwnICInterceptorConfig,
        __u2: *const DefineNamedOwnICInterceptorConfig,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ada5 {
    #[inline]
    pub unsafe fn new_0bbe(__u1: *const pair_u32_i32, __u2: *const pair_u32_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_string_CcTest_ptr {
    #[inline]
    pub unsafe fn ctor_string_CcTest_ptr_0(this: *mut Self, __u1: *mut string, __u2: *mut *mut CcTest) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_const_string_SymbolInfo {
    #[inline]
    pub unsafe fn ctor_string_ref_SymbolInfo_0(
        this: *mut Self,
        __u1: *const string,
        __u2: *mut RegexParser_SymbolInfo,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        RegexParser_SymbolInfo::ctor_SymbolInfo_ref(&raw mut (*this).second, __u2);
    }
}

impl pair_6ba3 {
    #[inline]
    pub unsafe fn new_f138(
        __u1: *const StackTrace_ScriptIdAndContext,
        __u2: *const StackTrace_ScriptIdAndContext,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6 {
    #[inline]
    pub unsafe fn ctor_void_ptr_ref_3668(
        this: *mut Self,
        __u1: *const rt::c_void,
        __u2: *mut SamplingTestHelper_CodeEventEntry,
    ) {
        (*this).first = __u1;
        SamplingTestHelper_CodeEventEntry::local_ctor_CodeEventEntry_ref_d34c7(&raw mut (*this).second, __u2);
    }
}

impl __Cr_pair_i32_Lambda_ptr_62c7c {
    #[inline]
    pub unsafe fn new_i32_ref_Lambda_ptr_0(__u1: i32, __u2: *mut LocalHeap_ExecuteWhileParked_Lambda_Lambda) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_i32_Lambda_ptr_9e57d {
    #[inline]
    pub unsafe fn new_i32_ref_Lambda_ptr_0(__u1: i32, __u2: *mut ApiTestFuzzer_ContextSwitch_Lambda) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_13e6 {
    #[inline]
    pub unsafe fn new_f7c5(__u1: __hash_iterator___hash_node_isize_void_ptr_ptr, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c6e2 {
    #[inline]
    pub unsafe fn new_19bd(__u1: __tree_iterator_72c6, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_4420 {
    #[inline]
    pub unsafe fn new_5ad6(__u1: __tree_iterator_a890, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_4dcc {
    #[inline]
    pub unsafe fn new_784e(__u1: __tree_iterator_7aa8, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_ed71 {
    #[inline]
    pub unsafe fn new_c6e6(__u1: __tree_iterator_5673, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_string_usize {
    #[inline]
    pub unsafe fn ctor_string_ref_usize_ref_0(this: *mut Self, __u1: *mut string, __u2: *mut usize) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_u32_i32 {
    #[inline]
    pub unsafe fn new_i32_i32_0(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as u32, second: __u2 } }

    #[inline]
    pub unsafe fn new_u32_i32_0(__u1: u32, __u2: i32) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_333a {
    #[inline]
    pub unsafe fn new_6893(__u1: *const *mut AllocationProfile_Node, __u2: *const *mut AllocationProfile_Node) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f5d5 {
    #[inline]
    pub unsafe fn new_5637(__u1: *mut *mut CodeEntry, __u2: *mut *mut CodeEntry) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_b744 {
    #[inline]
    pub unsafe fn new_4e5c(__u1: *const *mut CodeEntry, __u2: *const *mut CodeEntry) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_IntPtrT {
    #[inline]
    pub unsafe fn new_MachineType_ref_TNode_IntPtrT_0(__u1: MachineType, __u2: TNode_IntPtrT) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_TNode_Smi {
    #[inline]
    pub unsafe fn new_MachineType_TNode_Smi_0(__u1: MachineType, __u2: TNode_Smi) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_i32_usize {
    #[inline]
    pub unsafe fn new_i32_usize_0(__p: pair_i32_usize) -> Self { Self { first: __p.first, second: __p.second } }
}

impl pair_const_string_usize {
    #[inline]
    pub unsafe fn ctor_string_usize_0(this: *mut Self, __p: *mut pair_string_usize) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = (*__p).second;
    }
}

impl __Cr_pair_const_void_ptr_CodeEventEntry_1e306 {
    #[inline]
    pub unsafe fn ctor_const_void_ptr_CodeEventEntry_0(
        this: *mut Self,
        __p: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
    ) {
        (*this).first = (*__p).first;
        SamplingTestHelper_CodeEventEntry::local_ctor_CodeEventEntry_ref_83366(
            &raw mut (*this).second,
            &raw mut (*__p).second,
        );
    }
}

impl pair_8cbb {
    #[inline]
    pub unsafe fn new_abda(__p: pair_13e6) -> Self {
        Self { first: __hash_const_iterator___hash_node_isize_void_ptr_ptr::new(__p.first), second: __p.second }
    }
}

impl pair_3665 {
    #[inline]
    pub unsafe fn new_5593(__p: pair_c6e2) -> Self {
        Self { first: __map_iterator_da0a::new(__p.first), second: __p.second }
    }
}

impl pair_91d8 {
    #[inline]
    pub unsafe fn new_dc8b(__p: pair_4420) -> Self {
        Self { first: __map_iterator_f2ba::new(__p.first), second: __p.second }
    }
}

impl pair_fd39 {
    #[inline]
    pub unsafe fn new_b321(__p: pair_4dcc) -> Self {
        Self { first: __map_iterator_85f7::new(__p.first), second: __p.second }
    }
}

impl pair_7d89 {
    #[inline]
    pub unsafe fn new_7d6f(__p: pair_e210) -> Self {
        Self { first: __map_iterator_4b37::new(__p.first), second: __p.second }
    }
}

impl pair_7df4 {
    #[inline]
    pub unsafe fn new_ae6f(__p: pair_ed71) -> Self {
        Self { first: __map_iterator_4e54::new(__p.first), second: __p.second }
    }
}

#[inline]
pub unsafe fn make_pair_void_ptr_ref_CodeEventEntry_ref(
    ret: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
    __t1: *const rt::c_void,
    __t2: *mut SamplingTestHelper_CodeEventEntry,
) {
    __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6::ctor_void_ptr_ref_3668(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_i32_ref_usize_ref(__t1: i32, __t2: usize) -> pair_i32_usize {
    pair_i32_usize::new_i32_ref_usize_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_string_ref_usize_ref(ret: *mut pair_string_usize, __t1: *mut string, __t2: *mut usize) {
    pair_string_usize::ctor_string_ref_usize_ref_0(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_MachineType_ref_TNode_IntPtrT(
    __t1: MachineType,
    __t2: TNode_IntPtrT,
) -> pair_MachineType_TNode_IntPtrT {
    pair_MachineType_TNode_IntPtrT::new_MachineType_ref_TNode_IntPtrT_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_TNode_Smi(__t1: MachineType, __t2: TNode_Smi) -> pair_MachineType_TNode_Smi {
    pair_MachineType_TNode_Smi::new_MachineType_TNode_Smi_0(__t1, __t2)
}

impl __get_pair_0 {
    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_8879f(
        __p: *mut __Cr_pair_i32_Lambda_ptr_62c7c,
    ) -> *mut i32 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_b0560(
        __p: *mut __Cr_pair_i32_Lambda_ptr_9e57d,
    ) -> *mut i32 {
        &raw mut (*__p).first
    }
}

impl __get_pair_1 {
    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_4114a(
        __p: *mut __Cr_pair_i32_Lambda_ptr_62c7c,
    ) -> *mut *mut LocalHeap_ExecuteWhileParked_Lambda_Lambda {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_72f65(
        __p: *mut __Cr_pair_i32_Lambda_ptr_9e57d,
    ) -> *mut *mut ApiTestFuzzer_ContextSwitch_Lambda {
        &raw mut (*__p).second
    }
}

#[inline]
pub unsafe fn __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9c148(
    __p: *mut __Cr_pair_i32_Lambda_ptr_62c7c,
) -> *mut i32 {
    __get_pair_0::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_8879f(__p)
}

#[inline]
pub unsafe fn __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_98bd0(
    __p: *mut __Cr_pair_i32_Lambda_ptr_9e57d,
) -> *mut i32 {
    __get_pair_0::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_b0560(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_f8604(
    __p: *mut __Cr_pair_i32_Lambda_ptr_62c7c,
) -> *mut *mut LocalHeap_ExecuteWhileParked_Lambda_Lambda {
    __get_pair_1::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_4114a(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9be69(
    __p: *mut __Cr_pair_i32_Lambda_ptr_9e57d,
) -> *mut *mut ApiTestFuzzer_ContextSwitch_Lambda {
    __get_pair_1::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_72f65(__p)
}
