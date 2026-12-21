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
use crate::lib::string::{add_str_copy, add_string, add_string_copy, add_string_string_copy, string};
use crate::lib::vector::vector;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::debug_helper::HeapAddresses;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn find_known_object_in_old_space_plain(p0: *mut string, p1: usize) {
    find_known_object_in_old_space(Ptr::new(p0), p1)
}

pub unsafe fn find_known_object_in_read_only_space_plain(p0: *mut string, p1: usize) {
    find_known_object_in_read_only_space(Ptr::new(p0), p1)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownInstanceType {
    pub confidence: KnownInstanceTypeConfidence,
    pub types: vector<u16, allocator<u16>>,
}

impl KnownInstanceType {
    #[inline]
    pub unsafe fn destroy(&self) { self.types.destroy(); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KnownInstanceTypeConfidence {
    Low,
    High,
}

impl KnownInstanceType {
    #[inline]
    pub unsafe fn new() -> Self { Self { confidence: KnownInstanceTypeConfidence::Low, types: vector::new() } }

    #[inline]
    pub unsafe fn from_i32(type_: i32) -> Self {
        let mut this = Self::new();
        if type_ >= 0 {
            this.confidence = KnownInstanceTypeConfidence::High;
            this.types.push_back_move(type_ as InstanceType);
        }
        this
    }
}

impl rt::Destroy for KnownInstanceType {
    #[inline(always)]
    unsafe fn destroy(this: *mut KnownInstanceType) { KnownInstanceType::destroy(&*this) }
}

// ===== End of generated functions. ===========================================

/// Returns a descriptive string if the given address matches a known object, or
/// an empty string otherwise.
pub unsafe fn find_known_object(ret: Ptr<string>, address: usize, heap_addresses: Ptr<HeapAddresses>) {
    let containing_page = MemoryChunk::from_address(address).address();
    let offset_in_page = MemoryChunk::address_to_offset(address) as usize;
    // If there's a match with a known page, then search only that page.
    if containing_page == heap_addresses.map_space_first_page {
        find_known_object_in_map_space(ret, offset_in_page);
        return;
    }
    if containing_page == heap_addresses.old_space_first_page {
        find_known_object_in_old_space(ret, offset_in_page);
        return;
    }
    if containing_page == heap_addresses.read_only_space_first_page {
        find_known_object_in_read_only_space(ret, offset_in_page);
        return;
    }
    // For any unknown pages, compile a list of things this object might be.
    *ret.m() = string::new();
    let _result = rt::guard(ret);
    if heap_addresses.map_space_first_page == 0 {
        rt::object!(string, sub_result = find_known_object_in_map_space(offset_in_page));
        if !sub_result.empty() {
            rt::object!(string, t = add_str_copy(c"maybe ".p(), sub_result));
            ret.add_assign(t);
        }
    }
    if heap_addresses.old_space_first_page == 0 {
        rt::object!(string, sub_result = find_known_object_in_old_space(offset_in_page));
        if !sub_result.empty() {
            rt::temp!(t, string);
            if ret.empty() {
                *t.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            } else {
                add_string_copy(t.p(), ret, c", ".p());
            }
            rt::object!(string, t_3 = add_string(t.live(), c"maybe ".p()));
            rt::object!(string, t_2 = add_string_string_copy(t_3, sub_result));
            ret.assign_move(t_2);
        }
    }
    if heap_addresses.read_only_space_first_page == 0 {
        rt::object!(string, sub_result = find_known_object_in_read_only_space(offset_in_page));
        if !sub_result.empty() {
            rt::temp!(t, string);
            if ret.empty() {
                *t.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            } else {
                add_string_copy(t.p(), ret, c", ".p());
            }
            rt::object!(string, t_2 = add_string(t.live(), c"maybe ".p()));
            rt::object!(string, t_3 = add_string_string_copy(t_2, sub_result));
            ret.assign_move(t_3);
        }
    }
    core::mem::forget(_result);
}

/// Returns information about the instance type of the Map at the given address,
/// based on the list of known Maps.
pub unsafe fn find_known_map_instance_types(
    ret: Ptr<KnownInstanceType>,
    address: usize,
    heap_addresses: Ptr<HeapAddresses>,
) {
    let containing_page = MemoryChunk::from_address(address).address();
    let offset_in_page = MemoryChunk::address_to_offset(address) as usize;
    // If there's a match with a known page, then search only that page.
    if containing_page == heap_addresses.map_space_first_page {
        *ret.m() = KnownInstanceType::from_i32(find_known_map_instance_type_in_map_space(offset_in_page));
        return;
    }
    if containing_page == heap_addresses.old_space_first_page {
        *ret.m() = KnownInstanceType::from_i32(find_known_map_instance_type_in_old_space(offset_in_page));
        return;
    }
    if containing_page == heap_addresses.read_only_space_first_page {
        *ret.m() = KnownInstanceType::from_i32(find_known_map_instance_type_in_read_only_space(offset_in_page));
        return;
    }
    // For any unknown pages, compile a list of things this object might be.
    *ret.m() = KnownInstanceType::new();
    let _result = rt::guard(ret);
    if heap_addresses.map_space_first_page == 0 {
        let sub_result = find_known_map_instance_type_in_map_space(offset_in_page);
        if sub_result >= 0 {
            ret.types.push_back_move(sub_result as InstanceType);
        }
    }
    if heap_addresses.old_space_first_page == 0 {
        let sub_result = find_known_map_instance_type_in_old_space(offset_in_page);
        if sub_result >= 0 {
            ret.types.push_back_move(sub_result as InstanceType);
        }
    }
    if heap_addresses.read_only_space_first_page == 0 {
        let sub_result = find_known_map_instance_type_in_read_only_space(offset_in_page);
        if sub_result >= 0 {
            ret.types.push_back_move(sub_result as InstanceType);
        }
    }
    core::mem::forget(_result);
}
