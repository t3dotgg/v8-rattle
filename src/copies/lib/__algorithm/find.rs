// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_isolate::Isolate;
use crate::lib::__algorithm::find::{
    __Cr___find_T_T_T___identity_ref_123_b0853, __Cr___find_T_T_T___identity_ref_123_b4a03,
    __Cr___find_generic_T_T_T___identity_ref_51_a41f5, __find_generic_288f_Lambda, __find_generic_715b_Lambda,
    __find_generic_Lambda,
};
use crate::lib::__algorithm::find_if::{
    __find_if_143c, __find_if_6063, __find_if_8eee, __find_if_927a, __find_if_String16_ptr_1340,
    __find_if_const_MapRef_ptr_e57f, __find_if_const_iterator_11b6, __find_if_const_u16_ptr_6df3,
    __find_if_const_u8_ptr_236c, __find_if_const_usize_ptr_ebe9, __find_if_d89f, __find_if_f319,
    __find_if_fn_ptr_fn_ptr_5321, __find_if_string_ptr_6307, __find_if_usize_ptr_d384,
};
use crate::lib::__algorithm::simd_utils::{
    __any_of_i16_16, __any_of_isize_4, __find_first_set_i16_16, __find_first_set_isize_4, __load_vector,
    __load_vector_usizex4_const_usize_ptr, __load_vector_usizex4_usize_ptr,
};
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_2e6a1, __Cr___rewrap_iter_T_T_75_3dc93, __Cr___rewrap_iter_T_T_75_4682f,
    __Cr___rewrap_iter_T_T_75_b84a3, __Cr___rewrap_iter_T_T_75_fbe6d, __Cr___unwrap_iter_T_62_4b333,
    __Cr___unwrap_iter_T_62_5a597, __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_2cb0};
use crate::lib::__memory::shared_ptr::{op_eq, shared_ptr};
use crate::lib::__memory::unique_ptr::unique_ptr_DictionaryValue;
use crate::lib::__string::constexpr_c_functions::__constexpr_memchr_i8_ptr;
use crate::lib::__utility::pair::pair;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::src::common::globals::SpeculationMode;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__utility::pair::op_eq_String16_66e3;
use crate::src::copies::lib::cwchar::__constexpr_wmemchr_i32_i32;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::inspector::string_16::String16;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::objects::backing_store::BackingStore;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef_const_iterator;

/// generic implementation
#[inline]
pub unsafe fn __find_generic_const_u8_ptr_2342(
    __first: *const u8,
    __last: *const u8,
    __value: *const i8,
    __proj: __identity,
) -> *const u8 {
    __find_if_const_u8_ptr_236c(
        __first,
        __last,
        &mut __find_generic_Lambda::<*const u8, i8> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_const_usize_ptr_6fe7(
    __first: *const usize,
    __last: *const usize,
    __value: *const usize,
    __proj: __identity,
) -> *const usize {
    __find_if_const_usize_ptr_ebe9(
        __first,
        __last,
        &mut __find_generic_Lambda::<*const usize, usize> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_const_u16_ptr_0182(
    __first: *const u16,
    __last: *const u16,
    __value: *const i8,
    __proj: __identity,
) -> *const u16 {
    __find_if_const_u16_ptr_6df3(
        __first,
        __last,
        &mut __find_generic_Lambda::<*const u16, i8> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_const_MapRef_ptr_874b(
    __first: *const MapRef,
    __last: *const MapRef,
    __value: *const MapRef,
    __proj: *mut __identity,
) -> *const MapRef {
    __find_if_const_MapRef_ptr_e57f(
        __first,
        __last,
        &mut __find_generic_Lambda::<*const MapRef, MapRef> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_0c27(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __value: *const OpIndex,
    __proj: __identity,
) -> *const OpIndex {
    __find_if_8eee(
        __first,
        __last,
        &mut __find_generic_Lambda::<*const OpIndex, OpIndex> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_1052(
    __first: *const *mut BasePage,
    __last: *const *mut BasePage,
    __value: *const *mut BasePage,
    __proj: __identity,
) -> *const *mut BasePage {
    __find_if_6063(
        __first,
        __last,
        &mut __find_generic_Lambda::<*const *mut BasePage, *mut BasePage> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_c35c(
    __first: *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut StatsCollector_AllocationObserver,
    __value: *const *mut rt::c_void,
    __proj: __identity,
) -> *mut *mut StatsCollector_AllocationObserver {
    __find_if_f319(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut *mut StatsCollector_AllocationObserver, *mut rt::c_void> {
            __value,
            _of: std::marker::PhantomData,
        },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_288f(
    __first: *mut pair<String16, unique_ptr_DictionaryValue>,
    __last: *mut pair<String16, unique_ptr_DictionaryValue>,
    __value: *const pair<String16, unique_ptr_DictionaryValue>,
    __proj: __identity,
) -> *mut pair<String16, unique_ptr_DictionaryValue> {
    __find_if_927a(__first, __last, &mut __find_generic_288f_Lambda { __value, _of: std::marker::PhantomData }, __proj)
}

#[inline]
pub unsafe fn __find_generic_715b(
    __first: *mut shared_ptr<BackingStore, *mut BackingStore>,
    __last: *mut shared_ptr<BackingStore, *mut BackingStore>,
    __value: *const shared_ptr<BackingStore, *mut BackingStore>,
    __proj: __identity,
) -> *mut shared_ptr<BackingStore, *mut BackingStore> {
    __find_if_143c(__first, __last, &mut __find_generic_715b_Lambda { __value, _of: std::marker::PhantomData }, __proj)
}

#[inline]
pub unsafe fn __find_generic_string_ptr_acbf(
    __first: *mut string,
    __last: *mut string,
    __value: *const string,
    __proj: __identity,
) -> *mut string {
    __find_if_string_ptr_6307(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut string, string> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_usize_ptr_9c99(
    __first: *mut usize,
    __last: *mut usize,
    __value: *const usize,
    __proj: __identity,
) -> *mut usize {
    __find_if_usize_ptr_d384(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut usize, usize> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_const_iterator_3e61(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __value: *const MapRef,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    __find_if_const_iterator_11b6(
        __first,
        __last,
        &mut __find_generic_Lambda::<ZoneCompactSet_MapRef_const_iterator, MapRef> {
            __value,
            _of: std::marker::PhantomData,
        },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_e70b(
    __first: *mut InstructionOperand,
    __last: *mut InstructionOperand,
    __value: *const InstructionOperand,
    __proj: __identity,
) -> *mut InstructionOperand {
    __find_if_d89f(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut InstructionOperand, InstructionOperand> {
            __value,
            _of: std::marker::PhantomData,
        },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_String16_ptr_3d0d(
    __first: *mut String16,
    __last: *mut String16,
    __value: *const String16,
    __proj: __identity,
) -> *mut String16 {
    __find_if_String16_ptr_1340(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut String16, String16> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_fn_ptr_fn_ptr_fn___identity(
    __first: *mut Option<unsafe fn(*mut Isolate)>,
    __last: *mut Option<unsafe fn(*mut Isolate)>,
    __value: *const Option<unsafe fn(*mut Isolate)>,
    __proj: __identity,
) -> *mut Option<unsafe fn(*mut Isolate)> {
    __find_if_fn_ptr_fn_ptr_5321(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut Option<unsafe fn(*mut Isolate)>, Option<unsafe fn(*mut Isolate)>> {
            __value,
            _of: std::marker::PhantomData,
        },
        __proj,
    )
}

impl __find_generic_Lambda<*const u8, i8> {
    #[inline]
    pub unsafe fn call_u8_ref(this: *const Self, __val: u8) -> bool { __val as i32 == *(*this).__value as i32 }
}

impl __find_generic_Lambda<*const u16, i8> {
    #[inline]
    pub unsafe fn call_u16_ref(this: *const Self, __val: u16) -> bool { __val as i32 == *(*this).__value as i32 }
}

impl __find_generic_Lambda<*const OpIndex, OpIndex> {
    #[inline]
    pub unsafe fn call_OpIndex_ref(this: *const Self, __val: OpIndex) -> bool { __val.op_eq(*(*this).__value) }
}

impl __find_generic_Lambda<*mut *mut StatsCollector_AllocationObserver, *mut rt::c_void> {
    #[inline]
    pub unsafe fn call_AllocationObserver_ptr_ref(
        this: *const Self,
        __val: *mut StatsCollector_AllocationObserver,
    ) -> bool {
        __val.is_null()
    }
}

impl __find_generic_288f_Lambda {
    #[inline]
    pub unsafe fn call_ae1a(this: *const Self, __val: *mut pair<String16, unique_ptr_DictionaryValue>) -> bool {
        op_eq_String16_66e3(__val, (*this).__value)
    }
}

impl __find_generic_715b_Lambda {
    #[inline]
    pub unsafe fn call_shared_ptr_BackingStore_ref(
        this: *const Self,
        __val: shared_ptr<BackingStore, *mut BackingStore>,
    ) -> bool {
        op_eq::<BackingStore>(__val, *(*this).__value)
    }
}

impl __find_generic_Lambda<*mut string, string> {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_55_7feb4(this: *const Self, __val: *mut string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(__val, (*this).__value)
    }
}

impl __find_generic_Lambda<*mut InstructionOperand, InstructionOperand> {
    #[inline]
    pub unsafe fn call_InstructionOperand_ref(this: *const Self, __val: *mut InstructionOperand) -> bool {
        InstructionOperand::op_eq(__val, (*this).__value)
    }
}

impl __find_generic_Lambda<*mut String16, String16> {
    #[inline]
    pub unsafe fn call_String16_ref(this: *const Self, __val: *mut String16) -> bool {
        String16::op_eq(__val, (*this).__value)
    }
}

impl __find_generic_Lambda<*mut Option<unsafe fn(*mut Isolate)>, Option<unsafe fn(*mut Isolate)>> {
    #[inline]
    pub unsafe fn call_fn_ref(this: *const Self, __val: Option<unsafe fn(*mut Isolate)>) -> bool {
        rt::fn_address(__val) == rt::fn_address(*(*this).__value)
    }
}

#[inline]
pub unsafe fn __find_const_u8_ptr_f393(
    __first: *const u8,
    __last: *const u8,
    __value: *const i8,
    __proj: __identity,
) -> *const u8 {
    __find_generic_const_u8_ptr_2342(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_const_u16_ptr_9bfd(
    __first: *const u16,
    __last: *const u16,
    __value: *const i8,
    __proj: __identity,
) -> *const u16 {
    __find_generic_const_u16_ptr_0182(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_const_MapRef_ptr_bcb0(
    __first: *const MapRef,
    __last: *const MapRef,
    __value: *const MapRef,
    __proj: *mut __identity,
) -> *const MapRef {
    __find_generic_const_MapRef_ptr_874b(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_5d99(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __value: *const OpIndex,
    __proj: __identity,
) -> *const OpIndex {
    __find_generic_0c27(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_219f(
    __first: *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut StatsCollector_AllocationObserver,
    __value: *const *mut rt::c_void,
    __proj: __identity,
) -> *mut *mut StatsCollector_AllocationObserver {
    __find_generic_c35c(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_3b88(
    __first: *mut pair<String16, unique_ptr_DictionaryValue>,
    __last: *mut pair<String16, unique_ptr_DictionaryValue>,
    __value: *const pair<String16, unique_ptr_DictionaryValue>,
    __proj: __identity,
) -> *mut pair<String16, unique_ptr_DictionaryValue> {
    __find_generic_288f(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_836d(
    __first: *mut shared_ptr<BackingStore, *mut BackingStore>,
    __last: *mut shared_ptr<BackingStore, *mut BackingStore>,
    __value: *const shared_ptr<BackingStore, *mut BackingStore>,
    __proj: __identity,
) -> *mut shared_ptr<BackingStore, *mut BackingStore> {
    __find_generic_715b(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_string_ptr_7fef(
    __first: *mut string,
    __last: *mut string,
    __value: *const string,
    __proj: __identity,
) -> *mut string {
    __find_generic_string_ptr_acbf(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_const_iterator_1e70(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __value: *const MapRef,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    __find_generic_const_iterator_3e61(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_c1d2(
    __first: *mut InstructionOperand,
    __last: *mut InstructionOperand,
    __value: *const InstructionOperand,
    __proj: __identity,
) -> *mut InstructionOperand {
    __find_generic_e70b(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_String16_ptr_56d6(
    __first: *mut String16,
    __last: *mut String16,
    __value: *const String16,
    __proj: __identity,
) -> *mut String16 {
    __find_generic_String16_ptr_3d0d(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_vectorized_const_u16_u16(mut __first: *const u16, __last: *const u16, __value: u16) -> *const u16 {
    {
        let unroll_count: usize = 4;
        let vec_size: usize = 16;
        let orig_first = __first;
        let values: rt::Vector<u16, 16> = rt::vector::splat::<u16, 16>(__value); // broadcast the value
        while rt::ptr_diff(__last, __first) as usize >= 4 * 16 {
            {
                let mut lhs = rt::room!([rt::Vector<u16, 16>; 4]);
                let mut i: usize = 0;
                while i != unroll_count {
                    *(&raw mut lhs as *mut rt::Vector<u16, 16>).add(i) =
                        __load_vector(__first.add(i.wrapping_mul(vec_size)));
                    i = i.wrapping_add(1);
                }
                let mut i_2: usize = 0;
                while i_2 != unroll_count {
                    {
                        let cmp_res: rt::Vector<i16, 16> =
                            rt::vector::eq(*(&raw mut lhs as *mut rt::Vector<u16, 16>).add(i_2), values);
                        if __any_of_i16_16(cmp_res) {
                            let offset = i_2.wrapping_mul(vec_size).wrapping_add(__find_first_set_i16_16(cmp_res));
                            return __first.add(offset);
                        }
                    }
                    i_2 = i_2.wrapping_add(1);
                }
                __first = __first.add(4 * 16);
            }
        }
        // check the remaining 0-3 vectors
        while rt::ptr_diff(__last, __first) as usize >= vec_size {
            {
                let cmp_res_2: rt::Vector<i16, 16> = rt::vector::eq(__load_vector(__first), values);
                if __any_of_i16_16(cmp_res_2) {
                    return __first.add(__find_first_set_i16_16(cmp_res_2));
                }
            }
            __first = __first.add(vec_size);
        }
        if rt::ptr_diff(__last, __first) == 0 {
            return __first;
        }
        // Check if we can load elements in front of the current pointer. If that's the case load a vector at
        // (last - vector_size) to check the remaining elements
        if rt::ptr_diff(__first, orig_first) as usize >= vec_size {
            __first = __last.offset((vec_size as isize).wrapping_neg());
            return __first.add(__find_first_set_i16_16(rt::vector::eq(__load_vector(__first), values)));
        }
    }
    let proj = rt::room!(__identity);
    __Cr___find_generic_T_T_T___identity_ref_51_a41f5(__first, __last, &raw const __value, proj)
}

#[inline]
pub unsafe fn __find_vectorized_const_usize_usize(
    mut __first: *const usize,
    __last: *const usize,
    __value: usize,
) -> *const usize {
    {
        let unroll_count: usize = 4;
        let vec_size: usize = 4;
        let orig_first = __first;
        let values: rt::Vector<u64, 4> = rt::vector::splat::<u64, 4>(__value as u64); // broadcast the value
        while rt::ptr_diff(__last, __first) as usize >= 4 * 4 {
            {
                let mut lhs = rt::room!([rt::Vector<u64, 4>; 4]);
                let mut i: usize = 0;
                while i != unroll_count {
                    *(&raw mut lhs as *mut rt::Vector<u64, 4>).add(i) =
                        __load_vector_usizex4_const_usize_ptr(__first.add(i.wrapping_mul(vec_size)));
                    i = i.wrapping_add(1);
                }
                let mut i_2: usize = 0;
                while i_2 != unroll_count {
                    {
                        let cmp_res: rt::x86::__m256i =
                            rt::vector::eq(*(&raw mut lhs as *mut rt::Vector<u64, 4>).add(i_2), values);
                        if __any_of_isize_4(cmp_res) {
                            let offset = i_2.wrapping_mul(vec_size).wrapping_add(__find_first_set_isize_4(cmp_res));
                            return __first.add(offset);
                        }
                    }
                    i_2 = i_2.wrapping_add(1);
                }
                __first = __first.add(4 * 4);
            }
        }
        // check the remaining 0-3 vectors
        while rt::ptr_diff(__last, __first) as usize >= vec_size {
            {
                let cmp_res_2: rt::x86::__m256i =
                    rt::vector::eq(__load_vector_usizex4_const_usize_ptr(__first), values);
                if __any_of_isize_4(cmp_res_2) {
                    return __first.add(__find_first_set_isize_4(cmp_res_2));
                }
            }
            __first = __first.add(vec_size);
        }
        if rt::ptr_diff(__last, __first) == 0 {
            return __first;
        }
        // Check if we can load elements in front of the current pointer. If that's the case load a vector at
        // (last - vector_size) to check the remaining elements
        if rt::ptr_diff(__first, orig_first) as usize >= vec_size {
            __first = __last.offset((vec_size as isize).wrapping_neg());
            return __first
                .add(__find_first_set_isize_4(rt::vector::eq(__load_vector_usizex4_const_usize_ptr(__first), values)));
        }
    }
    let proj = rt::room!(__identity);
    __find_generic_const_usize_ptr_6fe7(__first, __last, &raw const __value, proj)
}

#[inline]
pub unsafe fn __find_vectorized_usize_usize(mut __first: *mut usize, __last: *mut usize, __value: usize) -> *mut usize {
    {
        let unroll_count: usize = 4;
        let vec_size: usize = 4;
        let orig_first = __first;
        let values: rt::Vector<u64, 4> = rt::vector::splat::<u64, 4>(__value as u64); // broadcast the value
        while rt::ptr_diff(__last, __first) as usize >= 4 * 4 {
            {
                let mut lhs = rt::room!([rt::Vector<u64, 4>; 4]);
                let mut i: usize = 0;
                while i != unroll_count {
                    *(&raw mut lhs as *mut rt::Vector<u64, 4>).add(i) =
                        __load_vector_usizex4_usize_ptr(__first.add(i.wrapping_mul(vec_size)));
                    i = i.wrapping_add(1);
                }
                let mut i_2: usize = 0;
                while i_2 != unroll_count {
                    {
                        let cmp_res: rt::x86::__m256i =
                            rt::vector::eq(*(&raw mut lhs as *mut rt::Vector<u64, 4>).add(i_2), values);
                        if __any_of_isize_4(cmp_res) {
                            let offset = i_2.wrapping_mul(vec_size).wrapping_add(__find_first_set_isize_4(cmp_res));
                            return __first.add(offset);
                        }
                    }
                    i_2 = i_2.wrapping_add(1);
                }
                __first = __first.add(4 * 4);
            }
        }
        // check the remaining 0-3 vectors
        while rt::ptr_diff(__last, __first) as usize >= vec_size {
            {
                let cmp_res_2: rt::x86::__m256i = rt::vector::eq(__load_vector_usizex4_usize_ptr(__first), values);
                if __any_of_isize_4(cmp_res_2) {
                    return __first.add(__find_first_set_isize_4(cmp_res_2));
                }
            }
            __first = __first.add(vec_size);
        }
        if rt::ptr_diff(__last, __first) == 0 {
            return __first;
        }
        // Check if we can load elements in front of the current pointer. If that's the case load a vector at
        // (last - vector_size) to check the remaining elements
        if rt::ptr_diff(__first, orig_first) as usize >= vec_size {
            __first = __last.offset((vec_size as isize).wrapping_neg());
            return __first
                .add(__find_first_set_isize_4(rt::vector::eq(__load_vector_usizex4_usize_ptr(__first), values)));
        }
    }
    let proj = rt::room!(__identity);
    __find_generic_usize_ptr_9c99(__first, __last, &raw const __value, proj)
}

/// trivially equality comparable implementations
#[inline]
pub unsafe fn __find_const_i8_i8___identity_0(
    __first: *const i8,
    __last: *const i8,
    __value: i8,
    p4: __identity,
) -> *const i8 {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = __constexpr_memchr_i8_ptr(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_const_u16_u16___identity_0(
    __first: *const u16,
    __last: *const u16,
    __value: u16,
    p4: __identity,
) -> *const u16 {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    __find_vectorized_const_u16_u16(__first, __last, __value)
}

#[inline]
pub unsafe fn __find_const_usize_usize___identity_0(
    __first: *const usize,
    __last: *const usize,
    __value: usize,
    p4: __identity,
) -> *const usize {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    __find_vectorized_const_usize_usize(__first, __last, __value)
}

#[inline]
pub unsafe fn __find_db3a(
    __first: *const ExternalPointerTag,
    __last: *const ExternalPointerTag,
    __value: *const ExternalPointerTag,
    p4: __identity,
) -> *const ExternalPointerTag {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __Cr___find_generic_T_T_T___identity_ref_51_a41f5(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn __find_a016(
    __first: *const *mut BasePage,
    __last: *const *mut BasePage,
    __value: *const *mut BasePage,
    p4: __identity,
) -> *const *mut BasePage {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic_1052(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn __find_i32_i32___identity_0(
    __first: *mut i32,
    __last: *mut i32,
    __value: i32,
    p4: __identity,
) -> *mut i32 {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = __constexpr_wmemchr_i32_i32(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_usize_usize___identity_0(
    __first: *mut usize,
    __last: *mut usize,
    __value: usize,
    p4: __identity,
) -> *mut usize {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    __find_vectorized_usize_usize(__first, __last, __value)
}

#[inline]
pub unsafe fn __find_fn_fn___identity_0(
    __first: *mut Option<unsafe fn(*mut Isolate)>,
    __last: *mut Option<unsafe fn(*mut Isolate)>,
    __value: *const Option<unsafe fn(*mut Isolate)>,
    p4: __identity,
) -> *mut Option<unsafe fn(*mut Isolate)> {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic_fn_ptr_fn_ptr_fn___identity(__first, __last, __value, proj)
}

/// public API
#[inline]
pub unsafe fn find_const_i8_ptr_i8(__first: *const i8, __last: *const i8, __value: i8) -> *const i8 {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_fbe6d::<i8>(
        __first,
        __find_const_i8_i8___identity_0(
            __Cr___unwrap_iter_T_62_5a597::<*const i8>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*const i8>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_const_u8_ptr_i8(__first: *const u8, __last: *const u8, __value: *const i8) -> *const u8 {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_fbe6d::<u8>(
        __first,
        __find_const_u8_ptr_f393(
            __Cr___unwrap_iter_T_62_5a597::<*const u8>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*const u8>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_const_u16_ptr_i8(__first: *const u16, __last: *const u16, __value: *const i8) -> *const u16 {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_fbe6d::<u16>(
        __first,
        __find_const_u16_ptr_9bfd(
            __Cr___unwrap_iter_T_62_5a597::<*const u16>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*const u16>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_0163(
    __first: *const SpeculationMode,
    __last: *const SpeculationMode,
    __value: SpeculationMode,
) -> *const SpeculationMode {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_fbe6d::<SpeculationMode>(
        __first,
        __Cr___find_T_T_T___identity_ref_123_b4a03::<SpeculationMode>(
            __Cr___unwrap_iter_T_62_5a597::<*const SpeculationMode>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*const SpeculationMode>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_const_MapRef_ptr_MapRef(
    __first: *const MapRef,
    __last: *const MapRef,
    __value: *const MapRef,
) -> *const MapRef {
    let mut proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_fbe6d::<MapRef>(
        __first,
        __find_const_MapRef_ptr_bcb0(
            __Cr___unwrap_iter_T_62_5a597::<*const MapRef>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*const MapRef>(__last),
            __value,
            &raw mut proj,
        ),
    )
}

#[inline]
pub unsafe fn find_const_OpIndex_ptr_OpIndex(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __value: *const OpIndex,
) -> *const OpIndex {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_fbe6d::<OpIndex>(
        __first,
        __find_5d99(
            __Cr___unwrap_iter_T_62_5a597::<*const OpIndex>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*const OpIndex>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_c8a0(
    __first: *const *const BasicBlock,
    __last: *const *const BasicBlock,
    __value: *const *const BasicBlock,
) -> *const *const BasicBlock {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_fbe6d::<*const BasicBlock>(
        __first,
        __Cr___find_T_T_T___identity_ref_123_b0853::<BasicBlock>(
            __Cr___unwrap_iter_T_62_5a597::<*const *const BasicBlock>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*const *const BasicBlock>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_const_i8_ptr_i8(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __value: i8,
) -> __wrap_iter<*const i8> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<i8>(
        __first,
        __find_const_i8_i8___identity_0(
            __Cr___unwrap_iter_T_62_94129::<*const i8>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const i8>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_c203(
    __first: __wrap_iter<*const *const HeapObjectHeader>,
    __last: __wrap_iter<*const *const HeapObjectHeader>,
    __value: *const *const HeapObjectHeader,
) -> __wrap_iter<*const *const HeapObjectHeader> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<*const HeapObjectHeader>(
        __first,
        __Cr___find_T_T_T___identity_ref_123_b0853::<HeapObjectHeader>(
            __Cr___unwrap_iter_T_62_94129::<*const *const HeapObjectHeader>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const *const HeapObjectHeader>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_2839(
    __first: __wrap_iter<*const usize>,
    __last: __wrap_iter<*const usize>,
    __value: usize,
) -> __wrap_iter<*const usize> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<usize>(
        __first,
        __find_const_usize_usize___identity_0(
            __Cr___unwrap_iter_T_62_94129::<*const usize>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const usize>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_b11f(
    __first: __wrap_iter<*const u16>,
    __last: __wrap_iter<*const u16>,
    __value: *const ExternalPointerTag,
) -> __wrap_iter<*const u16> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<ExternalPointerTag>(
        __first,
        __find_db3a(
            __Cr___unwrap_iter_T_62_94129::<*const ExternalPointerTag>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const ExternalPointerTag>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_cf8d(
    __first: __wrap_iter<*const *mut BasePage>,
    __last: __wrap_iter<*const *mut BasePage>,
    __value: *const *mut BasePage,
) -> __wrap_iter<*const *mut BasePage> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<*mut BasePage>(
        __first,
        __find_a016(
            __Cr___unwrap_iter_T_62_94129::<*const *mut BasePage>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const *mut BasePage>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_effb(
    __first: __wrap_iter<*mut *mut StatsCollector_AllocationObserver>,
    __last: __wrap_iter<*mut *mut StatsCollector_AllocationObserver>,
    __value: *const *mut rt::c_void,
) -> __wrap_iter<*mut *mut StatsCollector_AllocationObserver> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<*mut StatsCollector_AllocationObserver>(
        __first,
        __find_219f(
            __Cr___unwrap_iter_T_62_94129::<*mut *mut StatsCollector_AllocationObserver>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut *mut StatsCollector_AllocationObserver>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_i32_ptr_i32(
    __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __value: i32,
) -> __wrap_iter<*mut i32> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<i32>(
        __first,
        __find_i32_i32___identity_0(
            __Cr___unwrap_iter_T_62_94129::<*mut i32>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut i32>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_3642(
    __first: __wrap_iter_2cb0,
    __last: __wrap_iter_2cb0,
    __value: *const pair<String16, unique_ptr_DictionaryValue>,
) -> __wrap_iter_2cb0 {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<pair<String16, unique_ptr_DictionaryValue>>(
        __first,
        __find_3b88(
            __Cr___unwrap_iter_T_62_94129::<*mut pair<String16, unique_ptr_DictionaryValue>>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut pair<String16, unique_ptr_DictionaryValue>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_1b6b(
    __first: __wrap_iter<*mut shared_ptr<BackingStore, *mut BackingStore>>,
    __last: __wrap_iter<*mut shared_ptr<BackingStore, *mut BackingStore>>,
    __value: *const shared_ptr<BackingStore, *mut BackingStore>,
) -> __wrap_iter<*mut shared_ptr<BackingStore, *mut BackingStore>> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<shared_ptr<BackingStore, *mut BackingStore>>(
        __first,
        __find_836d(
            __Cr___unwrap_iter_T_62_94129::<*mut shared_ptr<BackingStore, *mut BackingStore>>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut shared_ptr<BackingStore, *mut BackingStore>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_string_ptr_string(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __value: *const string,
) -> __wrap_iter<*mut string> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<string>(
        __first,
        __find_string_ptr_7fef(
            __Cr___unwrap_iter_T_62_94129::<*mut string>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut string>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_usize_ptr_usize(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    __value: usize,
) -> __wrap_iter<*mut usize> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<usize>(
        __first,
        __find_usize_usize___identity_0(
            __Cr___unwrap_iter_T_62_94129::<*mut usize>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut usize>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_1e5c(
    __first: __wrap_iter<*mut String16>,
    __last: __wrap_iter<*mut String16>,
    __value: *const String16,
) -> __wrap_iter<*mut String16> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<String16>(
        __first,
        __find_String16_ptr_56d6(
            __Cr___unwrap_iter_T_62_94129::<*mut String16>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut String16>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_fn_ptr_fn(
    __first: __wrap_iter<*mut Option<unsafe fn(*mut Isolate)>>,
    __last: __wrap_iter<*mut Option<unsafe fn(*mut Isolate)>>,
    __value: *const Option<unsafe fn(*mut Isolate)>,
) -> __wrap_iter<*mut Option<unsafe fn(*mut Isolate)>> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<Option<unsafe fn(*mut Isolate)>>(
        __first,
        __find_fn_fn___identity_0(
            __Cr___unwrap_iter_T_62_94129::<*mut Option<unsafe fn(*mut Isolate)>>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut Option<unsafe fn(*mut Isolate)>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_const_iterator_MapRef(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __value: *const MapRef,
) -> ZoneCompactSet_MapRef_const_iterator {
    let mut proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_2e6a1::<ZoneCompactSet_MapRef_const_iterator>(
        __first,
        __find_const_iterator_1e70(
            __Cr___unwrap_iter_T_62_4b333::<ZoneCompactSet_MapRef_const_iterator>(__first),
            __Cr___unwrap_iter_T_62_4b333::<ZoneCompactSet_MapRef_const_iterator>(__last),
            __value,
            &raw mut proj,
        ),
    )
}

#[inline]
pub unsafe fn find_96d7(
    __first: *mut InstructionOperand,
    __last: *mut InstructionOperand,
    __value: *const InstructionOperand,
) -> *mut InstructionOperand {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_3dc93::<InstructionOperand>(
        __first,
        __find_c1d2(
            __Cr___unwrap_iter_T_62_5a597::<*mut InstructionOperand>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*mut InstructionOperand>(__last),
            __value,
            proj,
        ),
    )
}
