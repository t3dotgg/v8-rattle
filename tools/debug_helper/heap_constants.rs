// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/heap-constants.cc, tools/debug_helper/heap-constants.h

use crate::gen_::tools::debug_helper::heap_constants_gen::{
    FindKnownMapInstanceTypeInMapSpace, FindKnownMapInstanceTypeInOldSpace, FindKnownMapInstanceTypeInReadOnlySpace,
    FindKnownObjectInMapSpace, FindKnownObjectInOldSpace, FindKnownObjectInReadOnlySpace,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::vector_u16;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::debug_helper::HeapAddresses;

// ===== End of generated functions. ===========================================

/// Returns a descriptive string if the given address matches a known object, or
/// an empty string otherwise.
pub unsafe fn FindKnownObject(ret: *mut basic_string<i8>, address: usize, heap_addresses: *const HeapAddresses) {
    let containing_page = MemoryChunk::address(MemoryChunk::FromAddress(address));
    let offset_in_page = MemoryChunk::AddressToOffset(address) as usize;
    // If there's a match with a known page, then search only that page.
    if containing_page == (*heap_addresses).map_space_first_page {
        FindKnownObjectInMapSpace(ret, offset_in_page);
        return;
    }
    if containing_page == (*heap_addresses).old_space_first_page {
        FindKnownObjectInOldSpace(ret, offset_in_page);
        return;
    }
    if containing_page == (*heap_addresses).read_only_space_first_page {
        FindKnownObjectInReadOnlySpace(ret, offset_in_page);
        return;
    }
    // For any unknown pages, compile a list of things this object might be.
    <basic_string<i8>>::ctor(ret);
    let _result = rt::guard(ret);
    if (*heap_addresses).map_space_first_page == 0 {
        rt::local!(sub_result, basic_string<i8>);
        FindKnownObjectInMapSpace(sub_result, offset_in_page);
        let _sub_result = rt::guard(sub_result);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(sub_result) {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"maybe ".as_ptr(), sub_result);
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
            }
        }
    }
    if (*heap_addresses).old_space_first_page == 0 {
        rt::local!(sub_result, basic_string<i8>);
        FindKnownObjectInOldSpace(sub_result, offset_in_page);
        let _sub_result_2 = rt::guard(sub_result);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(sub_result) {
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_3.p(),
                            {
                                if <basic_string<i8>>::__Cr_empty_const_672c8(ret) {
                                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                                } else {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_4.p(),
                                        ret,
                                        c", ".as_ptr(),
                                    );
                                }
                                t_4.live()
                            },
                            c"maybe ".as_ptr(),
                        );
                        t_3.live()
                    },
                    sub_result,
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, t_2.live());
            }
        }
    }
    if (*heap_addresses).read_only_space_first_page == 0 {
        rt::local!(sub_result, basic_string<i8>);
        FindKnownObjectInReadOnlySpace(sub_result, offset_in_page);
        let _sub_result_3 = rt::guard(sub_result);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(sub_result) {
            {
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_5.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_6.p(),
                            {
                                if <basic_string<i8>>::__Cr_empty_const_672c8(ret) {
                                    <basic_string<i8>>::ctor_0(t_7.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                                } else {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_7.p(),
                                        ret,
                                        c", ".as_ptr(),
                                    );
                                }
                                t_7.live()
                            },
                            c"maybe ".as_ptr(),
                        );
                        t_6.live()
                    },
                    sub_result,
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, t_5.live());
            }
        }
    }
    core::mem::forget(_result);
}

/// Returns information about the instance type of the Map at the given address,
/// based on the list of known Maps.
pub unsafe fn FindKnownMapInstanceTypes(
    ret: *mut KnownInstanceType,
    address: usize,
    heap_addresses: *const HeapAddresses,
) {
    let containing_page = MemoryChunk::address(MemoryChunk::FromAddress(address));
    let offset_in_page = MemoryChunk::AddressToOffset(address) as usize;
    // If there's a match with a known page, then search only that page.
    if containing_page == (*heap_addresses).map_space_first_page {
        KnownInstanceType::ctor(ret, FindKnownMapInstanceTypeInMapSpace(offset_in_page));
        return;
    }
    if containing_page == (*heap_addresses).old_space_first_page {
        KnownInstanceType::ctor(ret, FindKnownMapInstanceTypeInOldSpace(offset_in_page));
        return;
    }
    if containing_page == (*heap_addresses).read_only_space_first_page {
        KnownInstanceType::ctor(ret, FindKnownMapInstanceTypeInReadOnlySpace(offset_in_page));
        return;
    }
    // For any unknown pages, compile a list of things this object might be.
    *ret = KnownInstanceType::new();
    let _result = rt::guard(ret);
    if (*heap_addresses).map_space_first_page == 0 {
        let sub_result = FindKnownMapInstanceTypeInMapSpace(offset_in_page);
        if sub_result >= 0 {
            vector_u16::__Cr_push_back_T_780bf(&raw mut (*ret).types, sub_result as InstanceType);
        }
    }
    if (*heap_addresses).old_space_first_page == 0 {
        let sub_result = FindKnownMapInstanceTypeInOldSpace(offset_in_page);
        if sub_result >= 0 {
            vector_u16::__Cr_push_back_T_780bf(&raw mut (*ret).types, sub_result as InstanceType);
        }
    }
    if (*heap_addresses).read_only_space_first_page == 0 {
        let sub_result = FindKnownMapInstanceTypeInReadOnlySpace(offset_in_page);
        if sub_result >= 0 {
            vector_u16::__Cr_push_back_T_780bf(&raw mut (*ret).types, sub_result as InstanceType);
        }
    }
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownInstanceType {
    pub confidence: KnownInstanceType_Confidence,
    pub types: vector_u16,
}

impl rt::Destroy for KnownInstanceType {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnownInstanceType) { KnownInstanceType::dtor(this) }
}

impl KnownInstanceType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_u16::__Cr_dtor_6810b(&raw mut (*this).types); }
}

pub type KnownInstanceType_Confidence = i32;
pub mod known_instance_type_confidence {
    pub const kLow: i32 = 0;
    pub const kHigh: i32 = 1;
}

impl KnownInstanceType {
    #[inline]
    pub unsafe fn new() -> Self { Self { confidence: known_instance_type_confidence::kLow, types: vector_u16::new() } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, type_: i32) {
        *this = Self::new();
        if type_ >= 0 {
            (*this).confidence = known_instance_type_confidence::kHigh;
            vector_u16::__Cr_push_back_T_780bf(&raw mut (*this).types, type_ as InstanceType);
        }
    }
}
