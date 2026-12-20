// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/heap-constants.cc, tools/debug_helper/heap-constants.h

use crate::gen_::tools::debug_helper::heap_constants_gen::{
    find_known_map_instance_type_in_map_space, find_known_map_instance_type_in_old_space,
    find_known_map_instance_type_in_read_only_space, find_known_object_in_map_space, find_known_object_in_old_space,
    find_known_object_in_read_only_space,
};
use crate::lib::memory::allocator;
use crate::lib::string::{add_copy, add_copy_copy_str, add_str_copy, add_str_string, string};
use crate::lib::vector::vector;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::debug_helper::HeapAddresses;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownInstanceType {
    pub confidence: KnownInstanceTypeConfidence,
    pub types: vector<u16, allocator<u16>>,
}

impl KnownInstanceType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<u16, allocator<u16>>::destroy(&raw mut (*this).types); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KnownInstanceTypeConfidence {
    Low,
    High,
}

impl KnownInstanceType {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { confidence: KnownInstanceTypeConfidence::Low, types: vector::<u16, allocator<u16>>::new() }
    }

    #[inline]
    pub unsafe fn from_i32(type_: i32) -> Self {
        let mut this = Self::new();
        if type_ >= 0 {
            this.confidence = KnownInstanceTypeConfidence::High;
            vector::<u16, allocator<u16>>::push_back_move(&raw mut this.types, type_ as InstanceType);
        }
        this
    }
}

impl rt::Destroy for KnownInstanceType {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnownInstanceType) { KnownInstanceType::destroy(this) }
}

// ===== End of generated functions. ===========================================

/// Returns a descriptive string if the given address matches a known object, or
/// an empty string otherwise.
pub unsafe fn find_known_object(ret: *mut string, address: usize, heap_addresses: *const HeapAddresses) {
    let containing_page = MemoryChunk::address(MemoryChunk::from_address(address));
    let offset_in_page = MemoryChunk::address_to_offset(address) as usize;
    // If there's a match with a known page, then search only that page.
    if containing_page == (*heap_addresses).map_space_first_page {
        find_known_object_in_map_space(ret, offset_in_page);
        return;
    }
    if containing_page == (*heap_addresses).old_space_first_page {
        find_known_object_in_old_space(ret, offset_in_page);
        return;
    }
    if containing_page == (*heap_addresses).read_only_space_first_page {
        find_known_object_in_read_only_space(ret, offset_in_page);
        return;
    }
    // For any unknown pages, compile a list of things this object might be.
    *ret = string::new();
    let _result = rt::guard(ret);
    if (*heap_addresses).map_space_first_page == 0 {
        rt::object!(string, sub_result = find_known_object_in_map_space(offset_in_page));
        if !string::empty(sub_result) {
            {
                rt::temp!(t, string);
                add_str_copy(t.p(), c"maybe ".as_ptr(), sub_result);
                string::add_assign(ret, t.live());
            }
        }
    }
    if (*heap_addresses).old_space_first_page == 0 {
        rt::object!(string, sub_result = find_known_object_in_old_space(offset_in_page));
        if !string::empty(sub_result) {
            {
                rt::temp!(t, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                add_copy(
                    t_2.p(),
                    {
                        add_str_string(
                            t_3.p(),
                            {
                                if string::empty(ret) {
                                    *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                                } else {
                                    add_copy_copy_str(t.p(), ret, c", ".as_ptr());
                                }
                                t.live()
                            },
                            c"maybe ".as_ptr(),
                        );
                        t_3.live()
                    },
                    sub_result,
                );
                string::assign_move(ret, t_2.live());
            }
        }
    }
    if (*heap_addresses).read_only_space_first_page == 0 {
        rt::object!(string, sub_result = find_known_object_in_read_only_space(offset_in_page));
        if !string::empty(sub_result) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                add_copy(
                    t_3.p(),
                    {
                        add_str_string(
                            t_2.p(),
                            {
                                if string::empty(ret) {
                                    *t.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                                } else {
                                    add_copy_copy_str(t.p(), ret, c", ".as_ptr());
                                }
                                t.live()
                            },
                            c"maybe ".as_ptr(),
                        );
                        t_2.live()
                    },
                    sub_result,
                );
                string::assign_move(ret, t_3.live());
            }
        }
    }
    core::mem::forget(_result);
}

/// Returns information about the instance type of the Map at the given address,
/// based on the list of known Maps.
pub unsafe fn find_known_map_instance_types(
    ret: *mut KnownInstanceType,
    address: usize,
    heap_addresses: *const HeapAddresses,
) {
    let containing_page = MemoryChunk::address(MemoryChunk::from_address(address));
    let offset_in_page = MemoryChunk::address_to_offset(address) as usize;
    // If there's a match with a known page, then search only that page.
    if containing_page == (*heap_addresses).map_space_first_page {
        *ret = KnownInstanceType::from_i32(find_known_map_instance_type_in_map_space(offset_in_page));
        return;
    }
    if containing_page == (*heap_addresses).old_space_first_page {
        *ret = KnownInstanceType::from_i32(find_known_map_instance_type_in_old_space(offset_in_page));
        return;
    }
    if containing_page == (*heap_addresses).read_only_space_first_page {
        *ret = KnownInstanceType::from_i32(find_known_map_instance_type_in_read_only_space(offset_in_page));
        return;
    }
    // For any unknown pages, compile a list of things this object might be.
    *ret = KnownInstanceType::new();
    let _result = rt::guard(ret);
    if (*heap_addresses).map_space_first_page == 0 {
        let sub_result = find_known_map_instance_type_in_map_space(offset_in_page);
        if sub_result >= 0 {
            vector::<u16, allocator<u16>>::push_back_move(&raw mut (*ret).types, sub_result as InstanceType);
        }
    }
    if (*heap_addresses).old_space_first_page == 0 {
        let sub_result = find_known_map_instance_type_in_old_space(offset_in_page);
        if sub_result >= 0 {
            vector::<u16, allocator<u16>>::push_back_move(&raw mut (*ret).types, sub_result as InstanceType);
        }
    }
    if (*heap_addresses).read_only_space_first_page == 0 {
        let sub_result = find_known_map_instance_type_in_read_only_space(offset_in_page);
        if sub_result >= 0 {
            vector::<u16, allocator<u16>>::push_back_move(&raw mut (*ret).types, sub_result as InstanceType);
        }
    }
    core::mem::forget(_result);
}
