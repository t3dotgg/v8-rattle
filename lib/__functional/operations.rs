// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::JSDispatchHandleAliasTag;
#[cfg(feature = "shell")]
use crate::src::d8::d8::Worker;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::TorqueMacro;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Symbol;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::SourceId;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{DictionaryEntry, op_eq};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::TNode;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::EvaluateCallback;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_Segment;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;

// Arithmetic operations

#[repr(C)]
#[derive(Clone, Copy)]
pub struct plus<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

// Comparison operations

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_equal_to_7c429<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl<_Tp: Copy> __Cr_equal_to_7c429<_Tp> {
    #[inline]
    pub unsafe fn __Cr_op_assign_T_a3001(this: *mut Self, p1: Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_7a8e3(this: *mut Self, p1: Self) -> *mut Self { this }
}

pub type equal_to_pair_i32_i8 = __Cr_equal_to_7c429<pair<i32, i8>>;

pub type equal_to_pair_i32_i32 = __Cr_equal_to_7c429<pair<i32, i32>>;

pub type equal_to_pair_isize_i8 = __Cr_equal_to_7c429<pair<isize, i8>>;

#[cfg(feature = "torque_base")]
pub type equal_to_pair_usize_Symbol_ptr = __Cr_equal_to_7c429<pair<usize, *mut Symbol>>;

#[cfg(feature = "v8")]
pub type equal_to_pair_OpIndex_i32 = __Cr_equal_to_7c429<pair<OpIndex, i32>>;

#[cfg(feature = "shell")]
pub type equal_to_shared_ptr_Worker = __Cr_equal_to_7c429<shared_ptr<Worker, *mut Worker>>;

#[cfg(feature = "v8")]
pub type equal_to_shared_ptr_WasmWrapperHandle =
    __Cr_equal_to_7c429<shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>>;

#[cfg(feature = "v8")]
pub type equal_to_shared_ptr_EvaluateCallback =
    __Cr_equal_to_7c429<shared_ptr<EvaluateCallback, *mut EvaluateCallback>>;

pub type equal_to_string_view = __Cr_equal_to_7c429<basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "v8")]
pub type equal_to_JSDispatchHandle = __Cr_equal_to_7c429<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type equal_to_Tagged_NativeContext = __Cr_equal_to_7c429<internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type equal_to_Tagged_SourceTextModule =
    __Cr_equal_to_7c429<internal_Tagged_c3d49<SourceTextModule, Tagged_HeapObject>>;

impl<T: Copy> __Cr_equal_to_7c429<*const T> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_1419d(self, __x: *const T, __y: *const T) -> bool { __x == __y }
}

impl<T: Copy> __Cr_equal_to_7c429<*mut T> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_5f213(self, __x: *mut T, __y: *mut T) -> bool { __x == __y }
}

#[cfg(feature = "unittests")]
impl<T: Copy> __Cr_equal_to_7c429<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_87c01(
        self,
        __x: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __y: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> bool {
        op_eq::<T>(__x, __y)
    }
}

impl __Cr_equal_to_7c429<i32> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_d51b9(self, __x: i32, __y: i32) -> bool { __x == __y }
}

impl<T: Copy> __Cr_equal_to_7c429<shared_ptr<T, *mut T>> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_88b3d(self, __x: shared_ptr<T, *mut T>, __y: shared_ptr<T, *mut T>) -> bool {
        crate::lib::__memory::shared_ptr::op_eq::<T>(__x, __y)
    }
}

impl __Cr_equal_to_7c429<string> {
    #[inline]
    pub unsafe fn call_string_ref(self, __x: *const string, __y: *const string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(__x, __y)
    }
}

impl __Cr_equal_to_7c429<u8> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_d76db(self, __x: u8, __y: u8) -> bool { __x == __y }
}

impl __Cr_equal_to_7c429<u32> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_93df7(self, __x: u32, __y: u32) -> bool { __x == __y }
}

impl __Cr_equal_to_7c429<usize> {
    #[inline]
    pub unsafe fn call_usize_ref(self, __x: usize, __y: usize) -> bool { __x == __y }
}

impl __Cr_equal_to_7c429<u16> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_638f9(self, __x: u16, __y: u16) -> bool { __x == __y }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_equal_to_7c429<internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_f55d7(
        self,
        __x: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        __y: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) -> bool {
        __x.base.base.op_eq::<1>(__y.base.base)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_equal_to_7c429<V<T>> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_087ef(self, __x: V<T>, __y: V<T>) -> bool { __x.base.op_eq(__y.base) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_equal_to_ba65a {
    pub _empty: u8,
}

impl __Cr_equal_to_ba65a {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_311_a2ee9(self, __t: i32, __u: i32) -> bool { __t == __u }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_311_90f7f(self, __t: u8, __u: u8) -> bool { __t == __u }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_311_3534f<T: Copy>(self, __t: *mut T, __u: *mut T) -> bool { __t == __u }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_Node_ptr_ref<T: Copy>(self, __t: *mut Node, __u: TNode<T>) -> bool { __t == __u.to_Node_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct not_equal_to {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_less_755af<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl<_Tp: Copy> __Cr_less_755af<_Tp> {
    #[inline]
    pub unsafe fn __Cr_op_assign_T_73195(this: *mut Self, p1: Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_b9525(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[cfg(feature = "v8")]
pub type less_pair_i32_String16 = __Cr_less_755af<pair<i32, String16>>;

pub type less_pair_isize_isize = __Cr_less_755af<pair<isize, isize>>;

pub type less_pair_string_ModuleType = __Cr_less_755af<pair<string, i32>>;

pub type less_pair_usize_usize = __Cr_less_755af<pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type less_pair_Node_ptr_usize = __Cr_less_755af<pair<*mut Node, usize>>;

#[cfg(feature = "torque_base")]
pub type less_pair_TorqueMacro_ptr_SourceId = __Cr_less_755af<pair<*mut TorqueMacro, SourceId>>;

#[cfg(feature = "shell")]
pub type less_shared_ptr_Worker = __Cr_less_755af<shared_ptr<Worker, *mut Worker>>;

#[cfg(feature = "v8")]
pub type less_shared_ptr_NativeModule = __Cr_less_755af<shared_ptr<NativeModule, *mut NativeModule>>;

pub type less_string_view = __Cr_less_755af<basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "v8")]
pub type __Cr_less_Segment_1d5d8 = __Cr_less_755af<SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr_less_Segment_8b330 = __Cr_less_755af<SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr_less_Segment_c03fa = __Cr_less_755af<SegmentedTable_Segment<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr_less_Segment_18351 = __Cr_less_755af<SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type less_Tagged_AccessorPair = __Cr_less_755af<internal_Tagged_c3d49<AccessorPair, Tagged_HeapObject>>;

impl<T: Copy> __Cr_less_755af<*const T> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_a3153(self, __x: *const T, __y: *const T) -> bool { __x < __y }
}

impl<T: Copy> __Cr_less_755af<*mut T> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_2b0dd(self, __x: *mut T, __y: *mut T) -> bool { __x < __y }
}

impl __Cr_less_755af<i32> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_07e87(self, __x: i32, __y: i32) -> bool { __x < __y }
}

impl __Cr_less_755af<u8> {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_8442f(self, __x: u8, __y: u8) -> bool { __x < __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_less_8c751 {
    pub _empty: u8,
}

impl __Cr_less_8c751 {
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_374_2a29d<T: Copy>(self, __t: *mut T, __u: *mut T) -> bool { __t < __u }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_374_db59b<T: Copy>(self, __t: *const T, __u: *const T) -> bool { __t < __u }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_374_6fe43(self, __t: u32, __u: u32) -> bool { (__t as i32) < __u as i32 }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_374_8349f(self, __t: u8, __u: u8) -> bool { __t < __u }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_Segment_ref<T: Copy, const N: usize>(
        self,
        __t: SegmentedTable_Segment<T, N>,
        __u: SegmentedTable_Segment<T, N>,
    ) -> bool {
        __t.base.op_lt(__u.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct greater<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}
