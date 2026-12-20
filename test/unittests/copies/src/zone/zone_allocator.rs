// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-allocator.h

use crate::src::copies::lib::__tree::__tree_node_i32_void_ptr;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocator_i32, ZoneAllocator___tree_node_i32_void_ptr, ZoneIntAllocator,
};
use crate::test_::common::copies::lib::__tree::__tree_node___value_type_i32_u32_void_ptr;
use crate::test_::unittests::copies::lib::list::__list_node_i32_void_ptr;
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___list_node_i32_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5bdf {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_i32_u32 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_3273a {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_4ea8c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_a532d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_d3da9 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_0dc89 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_3d5ba {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_46c4 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_SnapshotTableEntry_bool_KeyData {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_SnapshotTableEntry_i32_Data_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_SnapshotTableEntry_i32_Data {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_41c3 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_SnapshotTableEntry_i32_NoKeyData {
    pub zone_: *mut Zone,
}

impl ZoneAllocator___list_node_i32_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5bdf {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_i32_u32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_3273a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_4ea8c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_a532d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_d3da9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_0dc89 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_3d5ba {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_46c4 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_SnapshotTableEntry_bool_KeyData {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_SnapshotTableEntry_i32_Data_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_SnapshotTableEntry_i32_Data {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_41c3 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_SnapshotTableEntry_i32_NoKeyData {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___list_node_i32_void_ptr {
    #[inline]
    pub unsafe fn new_i32(other: ZoneIntAllocator) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_5bdf {
    #[inline]
    pub unsafe fn new_pair_const_i32_u32(other: ZoneAllocator_pair_const_i32_u32) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_3273a {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_4ea8c) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_a532d {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_d3da9) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_0dc89 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_3d5ba) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_46c4 {
    #[inline]
    pub unsafe fn new_SnapshotTableEntry_bool_KeyData(other: ZoneAllocator_SnapshotTableEntry_bool_KeyData) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_SnapshotTableEntry_i32_Data_ptr {
    #[inline]
    pub unsafe fn new_SnapshotTableEntry_i32_Data(other: ZoneAllocator_SnapshotTableEntry_i32_Data) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_41c3 {
    #[inline]
    pub unsafe fn new_SnapshotTableEntry_i32_NoKeyData(other: ZoneAllocator_SnapshotTableEntry_i32_NoKeyData) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator___list_node_i32_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __list_node_i32_void_ptr {
        Zone::internal_AllocateArray_eca7_usize_115_beca7((*this).zone_, length)
    }
}

impl ZoneAllocator_5bdf {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        Zone::AllocateArray_7456((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_3273a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
        Zone::AllocateArray_SnapshotData_ptr_8361((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_4ea8c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTable_bool_KeyData_SnapshotData {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_9e660((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_a532d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
        Zone::AllocateArray_SnapshotData_ptr_a10e((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_d3da9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTable_i32_Data_SnapshotData {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_d8ba5((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_0dc89 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTable_i32_SnapshotData {
        Zone::AllocateArray_SnapshotData_ptr_b1f6((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_3d5ba {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTable_i32_SnapshotData {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_cd42f((*this).zone_, length)
    }
}

impl ZoneAllocator_46c4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_bool_KeyData {
        Zone::AllocateArray_a11f((*this).zone_, length)
    }
}

impl ZoneAllocator_SnapshotTableEntry_bool_KeyData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_bool_KeyData {
        Zone::AllocateArray_1f05((*this).zone_, length)
    }
}

impl ZoneAllocator_SnapshotTableEntry_i32_Data_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_i32_Data {
        Zone::AllocateArray_1fe4((*this).zone_, length)
    }
}

impl ZoneAllocator_SnapshotTableEntry_i32_Data {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_i32_Data {
        Zone::AllocateArray_38db((*this).zone_, length)
    }
}

impl ZoneAllocator_41c3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
        Zone::AllocateArray_7d2b((*this).zone_, length)
    }
}

impl ZoneAllocator_SnapshotTableEntry_i32_NoKeyData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_i32_NoKeyData {
        Zone::AllocateArray_c56c((*this).zone_, length)
    }
}

impl ZoneAllocator_pair_const_i32_u32 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_4ea8c {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_d3da9 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_3d5ba {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_SnapshotTableEntry_bool_KeyData {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_SnapshotTableEntry_i32_Data {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_SnapshotTableEntry_i32_NoKeyData {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

// A recycling zone allocator maintains a free list of deallocated chunks
// to reuse on subsequent allocations. The free list management is purposely
// very simple and works best for data-structures which regularly allocate and
// free blocks of similar sized memory (such as std::deque).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator___list_node_i32_void_ptr {
    pub base: ZoneAllocator___list_node_i32_void_ptr,
    pub free_list_: *mut RecyclingZoneAllocator___list_node_i32_void_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator___tree_node_i32_void_ptr {
    pub base: ZoneAllocator___tree_node_i32_void_ptr,
    pub free_list_: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861 {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_3273a,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_b519e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_afc60 {
    pub base: internal_ZoneAllocator_SnapshotData_4ea8c,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_1d722,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5 {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_a532d,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_000da,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_c6dd6 {
    pub base: internal_ZoneAllocator_SnapshotData_d3da9,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0d662,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_0dc89,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_48e7e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_c3ea9 {
    pub base: internal_ZoneAllocator_SnapshotData_3d5ba,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_43942,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_d769 {
    pub base: ZoneAllocator_46c4,
    pub free_list_: *mut RecyclingZoneAllocator_d769_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData {
    pub base: ZoneAllocator_SnapshotTableEntry_bool_KeyData,
    pub free_list_: *mut RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr {
    pub base: ZoneAllocator_SnapshotTableEntry_i32_Data_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_SnapshotTableEntry_i32_Data {
    pub base: ZoneAllocator_SnapshotTableEntry_i32_Data,
    pub free_list_: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_ef76 {
    pub base: ZoneAllocator_41c3,
    pub free_list_: *mut RecyclingZoneAllocator_ef76_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData {
    pub base: ZoneAllocator_SnapshotTableEntry_i32_NoKeyData,
    pub free_list_: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData_FreeBlock,
}

impl internal_RecyclingZoneAllocator_SnapshotData_afc60 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_4ea8c::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_1d722>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_c6dd6 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_d3da9::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0d662>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_c3ea9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_3d5ba::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_43942>(),
        }
    }
}

impl RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_SnapshotTableEntry_bool_KeyData::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_SnapshotTableEntry_i32_Data {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_SnapshotTableEntry_i32_Data::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_SnapshotTableEntry_i32_NoKeyData::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator___list_node_i32_void_ptr {
    #[inline]
    pub unsafe fn new_i32(other: RecyclingZoneAllocator_i32) -> Self {
        Self {
            base: ZoneAllocator___list_node_i32_void_ptr::new_i32(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator___list_node_i32_void_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator___tree_node_i32_void_ptr {
    #[inline]
    pub unsafe fn new_i32(other: RecyclingZoneAllocator_i32) -> Self {
        Self {
            base: ZoneAllocator___tree_node_i32_void_ptr::new_i32(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator___tree_node_i32_void_ptr_FreeBlock>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_afc60) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_3273a::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_b519e>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_c6dd6) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_a532d::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_000da>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_c3ea9) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_0dc89::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_48e7e>(),
        }
    }
}

impl RecyclingZoneAllocator_d769 {
    #[inline]
    pub unsafe fn new_SnapshotTableEntry_bool_KeyData(
        other: RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData,
    ) -> Self {
        Self {
            base: ZoneAllocator_46c4::new_SnapshotTableEntry_bool_KeyData(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_d769_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr {
    #[inline]
    pub unsafe fn new_SnapshotTableEntry_i32_Data(other: RecyclingZoneAllocator_SnapshotTableEntry_i32_Data) -> Self {
        Self {
            base: ZoneAllocator_SnapshotTableEntry_i32_Data_ptr::new_SnapshotTableEntry_i32_Data(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_ef76 {
    #[inline]
    pub unsafe fn new_SnapshotTableEntry_i32_NoKeyData(
        other: RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData,
    ) -> Self {
        Self {
            base: ZoneAllocator_41c3::new_SnapshotTableEntry_i32_NoKeyData(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_ef76_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator___list_node_i32_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut __list_node_i32_void_ptr {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut __list_node_i32_void_ptr;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator___list_node_i32_void_ptr::allocate(this as *mut ZoneAllocator___list_node_i32_void_ptr, n)
    }
}

impl RecyclingZoneAllocator___tree_node_i32_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut __tree_node_i32_void_ptr {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut __tree_node_i32_void_ptr;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator___tree_node_i32_void_ptr::allocate(this as *mut ZoneAllocator___tree_node_i32_void_ptr, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTable_bool_KeyData_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_3273a::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_3273a,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_afc60 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTable_bool_KeyData_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTable_bool_KeyData_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_4ea8c::allocate(this as *mut internal_ZoneAllocator_SnapshotData_4ea8c, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTable_i32_Data_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_a532d::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_a532d,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_c6dd6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTable_i32_Data_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTable_i32_Data_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_d3da9::allocate(this as *mut internal_ZoneAllocator_SnapshotData_d3da9, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTable_i32_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTable_i32_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_0dc89::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_0dc89,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_c3ea9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTable_i32_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTable_i32_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_3d5ba::allocate(this as *mut internal_ZoneAllocator_SnapshotData_3d5ba, n)
    }
}

impl RecyclingZoneAllocator_d769 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTableEntry_bool_KeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTableEntry_bool_KeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_46c4::allocate(this as *mut ZoneAllocator_46c4, n)
    }
}

impl RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry_bool_KeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTableEntry_bool_KeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_SnapshotTableEntry_bool_KeyData::allocate(
            this as *mut ZoneAllocator_SnapshotTableEntry_bool_KeyData,
            n,
        )
    }
}

impl RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTableEntry_i32_Data {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTableEntry_i32_Data;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_SnapshotTableEntry_i32_Data_ptr::allocate(
            this as *mut ZoneAllocator_SnapshotTableEntry_i32_Data_ptr,
            n,
        )
    }
}

impl RecyclingZoneAllocator_SnapshotTableEntry_i32_Data {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry_i32_Data {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTableEntry_i32_Data;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_SnapshotTableEntry_i32_Data::allocate(this as *mut ZoneAllocator_SnapshotTableEntry_i32_Data, n)
    }
}

impl RecyclingZoneAllocator_ef76 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTableEntry_i32_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_41c3::allocate(this as *mut ZoneAllocator_41c3, n)
    }
}

impl RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry_i32_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTableEntry_i32_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_SnapshotTableEntry_i32_NoKeyData::allocate(
            this as *mut ZoneAllocator_SnapshotTableEntry_i32_NoKeyData,
            n,
        )
    }
}

impl RecyclingZoneAllocator___list_node_i32_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut __list_node_i32_void_ptr, n: usize) {
        if size_of::<__list_node_i32_void_ptr>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator___list_node_i32_void_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator___list_node_i32_void_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator___tree_node_i32_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut __tree_node_i32_void_ptr, n: usize) {
        if size_of::<__tree_node_i32_void_ptr>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator___tree_node_i32_void_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator___tree_node_i32_void_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTable_bool_KeyData_SnapshotData, n: usize) {
        if size_of::<*mut SnapshotTable_bool_KeyData_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_b519e>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_b519e;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_afc60 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTable_bool_KeyData_SnapshotData, n: usize) {
        if size_of::<SnapshotTable_bool_KeyData_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_1d722>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_1d722;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTable_i32_Data_SnapshotData, n: usize) {
        if size_of::<*mut SnapshotTable_i32_Data_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_000da>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_000da;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_c6dd6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTable_i32_Data_SnapshotData, n: usize) {
        if size_of::<SnapshotTable_i32_Data_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0d662>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0d662;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTable_i32_SnapshotData, n: usize) {
        if size_of::<*mut SnapshotTable_i32_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_48e7e>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_48e7e;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_c3ea9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTable_i32_SnapshotData, n: usize) {
        if size_of::<SnapshotTable_i32_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_43942>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_43942;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_d769 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTableEntry_bool_KeyData, n: usize) {
        if size_of::<*mut SnapshotTableEntry_bool_KeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_d769_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_d769_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTableEntry_bool_KeyData, n: usize) {
        if size_of::<SnapshotTableEntry_bool_KeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTableEntry_i32_Data, n: usize) {
        if size_of::<*mut SnapshotTableEntry_i32_Data>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_SnapshotTableEntry_i32_Data {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTableEntry_i32_Data, n: usize) {
        if size_of::<SnapshotTableEntry_i32_Data>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_ef76 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTableEntry_i32_NoKeyData, n: usize) {
        if size_of::<*mut SnapshotTableEntry_i32_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_ef76_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_ef76_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTableEntry_i32_NoKeyData, n: usize) {
        if size_of::<SnapshotTableEntry_i32_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator___list_node_i32_void_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator___list_node_i32_void_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator___tree_node_i32_void_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_b519e {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_b519e,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_1d722 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_1d722,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_000da {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_000da,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0d662 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0d662,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_48e7e {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_48e7e,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_43942 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_43942,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_d769_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_d769_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_ef76_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_ef76_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData_FreeBlock,
    pub size: usize,
}
