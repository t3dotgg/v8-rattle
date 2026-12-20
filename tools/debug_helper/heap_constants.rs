// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/heap-constants.cc, tools/debug_helper/heap-constants.h

use crate::gen_::tools::debug_helper::heap_constants_gen::{
    FindKnownMapInstanceTypeInMapSpace, FindKnownMapInstanceTypeInOldSpace, FindKnownMapInstanceTypeInReadOnlySpace,
    FindKnownObjectInMapSpace, FindKnownObjectInOldSpace, FindKnownObjectInReadOnlySpace,
};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, string,
};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__vector::vector::vector_InstanceType;
use crate::tools::debug_helper::debug_helper::HeapAddresses;

pub unsafe fn FindKnownObject(ret: *mut string, address: usize, heap_addresses: *const HeapAddresses) {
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
    string::ctor(ret);
    let _result = rt::guard(ret);
    if (*heap_addresses).map_space_first_page == 0 {
        let mut sub_result = rt::room!(string);
        FindKnownObjectInMapSpace(&raw mut sub_result, offset_in_page);
        let _sub_result = rt::guard(&raw mut sub_result);
        if !string::empty(&raw const sub_result) {
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"maybe ".as_ptr(), &raw const sub_result);
                string::op_add_assign_string_ref(ret, t_1.live())
            };
        }
    }
    if (*heap_addresses).old_space_first_page == 0 {
        let mut sub_result = rt::room!(string);
        FindKnownObjectInOldSpace(&raw mut sub_result, offset_in_page);
        let _sub_result_2 = rt::guard(&raw mut sub_result);
        if !string::empty(&raw const sub_result) {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_3.p(),
                            {
                                if string::empty(ret) {
                                    string::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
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
                    &raw const sub_result,
                );
                string::__Cr_op_assign_string_ref_7549b(ret, t_2.live())
            };
        }
    }
    if (*heap_addresses).read_only_space_first_page == 0 {
        let mut sub_result = rt::room!(string);
        FindKnownObjectInReadOnlySpace(&raw mut sub_result, offset_in_page);
        let _sub_result_3 = rt::guard(&raw mut sub_result);
        if !string::empty(&raw const sub_result) {
            {
                rt::temp!(t_7, string);
                rt::temp!(t_6, string);
                rt::temp!(t_5, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_5.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_6.p(),
                            {
                                if string::empty(ret) {
                                    string::ctor_0(t_7.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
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
                    &raw const sub_result,
                );
                string::__Cr_op_assign_string_ref_7549b(ret, t_5.live())
            };
        }
    }
    _result.forget();
}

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
            vector_InstanceType::push_back(&raw mut (*ret).types, &mut (sub_result as InstanceType));
        }
    }
    if (*heap_addresses).old_space_first_page == 0 {
        let sub_result = FindKnownMapInstanceTypeInOldSpace(offset_in_page);
        if sub_result >= 0 {
            vector_InstanceType::push_back(&raw mut (*ret).types, &mut (sub_result as InstanceType));
        }
    }
    if (*heap_addresses).read_only_space_first_page == 0 {
        let sub_result = FindKnownMapInstanceTypeInReadOnlySpace(offset_in_page);
        if sub_result >= 0 {
            vector_InstanceType::push_back(&raw mut (*ret).types, &mut (sub_result as InstanceType));
        }
    }
    _result.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownInstanceType {
    pub confidence: KnownInstanceType_Confidence,
    pub types: vector_InstanceType,
}

impl rt::Destroy for KnownInstanceType {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnownInstanceType) { KnownInstanceType::dtor(this) }
}

impl KnownInstanceType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_InstanceType::dtor(&raw mut (*this).types); }
}

pub type KnownInstanceType_Confidence = i32;
pub mod known_instance_type_confidence {
    pub const kLow: i32 = 0;
    pub const kHigh: i32 = 1;
}

impl KnownInstanceType {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { confidence: known_instance_type_confidence::kLow, types: vector_InstanceType::new() }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, type_: i32) {
        *this = Self::new();
        if type_ >= 0 {
            (*this).confidence = known_instance_type_confidence::kHigh;
            vector_InstanceType::push_back(&raw mut (*this).types, &mut (type_ as InstanceType));
        }
    }
}
