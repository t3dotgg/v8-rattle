// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashmap.h

use crate::src::ast::ast::{Literal, ObjectLiteral_CalculateEmitStore_Lambda};
use crate::src::ast::ast_value_factory::{
    AstRawString, AstRawStringMapMatcher, AstValueFactory_GetString_Lambda_413, AstValueFactory_GetString_Lambda_426,
};
use crate::src::base::hashmap_entry::{
    NoHashMapValue, TemplateHashMapEntry_5d08, TemplateHashMapEntry_Handle_Name_i32,
    TemplateHashMapEntry_Literal_ptr_i32, TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32,
    TemplateHashMapEntry_d008, TemplateHashMapEntry_isize_u32, TemplateHashMapEntry_usize_ObjectData_ptr,
    TemplateHashMapEntry_usize_u32, TemplateHashMapEntry_void_ptr_void_ptr,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::memory::{Free, Malloc};
use crate::src::compiler::compilation_dependencies::PendingDependencies_HandleValueEqual;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::refs_map::AddressMatcher;
use crate::src::copies::base::flags::Flags_DependencyGroup_u32;
use crate::src::debug::debug_coverage::SharedToCounterMap_Add_Lambda;
use crate::src::handles::handles::{DirectHandle_Name, DirectHandle_bff9, Handle_7125, Handle_Name};
use crate::src::interpreter::bytecode_generator::{Accessors_ClassLiteralProperty, Accessors_ObjectLiteralProperty};
use crate::src::interpreter::constant_array_builder::{
    ConstantArrayBuilder_Insert_Lambda_255, ConstantArrayBuilder_Insert_Lambda_264,
    ConstantArrayBuilder_Insert_Lambda_272, ConstantArrayBuilder_Insert_Lambda_280,
};
use crate::src::objects::keys::NameComparator;
use crate::src::objects::tagged::{Tagged_Object, Tagged_SharedFunctionInfo};
use crate::src::zone::zone::ZoneAllocationPolicy;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultAllocationPolicy {
    pub _empty: u8,
}

impl DefaultAllocationPolicy {
    #[inline(always)]
    pub unsafe fn base_AllocateArray_usize_Buffer_usize_26_6f4e4(this: *mut Self, length: usize) -> *mut usize {
        Malloc(length.wrapping_mul(size_of::<usize>())) as *mut usize
    }

    #[inline(always)]
    pub unsafe fn base_AllocateArray_usize_Buffer_usize_26_43bc9(this: *mut Self, length: usize) -> *mut usize {
        Malloc(length.wrapping_mul(size_of::<usize>())) as *mut usize
    }

    #[inline(always)]
    pub unsafe fn base_AllocateArray_usize_Buffer_usize_26_ba709(this: *mut Self, length: usize) -> *mut usize {
        Malloc(length.wrapping_mul(size_of::<usize>())) as *mut usize
    }

    #[inline(always)]
    pub unsafe fn AllocateArray_253b(this: *mut Self, length: usize) -> *mut TemplateHashMapEntry_5d08 {
        Malloc(length.wrapping_mul(size_of::<TemplateHashMapEntry_5d08>())) as *mut TemplateHashMapEntry_5d08
    }

    #[inline(always)]
    pub unsafe fn AllocateArray_7d52(this: *mut Self, length: usize) -> *mut TemplateHashMapEntry_usize_u32 {
        Malloc(length.wrapping_mul(size_of::<TemplateHashMapEntry_usize_u32>())) as *mut TemplateHashMapEntry_usize_u32
    }

    #[inline(always)]
    pub unsafe fn AllocateArray_8238(
        this: *mut Self,
        length: usize,
    ) -> *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
        Malloc(length.wrapping_mul(size_of::<TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32>()))
            as *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32
    }

    #[inline(always)]
    pub unsafe fn AllocateArray_6381(this: *mut Self, length: usize) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        Malloc(length.wrapping_mul(size_of::<TemplateHashMapEntry_void_ptr_void_ptr>()))
            as *mut TemplateHashMapEntry_void_ptr_void_ptr
    }

    #[inline(always)]
    pub unsafe fn base_DeleteArray_usize_Buffer_usize_ptr_usize_30_8d874(
        this: *mut Self,
        p: *mut usize,
        length: usize,
    ) {
        Free(p as *mut rt::c_void);
    }

    #[inline(always)]
    pub unsafe fn base_DeleteArray_usize_Buffer_usize_ptr_usize_30_59a33(
        this: *mut Self,
        p: *mut usize,
        length: usize,
    ) {
        Free(p as *mut rt::c_void);
    }

    #[inline(always)]
    pub unsafe fn base_DeleteArray_usize_Buffer_usize_ptr_usize_30_a3fd3(
        this: *mut Self,
        p: *mut usize,
        length: usize,
    ) {
        Free(p as *mut rt::c_void);
    }

    #[inline(always)]
    pub unsafe fn DeleteArray_66f0(this: *mut Self, p: *mut TemplateHashMapEntry_5d08, length: usize) {
        Free(p as *mut rt::c_void);
    }

    #[inline(always)]
    pub unsafe fn DeleteArray_810b(this: *mut Self, p: *mut TemplateHashMapEntry_usize_u32, length: usize) {
        Free(p as *mut rt::c_void);
    }

    #[inline(always)]
    pub unsafe fn DeleteArray_9d0d(
        this: *mut Self,
        p: *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32,
        length: usize,
    ) {
        Free(p as *mut rt::c_void);
    }

    #[inline(always)]
    pub unsafe fn DeleteArray_dfb5(this: *mut Self, p: *mut TemplateHashMapEntry_void_ptr_void_ptr, length: usize) {
        Free(p as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstRawStringMap {
    // To support matcher and allocator that may not be possible to
    // default-construct, we have to store their instances. Using this to store
    // all internal state of the hash map and using private inheritance to store
    // matcher and allocator lets us take advantage of an empty base class
    // optimization to avoid extra space in the common case when MatchFun and
    // AllocationPolicy have no state.
    // TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    // adding match and allocator as [[no_unique_address]] fields.
    pub impl_: AstRawStringMap_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_isize_u32_a66c {
    // To support matcher and allocator that may not be possible to
    // default-construct, we have to store their instances. Using this to store
    // all internal state of the hash map and using private inheritance to store
    // matcher and allocator lets us take advantage of an empty base class
    // optimization to avoid extra space in the common case when MatchFun and
    // AllocationPolicy have no state.
    // TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    // adding match and allocator as [[no_unique_address]] fields.
    pub impl_: TemplateHashMapImpl_isize_u32_a66c_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_usize_u32_07f9 {
    // To support matcher and allocator that may not be possible to
    // default-construct, we have to store their instances. Using this to store
    // all internal state of the hash map and using private inheritance to store
    // matcher and allocator lets us take advantage of an empty base class
    // optimization to avoid extra space in the common case when MatchFun and
    // AllocationPolicy have no state.
    // TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    // adding match and allocator as [[no_unique_address]] fields.
    pub impl_: TemplateHashMapImpl_usize_u32_07f9_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_usize_3d41 {
    // To support matcher and allocator that may not be possible to
    // default-construct, we have to store their instances. Using this to store
    // all internal state of the hash map and using private inheritance to store
    // matcher and allocator lets us take advantage of an empty base class
    // optimization to avoid extra space in the common case when MatchFun and
    // AllocationPolicy have no state.
    // TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    // adding match and allocator as [[no_unique_address]] fields.
    pub impl_: TemplateHashMapImpl_usize_3d41_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_Handle_Name_i32_54ca {
    // To support matcher and allocator that may not be possible to
    // default-construct, we have to store their instances. Using this to store
    // all internal state of the hash map and using private inheritance to store
    // matcher and allocator lets us take advantage of an empty base class
    // optimization to avoid extra space in the common case when MatchFun and
    // AllocationPolicy have no state.
    // TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    // adding match and allocator as [[no_unique_address]] fields.
    pub impl_: TemplateHashMapImpl_Handle_Name_i32_54ca_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_c966 {
    // To support matcher and allocator that may not be possible to
    // default-construct, we have to store their instances. Using this to store
    // all internal state of the hash map and using private inheritance to store
    // matcher and allocator lets us take advantage of an empty base class
    // optimization to avoid extra space in the common case when MatchFun and
    // AllocationPolicy have no state.
    // TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    // adding match and allocator as [[no_unique_address]] fields.
    pub impl_: TemplateHashMapImpl_c966_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_Literal_ptr_i32_fa46 {
    // To support matcher and allocator that may not be possible to
    // default-construct, we have to store their instances. Using this to store
    // all internal state of the hash map and using private inheritance to store
    // matcher and allocator lets us take advantage of an empty base class
    // optimization to avoid extra space in the common case when MatchFun and
    // AllocationPolicy have no state.
    // TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    // adding match and allocator as [[no_unique_address]] fields.
    pub impl_: TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_6320 {
    // To support matcher and allocator that may not be possible to
    // default-construct, we have to store their instances. Using this to store
    // all internal state of the hash map and using private inheritance to store
    // matcher and allocator lets us take advantage of an empty base class
    // optimization to avoid extra space in the common case when MatchFun and
    // AllocationPolicy have no state.
    // TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    // adding match and allocator as [[no_unique_address]] fields.
    pub impl_: TemplateHashMapImpl_6320_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_97a1 {
    // To support matcher and allocator that may not be possible to
    // default-construct, we have to store their instances. Using this to store
    // all internal state of the hash map and using private inheritance to store
    // matcher and allocator lets us take advantage of an empty base class
    // optimization to avoid extra space in the common case when MatchFun and
    // AllocationPolicy have no state.
    // TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    // adding match and allocator as [[no_unique_address]] fields.
    pub impl_: TemplateHashMapImpl_void_ptr_97a1_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_9024 {
    // To support matcher and allocator that may not be possible to
    // default-construct, we have to store their instances. Using this to store
    // all internal state of the hash map and using private inheritance to store
    // matcher and allocator lets us take advantage of an empty base class
    // optimization to avoid extra space in the common case when MatchFun and
    // AllocationPolicy have no state.
    // TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    // adding match and allocator as [[no_unique_address]] fields.
    pub impl_: TemplateHashMapImpl_void_ptr_9024_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_9936 {
    // To support matcher and allocator that may not be possible to
    // default-construct, we have to store their instances. Using this to store
    // all internal state of the hash map and using private inheritance to store
    // matcher and allocator lets us take advantage of an empty base class
    // optimization to avoid extra space in the common case when MatchFun and
    // AllocationPolicy have no state.
    // TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    // adding match and allocator as [[no_unique_address]] fields.
    pub impl_: TemplateHashMapImpl_void_ptr_9936_Impl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_3292 {
    // To support matcher and allocator that may not be possible to
    // default-construct, we have to store their instances. Using this to store
    // all internal state of the hash map and using private inheritance to store
    // matcher and allocator lets us take advantage of an empty base class
    // optimization to avoid extra space in the common case when MatchFun and
    // AllocationPolicy have no state.
    // TODO(ishell): Once we reach C++20, consider removing the Impl struct and
    // adding match and allocator as [[no_unique_address]] fields.
    pub impl_: TemplateHashMapImpl_void_ptr_3292_Impl,
}

impl AstRawStringMap {
    // The default capacity.  This is used by the call sites which want
    // to pass in a non-default AllocationPolicy but want to use the
    // default value of capacity specified by the implementation.
    pub const kDefaultHashMapCapacity: u32 = 8;
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub const kDefaultHashMapCapacity: u32 = 8;
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    pub const kDefaultHashMapCapacity: u32 = 8;
}

impl TemplateHashMapImpl_6320 {
    pub const kDefaultHashMapCapacity: u32 = 8;
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub const kDefaultHashMapCapacity: u32 = 8;
}

impl TemplateHashMapImpl_void_ptr_9024 {
    pub const kDefaultHashMapCapacity: u32 = 8;
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub const kDefaultHashMapCapacity: u32 = 8;
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub const kDefaultHashMapCapacity: u32 = 8;

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        TemplateHashMapImpl_void_ptr_3292_Impl::op_assign(&raw mut (*this).impl_, &raw mut (*other).impl_);
        this
    }
}

impl TemplateHashMapImpl_c966 {
    // Empties the map and makes it unusable for allocation.
    #[inline]
    pub unsafe fn Invalidate(this: *mut Self) {
        TemplateHashMapImpl_c966_Impl::op_assign(
            &raw mut (*this).impl_,
            &mut TemplateHashMapImpl_c966_Impl::new(
                *TemplateHashMapImpl_c966_Impl::match_(&raw mut (*this).impl_),
                ZoneAllocationPolicy::new(),
            ),
        );
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    #[inline]
    pub unsafe fn Invalidate(this: *mut Self) {
        TemplateHashMapImpl_void_ptr_3292_Impl::op_assign(
            &raw mut (*this).impl_,
            &mut TemplateHashMapImpl_void_ptr_3292_Impl::new(
                *TemplateHashMapImpl_void_ptr_3292_Impl::match_(&raw mut (*this).impl_),
                ZoneAllocationPolicy::new(),
            ),
        );
    }
}

impl AstRawStringMap {
    // The number of (non-empty) entries in the table.
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy_ }
}

impl TemplateHashMapImpl_isize_u32_a66c {
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy_ }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy_ }
}

impl TemplateHashMapImpl_usize_3d41 {
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy_ }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy_ }
}

impl TemplateHashMapImpl_c966 {
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy_ }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46 {
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy_ }
}

impl TemplateHashMapImpl_6320 {
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy_ }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy_ }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy_ }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy_ }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    #[inline]
    pub unsafe fn occupancy(this: *const Self) -> u32 { (*this).impl_.occupancy_ }
}

impl AstRawStringMap {
    // The capacity of the table. The implementation
    // makes sure that occupancy is at most 80% of
    // the table capacity.
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity_ }
}

impl TemplateHashMapImpl_isize_u32_a66c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity_ }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity_ }
}

impl TemplateHashMapImpl_usize_3d41 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity_ }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity_ }
}

impl TemplateHashMapImpl_c966 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity_ }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity_ }
}

impl TemplateHashMapImpl_6320 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity_ }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity_ }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity_ }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity_ }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).impl_.capacity_ }

    #[inline]
    pub unsafe fn allocator(this: *const Self) -> ZoneAllocationPolicy {
        *TemplateHashMapImpl_void_ptr_3292_Impl::allocator_const(&raw const (*this).impl_)
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    #[inline]
    pub unsafe fn map_end(this: *const Self) -> *mut TemplateHashMapEntry_usize_ObjectData_ptr {
        (*this).impl_.map_.offset((*this).impl_.capacity_ as isize)
    }
}

impl TemplateHashMapImpl_c966 {
    #[inline]
    pub unsafe fn map_end(this: *const Self) -> *mut TemplateHashMapEntry_d008 {
        (*this).impl_.map_.offset((*this).impl_.capacity_ as isize)
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    #[inline]
    pub unsafe fn map_end(this: *const Self) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        (*this).impl_.map_.offset((*this).impl_.capacity_ as isize)
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    #[inline]
    pub unsafe fn map_end(this: *const Self) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        (*this).impl_.map_.offset((*this).impl_.capacity_ as isize)
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    #[inline]
    pub unsafe fn map_end(this: *const Self) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        (*this).impl_.map_.offset((*this).impl_.capacity_ as isize)
    }
}

// To support matcher and allocator that may not be possible to
// default-construct, we have to store their instances. Using this to store
// all internal state of the hash map and using private inheritance to store
// matcher and allocator lets us take advantage of an empty base class
// optimization to avoid extra space in the common case when MatchFun and
// AllocationPolicy have no state.
// TODO(ishell): Once we reach C++20, consider removing the Impl struct and
// adding match and allocator as [[no_unique_address]] fields.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstRawStringMap_Impl {
    pub map_: *mut TemplateHashMapEntry_5d08,
    pub capacity_: u32,
    pub occupancy_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_isize_u32_a66c_Impl {
    pub base: ZoneAllocationPolicy,
    pub map_: *mut TemplateHashMapEntry_isize_u32,
    pub capacity_: u32,
    pub occupancy_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_usize_u32_07f9_Impl {
    pub map_: *mut TemplateHashMapEntry_usize_u32,
    pub capacity_: u32,
    pub occupancy_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_usize_3d41_Impl {
    pub base: ZoneAllocationPolicy,
    pub map_: *mut TemplateHashMapEntry_usize_ObjectData_ptr,
    pub capacity_: u32,
    pub occupancy_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_Handle_Name_i32_54ca_Impl {
    pub base_NameComparator: NameComparator,
    pub base_ZoneAllocationPolicy: ZoneAllocationPolicy,
    pub map_: *mut TemplateHashMapEntry_Handle_Name_i32,
    pub capacity_: u32,
    pub occupancy_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_c966_Impl {
    pub base: ZoneAllocationPolicy,
    pub map_: *mut TemplateHashMapEntry_d008,
    pub capacity_: u32,
    pub occupancy_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl {
    pub base_HashEqualityThenKeyMatcher_Literal_ptr_fn: HashEqualityThenKeyMatcher_Literal_ptr_fn,
    pub base_ZoneAllocationPolicy: ZoneAllocationPolicy,
    pub map_: *mut TemplateHashMapEntry_Literal_ptr_i32,
    pub capacity_: u32,
    pub occupancy_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_6320_Impl {
    pub map_: *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32,
    pub capacity_: u32,
    pub occupancy_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_97a1_Impl {
    pub base: HashEqualityThenKeyMatcher_void_ptr_fn,
    pub map_: *mut TemplateHashMapEntry_void_ptr_void_ptr,
    pub capacity_: u32,
    pub occupancy_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_9024_Impl {
    pub base_HashEqualityThenKeyMatcher_void_ptr_fn: HashEqualityThenKeyMatcher_void_ptr_fn,
    pub base_ZoneAllocationPolicy: ZoneAllocationPolicy,
    pub map_: *mut TemplateHashMapEntry_void_ptr_void_ptr,
    pub capacity_: u32,
    pub occupancy_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_9936_Impl {
    pub map_: *mut TemplateHashMapEntry_void_ptr_void_ptr,
    pub capacity_: u32,
    pub occupancy_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_3292_Impl {
    pub base: ZoneAllocationPolicy,
    pub map_: *mut TemplateHashMapEntry_void_ptr_void_ptr,
    pub capacity_: u32,
    pub occupancy_: u32,
}

impl AstRawStringMap_Impl {
    #[inline]
    pub unsafe fn new(match_: AstRawStringMapMatcher, allocator: DefaultAllocationPolicy) -> Self {
        Self { map_: std::ptr::null_mut::<TemplateHashMapEntry_5d08>(), capacity_: 0, occupancy_: 0 }
    }
}

impl TemplateHashMapImpl_isize_u32_a66c_Impl {
    #[inline]
    pub unsafe fn new(match_: KeyEqualityMatcher_isize, allocator: ZoneAllocationPolicy) -> Self {
        Self {
            base: allocator,
            map_: std::ptr::null_mut::<TemplateHashMapEntry_isize_u32>(),
            capacity_: 0,
            occupancy_: 0,
        }
    }
}

impl TemplateHashMapImpl_usize_u32_07f9_Impl {
    #[inline]
    pub unsafe fn new(match_: KeyEqualityMatcher_isize, allocator: DefaultAllocationPolicy) -> Self {
        Self { map_: std::ptr::null_mut::<TemplateHashMapEntry_usize_u32>(), capacity_: 0, occupancy_: 0 }
    }
}

impl TemplateHashMapImpl_usize_3d41_Impl {
    #[inline]
    pub unsafe fn new(match_: AddressMatcher, allocator: ZoneAllocationPolicy) -> Self {
        Self {
            base: allocator,
            map_: std::ptr::null_mut::<TemplateHashMapEntry_usize_ObjectData_ptr>(),
            capacity_: 0,
            occupancy_: 0,
        }
    }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca_Impl {
    #[inline]
    pub unsafe fn new(match_: NameComparator, allocator: ZoneAllocationPolicy) -> Self {
        Self {
            base_NameComparator: match_,
            base_ZoneAllocationPolicy: allocator,
            map_: std::ptr::null_mut::<TemplateHashMapEntry_Handle_Name_i32>(),
            capacity_: 0,
            occupancy_: 0,
        }
    }
}

impl TemplateHashMapImpl_c966_Impl {
    #[inline]
    pub unsafe fn new(match_: PendingDependencies_HandleValueEqual, allocator: ZoneAllocationPolicy) -> Self {
        Self { base: allocator, map_: std::ptr::null_mut::<TemplateHashMapEntry_d008>(), capacity_: 0, occupancy_: 0 }
    }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl {
    #[inline]
    pub unsafe fn new(match_: HashEqualityThenKeyMatcher_Literal_ptr_fn, allocator: ZoneAllocationPolicy) -> Self {
        Self {
            base_HashEqualityThenKeyMatcher_Literal_ptr_fn: match_,
            base_ZoneAllocationPolicy: allocator,
            map_: std::ptr::null_mut::<TemplateHashMapEntry_Literal_ptr_i32>(),
            capacity_: 0,
            occupancy_: 0,
        }
    }
}

impl TemplateHashMapImpl_6320_Impl {
    #[inline]
    pub unsafe fn new(match_: KeyEqualityMatcher_Tagged_Object, allocator: DefaultAllocationPolicy) -> Self {
        Self {
            map_: std::ptr::null_mut::<TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32>(),
            capacity_: 0,
            occupancy_: 0,
        }
    }
}

impl TemplateHashMapImpl_void_ptr_97a1_Impl {
    #[inline]
    pub unsafe fn new(match_: HashEqualityThenKeyMatcher_void_ptr_fn, allocator: DefaultAllocationPolicy) -> Self {
        Self {
            base: match_,
            map_: std::ptr::null_mut::<TemplateHashMapEntry_void_ptr_void_ptr>(),
            capacity_: 0,
            occupancy_: 0,
        }
    }
}

impl TemplateHashMapImpl_void_ptr_9024_Impl {
    #[inline]
    pub unsafe fn new(match_: HashEqualityThenKeyMatcher_void_ptr_fn, allocator: ZoneAllocationPolicy) -> Self {
        Self {
            base_HashEqualityThenKeyMatcher_void_ptr_fn: match_,
            base_ZoneAllocationPolicy: allocator,
            map_: std::ptr::null_mut::<TemplateHashMapEntry_void_ptr_void_ptr>(),
            capacity_: 0,
            occupancy_: 0,
        }
    }
}

impl TemplateHashMapImpl_void_ptr_9936_Impl {
    #[inline]
    pub unsafe fn new(match_: KeyEqualityMatcher_void_ptr, allocator: DefaultAllocationPolicy) -> Self {
        Self { map_: std::ptr::null_mut::<TemplateHashMapEntry_void_ptr_void_ptr>(), capacity_: 0, occupancy_: 0 }
    }
}

impl TemplateHashMapImpl_void_ptr_3292_Impl {
    #[inline]
    pub unsafe fn new(match_: KeyEqualityMatcher_void_ptr, allocator: ZoneAllocationPolicy) -> Self {
        Self {
            base: allocator,
            map_: std::ptr::null_mut::<TemplateHashMapEntry_void_ptr_void_ptr>(),
            capacity_: 0,
            occupancy_: 0,
        }
    }
}

impl TemplateHashMapImpl_c966_Impl {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        *(this as *mut ZoneAllocationPolicy) = (*other).base;
        (*this).map_ = (*other).map_;
        (*this).capacity_ = (*other).capacity_;
        (*this).occupancy_ = (*other).occupancy_;
        (*other).map_ = std::ptr::null_mut::<TemplateHashMapEntry_d008>();
        (*other).capacity_ = 0;
        (*other).occupancy_ = 0;
        this
    }
}

impl TemplateHashMapImpl_void_ptr_3292_Impl {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        *(this as *mut ZoneAllocationPolicy) = (*other).base;
        (*this).map_ = (*other).map_;
        (*this).capacity_ = (*other).capacity_;
        (*this).occupancy_ = (*other).occupancy_;
        (*other).map_ = std::ptr::null_mut::<TemplateHashMapEntry_void_ptr_void_ptr>();
        (*other).capacity_ = 0;
        (*other).occupancy_ = 0;
        this
    }
}

impl AstRawStringMap_Impl {
    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const AstRawStringMapMatcher { this as *const AstRawStringMapMatcher }
}

impl TemplateHashMapImpl_isize_u32_a66c_Impl {
    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const KeyEqualityMatcher_isize {
        this as *const KeyEqualityMatcher_isize
    }
}

impl TemplateHashMapImpl_usize_u32_07f9_Impl {
    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const KeyEqualityMatcher_isize {
        this as *const KeyEqualityMatcher_isize
    }
}

impl TemplateHashMapImpl_usize_3d41_Impl {
    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const AddressMatcher { this as *const AddressMatcher }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca_Impl {
    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const NameComparator { this as *const NameComparator }
}

impl TemplateHashMapImpl_c966_Impl {
    #[inline]
    pub unsafe fn match__const(this: *const Self) -> *const PendingDependencies_HandleValueEqual {
        this as *const PendingDependencies_HandleValueEqual
    }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl {
    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const HashEqualityThenKeyMatcher_Literal_ptr_fn {
        this as *const HashEqualityThenKeyMatcher_Literal_ptr_fn
    }
}

impl TemplateHashMapImpl_6320_Impl {
    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const KeyEqualityMatcher_Tagged_Object {
        this as *const KeyEqualityMatcher_Tagged_Object
    }
}

impl TemplateHashMapImpl_void_ptr_97a1_Impl {
    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const HashEqualityThenKeyMatcher_void_ptr_fn {
        this as *const HashEqualityThenKeyMatcher_void_ptr_fn
    }
}

impl TemplateHashMapImpl_void_ptr_9024_Impl {
    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const HashEqualityThenKeyMatcher_void_ptr_fn {
        this as *const HashEqualityThenKeyMatcher_void_ptr_fn
    }
}

impl TemplateHashMapImpl_void_ptr_9936_Impl {
    #[inline]
    pub unsafe fn match_(this: *const Self) -> *const KeyEqualityMatcher_void_ptr {
        this as *const KeyEqualityMatcher_void_ptr
    }
}

impl TemplateHashMapImpl_void_ptr_3292_Impl {
    #[inline]
    pub unsafe fn match__const(this: *const Self) -> *const KeyEqualityMatcher_void_ptr {
        this as *const KeyEqualityMatcher_void_ptr
    }
}

impl TemplateHashMapImpl_c966_Impl {
    #[inline]
    pub unsafe fn match_(this: *mut Self) -> *mut PendingDependencies_HandleValueEqual {
        this as *mut PendingDependencies_HandleValueEqual
    }
}

impl TemplateHashMapImpl_void_ptr_3292_Impl {
    #[inline]
    pub unsafe fn match_(this: *mut Self) -> *mut KeyEqualityMatcher_void_ptr {
        this as *mut KeyEqualityMatcher_void_ptr
    }

    #[inline]
    pub unsafe fn allocator_const(this: *const Self) -> *const ZoneAllocationPolicy {
        this as *const ZoneAllocationPolicy
    }
}

impl AstRawStringMap_Impl {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut DefaultAllocationPolicy { this as *mut DefaultAllocationPolicy }
}

impl TemplateHashMapImpl_isize_u32_a66c_Impl {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut ZoneAllocationPolicy { this as *mut ZoneAllocationPolicy }
}

impl TemplateHashMapImpl_usize_u32_07f9_Impl {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut DefaultAllocationPolicy { this as *mut DefaultAllocationPolicy }
}

impl TemplateHashMapImpl_usize_3d41_Impl {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut ZoneAllocationPolicy { this as *mut ZoneAllocationPolicy }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca_Impl {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut ZoneAllocationPolicy { &raw mut (*this).base_ZoneAllocationPolicy }
}

impl TemplateHashMapImpl_c966_Impl {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut ZoneAllocationPolicy { this as *mut ZoneAllocationPolicy }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut ZoneAllocationPolicy { &raw mut (*this).base_ZoneAllocationPolicy }
}

impl TemplateHashMapImpl_6320_Impl {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut DefaultAllocationPolicy { this as *mut DefaultAllocationPolicy }
}

impl TemplateHashMapImpl_void_ptr_97a1_Impl {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut DefaultAllocationPolicy { this as *mut DefaultAllocationPolicy }
}

impl TemplateHashMapImpl_void_ptr_9024_Impl {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut ZoneAllocationPolicy { &raw mut (*this).base_ZoneAllocationPolicy }
}

impl TemplateHashMapImpl_void_ptr_9936_Impl {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut DefaultAllocationPolicy { this as *mut DefaultAllocationPolicy }
}

impl TemplateHashMapImpl_void_ptr_3292_Impl {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut ZoneAllocationPolicy { this as *mut ZoneAllocationPolicy }
}

impl AstRawStringMap {
    pub unsafe fn ctor_u32(
        this: *mut Self,
        initial_capacity: u32,
        match_: AstRawStringMapMatcher,
        allocator: DefaultAllocationPolicy,
    ) {
        (*this).impl_ = AstRawStringMap_Impl::new(match_, allocator);
        Self::Initialize(this, initial_capacity);
    }
}

impl TemplateHashMapImpl_isize_u32_a66c {
    pub unsafe fn ctor(
        this: *mut Self,
        initial_capacity: u32,
        match_: KeyEqualityMatcher_isize,
        allocator: ZoneAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_isize_u32_a66c_Impl::new(match_, allocator);
        Self::Initialize(this, initial_capacity);
    }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub unsafe fn ctor(
        this: *mut Self,
        initial_capacity: u32,
        match_: KeyEqualityMatcher_isize,
        allocator: DefaultAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_usize_u32_07f9_Impl::new(match_, allocator);
        Self::Initialize(this, initial_capacity);
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    pub unsafe fn ctor_u32(
        this: *mut Self,
        initial_capacity: u32,
        match_: AddressMatcher,
        allocator: ZoneAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_usize_3d41_Impl::new(match_, allocator);
        Self::Initialize(this, initial_capacity);
    }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    pub unsafe fn ctor(
        this: *mut Self,
        initial_capacity: u32,
        match_: NameComparator,
        allocator: ZoneAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_Handle_Name_i32_54ca_Impl::new(match_, allocator);
        Self::Initialize(this, initial_capacity);
    }
}

impl TemplateHashMapImpl_c966 {
    pub unsafe fn ctor(
        this: *mut Self,
        initial_capacity: u32,
        match_: PendingDependencies_HandleValueEqual,
        allocator: ZoneAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_c966_Impl::new(match_, allocator);
        Self::Initialize(this, initial_capacity);
    }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46 {
    pub unsafe fn ctor(
        this: *mut Self,
        initial_capacity: u32,
        match_: HashEqualityThenKeyMatcher_Literal_ptr_fn,
        allocator: ZoneAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl::new(match_, allocator);
        Self::Initialize(this, initial_capacity);
    }
}

impl TemplateHashMapImpl_6320 {
    pub unsafe fn ctor(
        this: *mut Self,
        initial_capacity: u32,
        match_: KeyEqualityMatcher_Tagged_Object,
        allocator: DefaultAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_6320_Impl::new(match_, allocator);
        Self::Initialize(this, initial_capacity);
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn ctor(
        this: *mut Self,
        initial_capacity: u32,
        match_: HashEqualityThenKeyMatcher_void_ptr_fn,
        allocator: DefaultAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_void_ptr_97a1_Impl::new(match_, allocator);
        Self::Initialize(this, initial_capacity);
    }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    pub unsafe fn ctor(
        this: *mut Self,
        initial_capacity: u32,
        match_: HashEqualityThenKeyMatcher_void_ptr_fn,
        allocator: ZoneAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_void_ptr_9024_Impl::new(match_, allocator);
        Self::Initialize(this, initial_capacity);
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn ctor(
        this: *mut Self,
        initial_capacity: u32,
        match_: KeyEqualityMatcher_void_ptr,
        allocator: DefaultAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_void_ptr_9936_Impl::new(match_, allocator);
        Self::Initialize(this, initial_capacity);
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn ctor_u32(
        this: *mut Self,
        initial_capacity: u32,
        match_: KeyEqualityMatcher_void_ptr,
        allocator: ZoneAllocationPolicy,
    ) {
        (*this).impl_ = TemplateHashMapImpl_void_ptr_3292_Impl::new(match_, allocator);
        Self::Initialize(this, initial_capacity);
    }
}

impl AstRawStringMap {
    pub unsafe fn ctor(this: *mut Self, original: *const Self, allocator: DefaultAllocationPolicy) {
        (*this).impl_ =
            AstRawStringMap_Impl::new(*AstRawStringMap_Impl::match_(&raw const (*original).impl_), allocator);
        (*this).impl_.capacity_ = Self::capacity(original);
        (*this).impl_.occupancy_ = Self::occupancy(original);
        (*this).impl_.map_ = DefaultAllocationPolicy::AllocateArray_253b(
            AstRawStringMap_Impl::allocator(&raw mut (*this).impl_),
            Self::capacity(this) as usize,
        );
        rt::memcpy(
            (*this).impl_.map_ as *mut rt::c_void,
            (*original).impl_.map_ as *const rt::c_void,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_5d08>()),
        );
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    pub unsafe fn ctor(this: *mut Self, original: *const Self, allocator: ZoneAllocationPolicy) {
        (*this).impl_ = TemplateHashMapImpl_usize_3d41_Impl::new(
            *TemplateHashMapImpl_usize_3d41_Impl::match_(&raw const (*original).impl_),
            allocator,
        );
        (*this).impl_.capacity_ = Self::capacity(original);
        (*this).impl_.occupancy_ = Self::occupancy(original);
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray_feec(
            TemplateHashMapImpl_usize_3d41_Impl::allocator(&raw mut (*this).impl_),
            Self::capacity(this) as usize,
        );
        rt::memcpy(
            (*this).impl_.map_ as *mut rt::c_void,
            (*original).impl_.map_ as *const rt::c_void,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_usize_ObjectData_ptr>()),
        );
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn ctor(this: *mut Self, original: *const Self, allocator: ZoneAllocationPolicy) {
        (*this).impl_ = TemplateHashMapImpl_void_ptr_3292_Impl::new(
            *TemplateHashMapImpl_void_ptr_3292_Impl::match__const(&raw const (*original).impl_),
            allocator,
        );
        (*this).impl_.capacity_ = Self::capacity(original);
        (*this).impl_.occupancy_ = Self::occupancy(original);
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray_86b5(
            TemplateHashMapImpl_void_ptr_3292_Impl::allocator(&raw mut (*this).impl_),
            Self::capacity(this) as usize,
        );
        rt::memcpy(
            (*this).impl_.map_ as *mut rt::c_void,
            (*original).impl_.map_ as *const rt::c_void,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_void_ptr_void_ptr>()),
        );
    }
}

impl AstRawStringMap {
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).impl_.map_.is_null() {
            DefaultAllocationPolicy::DeleteArray_66f0(
                AstRawStringMap_Impl::allocator(&raw mut (*this).impl_),
                (*this).impl_.map_,
                Self::capacity(this) as usize,
            );
        }
    }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).impl_.map_.is_null() {
            DefaultAllocationPolicy::DeleteArray_810b(
                TemplateHashMapImpl_usize_u32_07f9_Impl::allocator(&raw mut (*this).impl_),
                (*this).impl_.map_,
                Self::capacity(this) as usize,
            );
        }
    }
}

impl TemplateHashMapImpl_6320 {
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).impl_.map_.is_null() {
            DefaultAllocationPolicy::DeleteArray_9d0d(
                TemplateHashMapImpl_6320_Impl::allocator(&raw mut (*this).impl_),
                (*this).impl_.map_,
                Self::capacity(this) as usize,
            );
        }
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).impl_.map_.is_null() {
            DefaultAllocationPolicy::DeleteArray_dfb5(
                TemplateHashMapImpl_void_ptr_97a1_Impl::allocator(&raw mut (*this).impl_),
                (*this).impl_.map_,
                Self::capacity(this) as usize,
            );
        }
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).impl_.map_.is_null() {
            DefaultAllocationPolicy::DeleteArray_dfb5(
                TemplateHashMapImpl_void_ptr_9936_Impl::allocator(&raw mut (*this).impl_),
                (*this).impl_.map_,
                Self::capacity(this) as usize,
            );
        }
    }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub unsafe fn Lookup(this: *const Self, key: *const usize, hash: u32) -> *mut TemplateHashMapEntry_usize_u32 {
        let entry = Self::Probe_usize(this, key, hash);
        if (*entry).exists() { entry } else { std::ptr::null_mut::<TemplateHashMapEntry_usize_u32>() }
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    pub unsafe fn Lookup(
        this: *const Self,
        key: *const usize,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_usize_ObjectData_ptr {
        let entry = Self::Probe_usize(this, key, hash);
        if TemplateHashMapEntry_usize_ObjectData_ptr::exists(entry) {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry_usize_ObjectData_ptr>()
        }
    }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    pub unsafe fn Lookup(
        this: *const Self,
        key: *const Handle_Name,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_Handle_Name_i32 {
        let entry = Self::Probe_Handle_Name(this, key, hash);
        if (*entry).exists() { entry } else { std::ptr::null_mut::<TemplateHashMapEntry_Handle_Name_i32>() }
    }
}

impl TemplateHashMapImpl_6320 {
    pub unsafe fn Lookup(
        this: *const Self,
        key: *const Tagged_SharedFunctionInfo,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
        let entry = Self::Probe_Tagged_SharedFunctionInfo(this, key, hash);
        if (*entry).exists() {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32>()
        }
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn Lookup(
        this: *const Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        let entry = Self::Probe_void_ptr(this, key, hash);
        if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry_void_ptr_void_ptr>()
        }
    }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    pub unsafe fn Lookup(
        this: *const Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        let entry = Self::Probe_void_ptr(this, key, hash);
        if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry_void_ptr_void_ptr>()
        }
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn Lookup(
        this: *const Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        let entry = Self::Probe_void_ptr(this, key, hash);
        if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry_void_ptr_void_ptr>()
        }
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn Lookup(
        this: *const Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        let entry = Self::Probe_void_ptr(this, key, hash);
        if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
            entry
        } else {
            std::ptr::null_mut::<TemplateHashMapEntry_void_ptr_void_ptr>()
        }
    }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub unsafe fn LookupOrInsert(this: *mut Self, key: *const usize, hash: u32) -> *mut TemplateHashMapEntry_usize_u32 {
        Self::LookupOrInsert_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda { _empty: 0 },
        )
    }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    pub unsafe fn LookupOrInsert(
        this: *mut Self,
        key: *const Handle_Name,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_Handle_Name_i32 {
        Self::LookupOrInsert_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda { _empty: 0 },
        )
    }
}

impl TemplateHashMapImpl_c966 {
    pub unsafe fn LookupOrInsert(
        this: *mut Self,
        key: *const Handle_7125,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_d008 {
        Self::LookupOrInsert_Lambda(this, key, hash, &TemplateHashMapImpl_c966_LookupOrInsert_Lambda { _empty: 0 })
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn LookupOrInsert(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        Self::LookupOrInsert_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda { _empty: 0 },
        )
    }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    pub unsafe fn LookupOrInsert(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        Self::LookupOrInsert_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda { _empty: 0 },
        )
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn LookupOrInsert(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        Self::LookupOrInsert_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda { _empty: 0 },
        )
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn LookupOrInsert(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        Self::LookupOrInsert_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_c966_LookupOrInsert_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda {
    pub _empty: u8,
}

impl TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 { 0 }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i32 { 0 }
}

impl TemplateHashMapImpl_c966_LookupOrInsert_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Flags_DependencyGroup_u32 { Flags_DependencyGroup_u32::new() }
}

impl TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl TemplateHashMapImpl_isize_u32_a66c {
    pub unsafe fn base_LookupOrInsert_Lambda_isize_ref_u32_Lambda_ref_234_e7766(
        this: *mut Self,
        key: *const isize,
        hash: u32,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_255,
    ) -> *mut TemplateHashMapEntry_isize_u32 {
        Self::base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_54d10(
            this,
            key,
            hash,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_04853 { key },
            value_func,
        )
    }

    pub unsafe fn base_LookupOrInsert_Lambda_isize_ref_u32_Lambda_ref_234_f715a(
        this: *mut Self,
        key: *const isize,
        hash: u32,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_264,
    ) -> *mut TemplateHashMapEntry_isize_u32 {
        Self::base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_4f2da(
            this,
            key,
            hash,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_add50 { key },
            value_func,
        )
    }

    pub unsafe fn base_LookupOrInsert_Lambda_isize_ref_u32_Lambda_ref_234_1bc2c(
        this: *mut Self,
        key: *const isize,
        hash: u32,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_272,
    ) -> *mut TemplateHashMapEntry_isize_u32 {
        Self::base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_0268e(
            this,
            key,
            hash,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_1e958 { key },
            value_func,
        )
    }

    pub unsafe fn base_LookupOrInsert_Lambda_isize_ref_u32_Lambda_ref_234_2ab44(
        this: *mut Self,
        key: *const isize,
        hash: u32,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_280,
    ) -> *mut TemplateHashMapEntry_isize_u32 {
        Self::base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_befbe(
            this,
            key,
            hash,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_8df7b { key },
            value_func,
        )
    }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub unsafe fn LookupOrInsert_Lambda(
        this: *mut Self,
        key: *const usize,
        hash: u32,
        value_func: *const TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_usize_u32 {
        Self::LookupOrInsert_usize_Lambda_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda_Lambda { key },
            value_func,
        )
    }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    pub unsafe fn LookupOrInsert_Lambda(
        this: *mut Self,
        key: *const Handle_Name,
        hash: u32,
        value_func: *const TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_Handle_Name_i32 {
        Self::LookupOrInsert_Handle_Name_Lambda_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda_Lambda { key },
            value_func,
        )
    }
}

impl TemplateHashMapImpl_c966 {
    pub unsafe fn LookupOrInsert_Lambda(
        this: *mut Self,
        key: *const Handle_7125,
        hash: u32,
        value_func: *const TemplateHashMapImpl_c966_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_d008 {
        Self::LookupOrInsert_6bcb(
            this,
            key,
            hash,
            &TemplateHashMapImpl_c966_LookupOrInsert_Lambda_Lambda { key },
            value_func,
        )
    }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46 {
    pub unsafe fn LookupOrInsert_Lambda(
        this: *mut Self,
        key: *const *mut Literal,
        hash: u32,
        value_func: *const ObjectLiteral_CalculateEmitStore_Lambda,
    ) -> *mut TemplateHashMapEntry_Literal_ptr_i32 {
        Self::LookupOrInsert_Literal_ptr_Lambda_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_Literal_ptr_i32_fa46_LookupOrInsert_Lambda_Lambda { key },
            value_func,
        )
    }
}

impl TemplateHashMapImpl_6320 {
    pub unsafe fn LookupOrInsert_Lambda(
        this: *mut Self,
        key: *const Tagged_SharedFunctionInfo,
        hash: u32,
        value_func: *const SharedToCounterMap_Add_Lambda,
    ) -> *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
        Self::LookupOrInsert_3134(
            this,
            key,
            hash,
            &TemplateHashMapImpl_6320_LookupOrInsert_Lambda_Lambda { key },
            value_func,
        )
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn LookupOrInsert_Lambda(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
        value_func: *const TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        Self::LookupOrInsert_void_ptr_Lambda_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda_Lambda { key },
            value_func,
        )
    }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    pub unsafe fn LookupOrInsert_Lambda(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
        value_func: *const TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        Self::LookupOrInsert_void_ptr_Lambda_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda_Lambda { key },
            value_func,
        )
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn LookupOrInsert_Lambda(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
        value_func: *const TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        Self::LookupOrInsert_void_ptr_Lambda_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda_Lambda { key },
            value_func,
        )
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn LookupOrInsert_Lambda(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
        value_func: *const TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        Self::LookupOrInsert_void_ptr_Lambda_Lambda(
            this,
            key,
            hash,
            &TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda_Lambda { key },
            value_func,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda_Lambda {
    pub key: *const Handle_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_c966_LookupOrInsert_Lambda_Lambda {
    pub key: *const Handle_7125,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_6320_LookupOrInsert_Lambda_Lambda {
    pub key: *const Tagged_SharedFunctionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_Literal_ptr_i32_fa46_LookupOrInsert_Lambda_Lambda {
    pub key: *const *mut Literal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda_Lambda {
    pub key: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda_Lambda {
    pub key: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda_Lambda {
    pub key: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda_Lambda {
    pub key: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_add50 {
    pub key: *const isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_1e958 {
    pub key: *const isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_04853 {
    pub key: *const isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_8df7b {
    pub key: *const isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda_Lambda {
    pub key: *const usize,
}

impl base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_04853 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> isize { *(*this).key }
}

impl base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_add50 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> isize { *(*this).key }
}

impl base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_1e958 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> isize { *(*this).key }
}

impl base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_8df7b {
    #[inline]
    pub unsafe fn call(this: *const Self) -> isize { *(*this).key }
}

impl TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { *(*this).key }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Handle_Name { *(*this).key }
}

impl TemplateHashMapImpl_c966_LookupOrInsert_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Handle_7125 { *(*this).key }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46_LookupOrInsert_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Literal { *(*this).key }
}

impl TemplateHashMapImpl_6320_LookupOrInsert_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Tagged_SharedFunctionInfo { *(*this).key }
}

impl TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void { *(*this).key }
}

impl TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void { *(*this).key }
}

impl TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void { *(*this).key }
}

impl TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void { *(*this).key }
}

impl AstRawStringMap {
    pub unsafe fn LookupOrInsert_AstRawString_ptr_Lambda_Lambda(
        this: *mut Self,
        lookup_key: *const *mut AstRawString,
        hash: u32,
        key_func: *const AstValueFactory_GetString_Lambda_413,
        value_func: *const AstValueFactory_GetString_Lambda_426,
    ) -> *mut TemplateHashMapEntry_5d08 {
        // Find a matching entry.
        let entry = Self::Probe_AstRawString_ptr(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &AstValueFactory_GetString_Lambda_413::call(key_func) as *const *mut AstRawString
                as *const *const AstRawString,
            AstValueFactory_GetString_Lambda_426::call(value_func),
            hash,
        )
    }
}

impl TemplateHashMapImpl_isize_u32_a66c {
    pub unsafe fn base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_54d10(
        this: *mut Self,
        lookup_key: *const isize,
        hash: u32,
        key_func: *const base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_04853,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_255,
    ) -> *mut TemplateHashMapEntry_isize_u32 {
        // Find a matching entry.
        let entry = Self::Probe_isize(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_04853::call(key_func),
            ConstantArrayBuilder_Insert_Lambda_255::call(value_func),
            hash,
        )
    }

    pub unsafe fn base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_4f2da(
        this: *mut Self,
        lookup_key: *const isize,
        hash: u32,
        key_func: *const base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_add50,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_264,
    ) -> *mut TemplateHashMapEntry_isize_u32 {
        // Find a matching entry.
        let entry = Self::Probe_isize(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_add50::call(key_func),
            ConstantArrayBuilder_Insert_Lambda_264::call(value_func),
            hash,
        )
    }

    pub unsafe fn base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_0268e(
        this: *mut Self,
        lookup_key: *const isize,
        hash: u32,
        key_func: *const base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_1e958,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_272,
    ) -> *mut TemplateHashMapEntry_isize_u32 {
        // Find a matching entry.
        let entry = Self::Probe_isize(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_1e958::call(key_func),
            ConstantArrayBuilder_Insert_Lambda_272::call(value_func),
            hash,
        )
    }

    pub unsafe fn base_LookupOrInsert_isize_Lambda_Lambda_isize_ref_u32_Lambda_ref_Lambda_ref_244_befbe(
        this: *mut Self,
        lookup_key: *const isize,
        hash: u32,
        key_func: *const base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_8df7b,
        value_func: *const ConstantArrayBuilder_Insert_Lambda_280,
    ) -> *mut TemplateHashMapEntry_isize_u32 {
        // Find a matching entry.
        let entry = Self::Probe_isize(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &base_TemplateHashMapImpl_isize_u32_a66c_LookupOrInsert_Lambda_Lambda_237_8df7b::call(key_func),
            ConstantArrayBuilder_Insert_Lambda_280::call(value_func),
            hash,
        )
    }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub unsafe fn LookupOrInsert_usize_Lambda_Lambda(
        this: *mut Self,
        lookup_key: *const usize,
        hash: u32,
        key_func: *const TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_usize_u32 {
        // Find a matching entry.
        let entry = Self::Probe_usize(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_usize_u32_07f9_LookupOrInsert_Lambda::call(value_func),
            hash,
        )
    }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    pub unsafe fn LookupOrInsert_Handle_Name_Lambda_Lambda(
        this: *mut Self,
        lookup_key: *const Handle_Name,
        hash: u32,
        key_func: *const TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_Handle_Name_i32 {
        // Find a matching entry.
        let entry = Self::Probe_Handle_Name(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_Handle_Name_i32_54ca_LookupOrInsert_Lambda::call(value_func),
            hash,
        )
    }
}

impl TemplateHashMapImpl_c966 {
    pub unsafe fn LookupOrInsert_6bcb(
        this: *mut Self,
        lookup_key: *const Handle_7125,
        hash: u32,
        key_func: *const TemplateHashMapImpl_c966_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_c966_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_d008 {
        // Find a matching entry.
        let entry = Self::Probe_ff90(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &TemplateHashMapImpl_c966_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_c966_LookupOrInsert_Lambda::call(value_func),
            hash,
        )
    }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46 {
    pub unsafe fn LookupOrInsert_Literal_ptr_Lambda_Lambda(
        this: *mut Self,
        lookup_key: *const *mut Literal,
        hash: u32,
        key_func: *const TemplateHashMapImpl_Literal_ptr_i32_fa46_LookupOrInsert_Lambda_Lambda,
        value_func: *const ObjectLiteral_CalculateEmitStore_Lambda,
    ) -> *mut TemplateHashMapEntry_Literal_ptr_i32 {
        // Find a matching entry.
        let entry = Self::Probe_Literal_ptr(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &TemplateHashMapImpl_Literal_ptr_i32_fa46_LookupOrInsert_Lambda_Lambda::call(key_func),
            ObjectLiteral_CalculateEmitStore_Lambda::call(value_func),
            hash,
        )
    }
}

impl TemplateHashMapImpl_6320 {
    pub unsafe fn LookupOrInsert_3134(
        this: *mut Self,
        lookup_key: *const Tagged_SharedFunctionInfo,
        hash: u32,
        key_func: *const TemplateHashMapImpl_6320_LookupOrInsert_Lambda_Lambda,
        value_func: *const SharedToCounterMap_Add_Lambda,
    ) -> *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
        // Find a matching entry.
        let entry = Self::Probe_Tagged_SharedFunctionInfo(this, lookup_key, hash);
        if (*entry).exists() {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &TemplateHashMapImpl_6320_LookupOrInsert_Lambda_Lambda::call(key_func),
            SharedToCounterMap_Add_Lambda::call(value_func) as u32,
            hash,
        )
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn LookupOrInsert_void_ptr_Lambda_Lambda(
        this: *mut Self,
        lookup_key: *const *mut rt::c_void,
        hash: u32,
        key_func: *const TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        // Find a matching entry.
        let entry = Self::Probe_void_ptr(this, lookup_key, hash);
        if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_void_ptr_97a1_LookupOrInsert_Lambda::call(value_func),
            hash,
        )
    }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    pub unsafe fn LookupOrInsert_void_ptr_Lambda_Lambda(
        this: *mut Self,
        lookup_key: *const *mut rt::c_void,
        hash: u32,
        key_func: *const TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        // Find a matching entry.
        let entry = Self::Probe_void_ptr(this, lookup_key, hash);
        if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_void_ptr_9024_LookupOrInsert_Lambda::call(value_func),
            hash,
        )
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn LookupOrInsert_void_ptr_Lambda_Lambda(
        this: *mut Self,
        lookup_key: *const *mut rt::c_void,
        hash: u32,
        key_func: *const TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        // Find a matching entry.
        let entry = Self::Probe_void_ptr(this, lookup_key, hash);
        if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_void_ptr_9936_LookupOrInsert_Lambda::call(value_func),
            hash,
        )
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn LookupOrInsert_void_ptr_Lambda_Lambda(
        this: *mut Self,
        lookup_key: *const *mut rt::c_void,
        hash: u32,
        key_func: *const TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda_Lambda,
        value_func: *const TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        // Find a matching entry.
        let entry = Self::Probe_void_ptr(this, lookup_key, hash);
        if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
            return entry;
        }
        Self::FillEmptyEntry(
            this,
            entry,
            &TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda_Lambda::call(key_func),
            TemplateHashMapImpl_void_ptr_3292_LookupOrInsert_Lambda::call(value_func),
            hash,
        )
    }
}

impl AstRawStringMap {
    pub unsafe fn InsertNew(
        this: *mut Self,
        key: *const *const AstRawString,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_5d08 {
        let entry = Self::Probe_const_AstRawString_ptr(this, key, hash);
        Self::FillEmptyEntry(this, entry, key, rt::zeroed!(NoHashMapValue), hash)
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    pub unsafe fn InsertNew(
        this: *mut Self,
        key: *const usize,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_usize_ObjectData_ptr {
        let entry = Self::Probe_usize(this, key, hash);
        Self::FillEmptyEntry(this, entry, key, std::ptr::null_mut::<ObjectData>(), hash)
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn InsertNew(
        this: *mut Self,
        key: *const *mut rt::c_void,
        hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        let entry = Self::Probe_void_ptr(this, key, hash);
        Self::FillEmptyEntry(this, entry, key, std::ptr::null_mut::<rt::c_void>(), hash)
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    pub unsafe fn Remove_usize_ref(this: *mut Self, key: *const usize, hash: u32) -> *mut ObjectData {
        // Lookup the entry for the key to remove.
        let p = Self::Probe_usize(this, key, hash);
        if !TemplateHashMapEntry_usize_ObjectData_ptr::exists(p) {
            // Key not found nothing to remove.
            return std::ptr::null_mut::<ObjectData>();
        }
        Self::Remove(this, p)
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn Remove_void_ptr_ref(this: *mut Self, key: *const *mut rt::c_void, hash: u32) -> *mut rt::c_void {
        // Lookup the entry for the key to remove.
        let p = Self::Probe_void_ptr(this, key, hash);
        if !TemplateHashMapEntry_void_ptr_void_ptr::exists(p) {
            // Key not found nothing to remove.
            return std::ptr::null_mut::<rt::c_void>();
        }
        Self::Remove(this, p)
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn Remove_void_ptr_ref(this: *mut Self, key: *const *mut rt::c_void, hash: u32) -> *mut rt::c_void {
        // Lookup the entry for the key to remove.
        let p = Self::Probe_void_ptr(this, key, hash);
        if !TemplateHashMapEntry_void_ptr_void_ptr::exists(p) {
            // Key not found nothing to remove.
            return std::ptr::null_mut::<rt::c_void>();
        }
        Self::Remove(this, p)
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn Remove_void_ptr_ref(this: *mut Self, key: *const *mut rt::c_void, hash: u32) -> *mut rt::c_void {
        // Lookup the entry for the key to remove.
        let p = Self::Probe_void_ptr(this, key, hash);
        if !TemplateHashMapEntry_void_ptr_void_ptr::exists(p) {
            // Key not found nothing to remove.
            return std::ptr::null_mut::<rt::c_void>();
        }
        Self::Remove(this, p)
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    pub unsafe fn Remove(this: *mut Self, mut p: *mut TemplateHashMapEntry_usize_ObjectData_ptr) -> *mut ObjectData {
        let value = (*p).value;
        // p is the candidate entry to clear. q is used to scan forwards.
        let mut q = p;
        loop {
            // Move q to the next entry.
            q = q.add(1);
            if q == Self::map_end(this) {
                q = (*this).impl_.map_;
            }
            // All entries between p and q have their initial position between p and q
            // and the entry p can be cleared without breaking the search for these
            // entries.
            if !TemplateHashMapEntry_usize_ObjectData_ptr::exists(q) {
                break;
            }
            // Find the initial position for the entry at position q.
            let r: *mut TemplateHashMapEntry_usize_ObjectData_ptr = (*this).impl_.map_.offset(
                (TemplateHashMapEntry_usize_ObjectData_ptr::hash(q) & Self::capacity(this).wrapping_sub(1)) as isize,
            );
            // If the entry at position q has its initial position outside the range
            // between p and q it can be moved forward to position p and will still be
            // found. There is now a new candidate entry for clearing.
            if (q > p && (r <= p || r > q)) || (q < p && (r <= p && r > q)) {
                TemplateHashMapEntry_usize_ObjectData_ptr::op_assign(p, q);
                p = q;
            }
        }
        // Clear the entry which is allowed to en emptied.
        TemplateHashMapEntry_usize_ObjectData_ptr::clear(p);
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_sub(1);
        value
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn Remove(this: *mut Self, mut p: *mut TemplateHashMapEntry_void_ptr_void_ptr) -> *mut rt::c_void {
        let value = (*p).value;
        // p is the candidate entry to clear. q is used to scan forwards.
        let mut q = p;
        loop {
            // Move q to the next entry.
            q = q.add(1);
            if q == Self::map_end(this) {
                q = (*this).impl_.map_;
            }
            // All entries between p and q have their initial position between p and q
            // and the entry p can be cleared without breaking the search for these
            // entries.
            if !TemplateHashMapEntry_void_ptr_void_ptr::exists(q) {
                break;
            }
            // Find the initial position for the entry at position q.
            let r: *mut TemplateHashMapEntry_void_ptr_void_ptr = (*this).impl_.map_.offset(
                (TemplateHashMapEntry_void_ptr_void_ptr::hash(q) & Self::capacity(this).wrapping_sub(1)) as isize,
            );
            // If the entry at position q has its initial position outside the range
            // between p and q it can be moved forward to position p and will still be
            // found. There is now a new candidate entry for clearing.
            if (q > p && (r <= p || r > q)) || (q < p && (r <= p && r > q)) {
                TemplateHashMapEntry_void_ptr_void_ptr::op_assign(p, q);
                p = q;
            }
        }
        // Clear the entry which is allowed to en emptied.
        TemplateHashMapEntry_void_ptr_void_ptr::clear(p);
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_sub(1);
        value
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn Remove(this: *mut Self, mut p: *mut TemplateHashMapEntry_void_ptr_void_ptr) -> *mut rt::c_void {
        let value = (*p).value;
        // p is the candidate entry to clear. q is used to scan forwards.
        let mut q = p;
        loop {
            // Move q to the next entry.
            q = q.add(1);
            if q == Self::map_end(this) {
                q = (*this).impl_.map_;
            }
            // All entries between p and q have their initial position between p and q
            // and the entry p can be cleared without breaking the search for these
            // entries.
            if !TemplateHashMapEntry_void_ptr_void_ptr::exists(q) {
                break;
            }
            // Find the initial position for the entry at position q.
            let r: *mut TemplateHashMapEntry_void_ptr_void_ptr = (*this).impl_.map_.offset(
                (TemplateHashMapEntry_void_ptr_void_ptr::hash(q) & Self::capacity(this).wrapping_sub(1)) as isize,
            );
            // If the entry at position q has its initial position outside the range
            // between p and q it can be moved forward to position p and will still be
            // found. There is now a new candidate entry for clearing.
            if (q > p && (r <= p || r > q)) || (q < p && (r <= p && r > q)) {
                TemplateHashMapEntry_void_ptr_void_ptr::op_assign(p, q);
                p = q;
            }
        }
        // Clear the entry which is allowed to en emptied.
        TemplateHashMapEntry_void_ptr_void_ptr::clear(p);
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_sub(1);
        value
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn Remove(this: *mut Self, mut p: *mut TemplateHashMapEntry_void_ptr_void_ptr) -> *mut rt::c_void {
        let value = (*p).value;
        // p is the candidate entry to clear. q is used to scan forwards.
        let mut q = p;
        loop {
            // Move q to the next entry.
            q = q.add(1);
            if q == Self::map_end(this) {
                q = (*this).impl_.map_;
            }
            // All entries between p and q have their initial position between p and q
            // and the entry p can be cleared without breaking the search for these
            // entries.
            if !TemplateHashMapEntry_void_ptr_void_ptr::exists(q) {
                break;
            }
            // Find the initial position for the entry at position q.
            let r: *mut TemplateHashMapEntry_void_ptr_void_ptr = (*this).impl_.map_.offset(
                (TemplateHashMapEntry_void_ptr_void_ptr::hash(q) & Self::capacity(this).wrapping_sub(1)) as isize,
            );
            // If the entry at position q has its initial position outside the range
            // between p and q it can be moved forward to position p and will still be
            // found. There is now a new candidate entry for clearing.
            if (q > p && (r <= p || r > q)) || (q < p && (r <= p && r > q)) {
                TemplateHashMapEntry_void_ptr_void_ptr::op_assign(p, q);
                p = q;
            }
        }
        // Clear the entry which is allowed to en emptied.
        TemplateHashMapEntry_void_ptr_void_ptr::clear(p);
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_sub(1);
        value
    }
}

impl AstRawStringMap {
    pub unsafe fn Clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_5d08>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_isize_u32_a66c {
    pub unsafe fn Clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_isize_u32>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub unsafe fn Clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_usize_u32>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    pub unsafe fn Clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_usize_ObjectData_ptr>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    pub unsafe fn Clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_Handle_Name_i32>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_c966 {
    pub unsafe fn Clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_d008>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46 {
    pub unsafe fn Clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_Literal_ptr_i32>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_6320 {
    pub unsafe fn Clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::capacity(this) as usize)
                .wrapping_mul(size_of::<TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn Clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_void_ptr_void_ptr>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    pub unsafe fn Clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_void_ptr_void_ptr>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn Clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_void_ptr_void_ptr>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn Clear(this: *mut Self) {
        // Mark all entries as empty.
        rt::memset(
            (*this).impl_.map_ as *mut rt::c_void,
            0i32,
            (Self::capacity(this) as usize).wrapping_mul(size_of::<TemplateHashMapEntry_void_ptr_void_ptr>()),
        );
        (*this).impl_.occupancy_ = 0;
    }
}

impl TemplateHashMapImpl_c966 {
    pub unsafe fn Start(this: *const Self) -> *mut TemplateHashMapEntry_d008 {
        Self::Next(this, (*this).impl_.map_.sub(1))
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn Start(this: *const Self) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        Self::Next(this, (*this).impl_.map_.sub(1))
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn Start(this: *const Self) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        Self::Next(this, (*this).impl_.map_.sub(1))
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn Start(this: *const Self) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        Self::Next(this, (*this).impl_.map_.sub(1))
    }
}

impl TemplateHashMapImpl_c966 {
    pub unsafe fn Next(this: *const Self, mut entry: *mut TemplateHashMapEntry_d008) -> *mut TemplateHashMapEntry_d008 {
        let end = Self::map_end(this) as *const TemplateHashMapEntry_d008;
        entry = entry.add(1);
        while (entry as *const TemplateHashMapEntry_d008) < end {
            if (*entry).exists() {
                return entry;
            }
            entry = entry.add(1);
        }
        std::ptr::null_mut::<TemplateHashMapEntry_d008>()
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn Next(
        this: *const Self,
        mut entry: *mut TemplateHashMapEntry_void_ptr_void_ptr,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        let end = Self::map_end(this) as *const TemplateHashMapEntry_void_ptr_void_ptr;
        entry = entry.add(1);
        while (entry as *const TemplateHashMapEntry_void_ptr_void_ptr) < end {
            if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
                return entry;
            }
            entry = entry.add(1);
        }
        std::ptr::null_mut::<TemplateHashMapEntry_void_ptr_void_ptr>()
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn Next(
        this: *const Self,
        mut entry: *mut TemplateHashMapEntry_void_ptr_void_ptr,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        let end = Self::map_end(this) as *const TemplateHashMapEntry_void_ptr_void_ptr;
        entry = entry.add(1);
        while (entry as *const TemplateHashMapEntry_void_ptr_void_ptr) < end {
            if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
                return entry;
            }
            entry = entry.add(1);
        }
        std::ptr::null_mut::<TemplateHashMapEntry_void_ptr_void_ptr>()
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn Next(
        this: *const Self,
        mut entry: *mut TemplateHashMapEntry_void_ptr_void_ptr,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        let end = Self::map_end(this) as *const TemplateHashMapEntry_void_ptr_void_ptr;
        entry = entry.add(1);
        while (entry as *const TemplateHashMapEntry_void_ptr_void_ptr) < end {
            if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
                return entry;
            }
            entry = entry.add(1);
        }
        std::ptr::null_mut::<TemplateHashMapEntry_void_ptr_void_ptr>()
    }
}

impl AstRawStringMap {
    pub unsafe fn Probe_const_AstRawString_ptr(
        this: *const Self,
        key: *const *const AstRawString,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_5d08 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).exists()
            && !(*AstRawStringMap_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash(),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }

    pub unsafe fn Probe_AstRawString_ptr(
        this: *const Self,
        key: *const *mut AstRawString,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_5d08 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).exists()
            && !(*AstRawStringMap_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash(),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImpl_isize_u32_a66c {
    pub unsafe fn Probe_isize(
        this: *const Self,
        key: *const isize,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_isize_u32 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImpl_isize_u32_a66c_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash(),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub unsafe fn Probe_usize(
        this: *const Self,
        key: *const usize,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_usize_u32 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImpl_usize_u32_07f9_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash(),
                *key as isize,
                (*map.add(i)).key as isize,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    pub unsafe fn Probe_usize(
        this: *const Self,
        key: *const usize,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_usize_ObjectData_ptr {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while TemplateHashMapEntry_usize_ObjectData_ptr::exists(map.add(i))
            && !(*TemplateHashMapImpl_usize_3d41_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                TemplateHashMapEntry_usize_ObjectData_ptr::hash(map.add(i)),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    pub unsafe fn Probe_Handle_Name(
        this: *const Self,
        key: *const Handle_Name,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_Handle_Name_i32 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImpl_Handle_Name_i32_54ca_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash(),
                DirectHandle_Name::new_Name(*key),
                DirectHandle_Name::new_Name((*map.add(i)).key),
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImpl_c966 {
    pub unsafe fn Probe_ff90(
        this: *const Self,
        key: *const Handle_7125,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_d008 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImpl_c966_Impl::match__const(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash(),
                DirectHandle_bff9::new_62b9(*key),
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46 {
    pub unsafe fn Probe_Literal_ptr(
        this: *const Self,
        key: *const *mut Literal,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_Literal_ptr_i32 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash(),
                key,
                &raw const (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImpl_6320 {
    pub unsafe fn Probe_Tagged_SharedFunctionInfo(
        this: *const Self,
        key: *const Tagged_SharedFunctionInfo,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while (*map.add(i)).exists()
            && !(*TemplateHashMapImpl_6320_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                (*map.add(i)).hash(),
                Tagged_Object::new_TaggedImpl_1_usize((*key).base.base),
                Tagged_Object::new_TaggedImpl_1_usize((*map.add(i)).key.base.base),
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn Probe_void_ptr(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while TemplateHashMapEntry_void_ptr_void_ptr::exists(map.add(i))
            && !(*TemplateHashMapImpl_void_ptr_97a1_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                TemplateHashMapEntry_void_ptr_void_ptr::hash(map.add(i)),
                key,
                &raw const (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    pub unsafe fn Probe_void_ptr(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while TemplateHashMapEntry_void_ptr_void_ptr::exists(map.add(i))
            && !(*TemplateHashMapImpl_void_ptr_9024_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                TemplateHashMapEntry_void_ptr_void_ptr::hash(map.add(i)),
                key,
                &raw const (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn Probe_void_ptr(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while TemplateHashMapEntry_void_ptr_void_ptr::exists(map.add(i))
            && !(*TemplateHashMapImpl_void_ptr_9936_Impl::match_(&raw const (*this).impl_)).call(
                hash,
                TemplateHashMapEntry_void_ptr_void_ptr::hash(map.add(i)),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn Probe_void_ptr(
        this: *const Self,
        key: *const *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        hash &= 0x7FFFFFFF;
        let mut i = (hash & Self::capacity(this).wrapping_sub(1)) as usize;
        let map = (*this).impl_.map_;
        while TemplateHashMapEntry_void_ptr_void_ptr::exists(map.add(i))
            && !(*TemplateHashMapImpl_void_ptr_3292_Impl::match__const(&raw const (*this).impl_)).call(
                hash,
                TemplateHashMapEntry_void_ptr_void_ptr::hash(map.add(i)),
                *key,
                (*map.add(i)).key,
            )
        {
            i = i.wrapping_add(1) & Self::capacity(this).wrapping_sub(1) as usize;
        }
        map.add(i)
    }
}

impl AstRawStringMap {
    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_5d08,
        key: *const *const AstRawString,
        value: NoHashMapValue,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_5d08 {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_5d08::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_5d08::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            Self::Resize(this);
            entry = Self::Probe_const_AstRawString_ptr(this, key, hash);
        }
        entry
    }
}

impl TemplateHashMapImpl_isize_u32_a66c {
    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_isize_u32,
        key: *const isize,
        value: u32,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_isize_u32 {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_isize_u32::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_isize_u32::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            Self::Resize(this);
            entry = Self::Probe_isize(this, key, hash);
        }
        entry
    }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_usize_u32,
        key: *const usize,
        value: u32,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_usize_u32 {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_usize_u32::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_usize_u32::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            Self::Resize(this);
            entry = Self::Probe_usize(this, key, hash);
        }
        entry
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_usize_ObjectData_ptr,
        key: *const usize,
        value: *mut ObjectData,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_usize_ObjectData_ptr {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_usize_ObjectData_ptr::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_usize_ObjectData_ptr::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            Self::Resize(this);
            entry = Self::Probe_usize(this, key, hash);
        }
        entry
    }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_Handle_Name_i32,
        key: *const Handle_Name,
        value: i32,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_Handle_Name_i32 {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_Handle_Name_i32::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_Handle_Name_i32::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            Self::Resize(this);
            entry = Self::Probe_Handle_Name(this, key, hash);
        }
        entry
    }
}

impl TemplateHashMapImpl_c966 {
    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_d008,
        key: *const Handle_7125,
        value: Flags_DependencyGroup_u32,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_d008 {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_d008::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_d008::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            Self::Resize(this);
            entry = Self::Probe_ff90(this, key, hash);
        }
        entry
    }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46 {
    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_Literal_ptr_i32,
        key: *const *mut Literal,
        value: i32,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_Literal_ptr_i32 {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_Literal_ptr_i32::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_Literal_ptr_i32::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            Self::Resize(this);
            entry = Self::Probe_Literal_ptr(this, key, hash);
        }
        entry
    }
}

impl TemplateHashMapImpl_6320 {
    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32,
        key: *const Tagged_SharedFunctionInfo,
        value: u32,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32 {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_Tagged_SharedFunctionInfo_u32::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            Self::Resize(this);
            entry = Self::Probe_Tagged_SharedFunctionInfo(this, key, hash);
        }
        entry
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_void_ptr_void_ptr,
        key: *const *mut rt::c_void,
        value: *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_void_ptr_void_ptr::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_void_ptr_void_ptr::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            Self::Resize(this);
            entry = Self::Probe_void_ptr(this, key, hash);
        }
        entry
    }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_void_ptr_void_ptr,
        key: *const *mut rt::c_void,
        value: *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_void_ptr_void_ptr::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_void_ptr_void_ptr::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            Self::Resize(this);
            entry = Self::Probe_void_ptr(this, key, hash);
        }
        entry
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_void_ptr_void_ptr,
        key: *const *mut rt::c_void,
        value: *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_void_ptr_void_ptr::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_void_ptr_void_ptr::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            Self::Resize(this);
            entry = Self::Probe_void_ptr(this, key, hash);
        }
        entry
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn FillEmptyEntry(
        this: *mut Self,
        mut entry: *mut TemplateHashMapEntry_void_ptr_void_ptr,
        key: *const *mut rt::c_void,
        value: *mut rt::c_void,
        mut hash: u32,
    ) -> *mut TemplateHashMapEntry_void_ptr_void_ptr {
        // The entry stores hash in 31 bits; mask the top bit to match Probe's
        // masking and avoid base::BitField's CHECK on overflow.
        hash &= TemplateHashMapEntry_void_ptr_void_ptr::kHashValueMask;
        rt::new_at(entry, TemplateHashMapEntry_void_ptr_void_ptr::new(*key, value, hash));
        (*this).impl_.occupancy_ = (*this).impl_.occupancy_.wrapping_add(1);
        // Grow the map if we reached >= 80% occupancy.
        if Self::occupancy(this).wrapping_add(Self::occupancy(this) / 4) >= Self::capacity(this) {
            Self::Resize(this);
            entry = Self::Probe_void_ptr(this, key, hash);
        }
        entry
    }
}

impl AstRawStringMap {
    pub unsafe fn Initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = DefaultAllocationPolicy::AllocateArray_253b(
            AstRawStringMap_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::Clear(this);
    }
}

impl TemplateHashMapImpl_isize_u32_a66c {
    pub unsafe fn Initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray_fe9b(
            TemplateHashMapImpl_isize_u32_a66c_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::Clear(this);
    }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub unsafe fn Initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = DefaultAllocationPolicy::AllocateArray_7d52(
            TemplateHashMapImpl_usize_u32_07f9_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::Clear(this);
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    pub unsafe fn Initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray_feec(
            TemplateHashMapImpl_usize_3d41_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::Clear(this);
    }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    pub unsafe fn Initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray_da4a(
            TemplateHashMapImpl_Handle_Name_i32_54ca_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::Clear(this);
    }
}

impl TemplateHashMapImpl_c966 {
    pub unsafe fn Initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray_5bda(
            TemplateHashMapImpl_c966_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::Clear(this);
    }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46 {
    pub unsafe fn Initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray_42e7(
            TemplateHashMapImpl_Literal_ptr_i32_fa46_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::Clear(this);
    }
}

impl TemplateHashMapImpl_6320 {
    pub unsafe fn Initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = DefaultAllocationPolicy::AllocateArray_8238(
            TemplateHashMapImpl_6320_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::Clear(this);
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn Initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = DefaultAllocationPolicy::AllocateArray_6381(
            TemplateHashMapImpl_void_ptr_97a1_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::Clear(this);
    }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    pub unsafe fn Initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray_86b5(
            TemplateHashMapImpl_void_ptr_9024_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::Clear(this);
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn Initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = DefaultAllocationPolicy::AllocateArray_6381(
            TemplateHashMapImpl_void_ptr_9936_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::Clear(this);
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn Initialize(this: *mut Self, capacity: u32) {
        (*this).impl_.map_ = ZoneAllocationPolicy::AllocateArray_86b5(
            TemplateHashMapImpl_void_ptr_3292_Impl::allocator(&raw mut (*this).impl_),
            capacity as usize,
        );
        if (*this).impl_.map_.is_null() {
            rt::fatal!(V8_Fatal, c"Out of memory: HashMap::Initialize");
        }
        (*this).impl_.capacity_ = capacity;
        Self::Clear(this);
    }
}

impl AstRawStringMap {
    pub unsafe fn Resize(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::Initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists() {
                let mut new_entry = Self::Probe_const_AstRawString_ptr(this, &raw const (*entry).key, (*entry).hash());
                new_entry =
                    Self::FillEmptyEntry(this, new_entry, &raw const (*entry).key, *(*entry).value(), (*entry).hash());
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::DeleteArray_66f0(
            AstRawStringMap_Impl::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
}

impl TemplateHashMapImpl_isize_u32_a66c {
    pub unsafe fn Resize(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::Initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists() {
                let mut new_entry = Self::Probe_isize(this, &raw const (*entry).key, (*entry).hash());
                new_entry =
                    Self::FillEmptyEntry(this, new_entry, &raw const (*entry).key, (*entry).value, (*entry).hash());
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl TemplateHashMapImpl_usize_u32_07f9 {
    pub unsafe fn Resize(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::Initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists() {
                let mut new_entry = Self::Probe_usize(this, &raw const (*entry).key, (*entry).hash());
                new_entry =
                    Self::FillEmptyEntry(this, new_entry, &raw const (*entry).key, (*entry).value, (*entry).hash());
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::DeleteArray_810b(
            TemplateHashMapImpl_usize_u32_07f9_Impl::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
}

impl TemplateHashMapImpl_usize_3d41 {
    pub unsafe fn Resize(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::Initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry_usize_ObjectData_ptr::exists(entry) {
                let mut new_entry = Self::Probe_usize(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry_usize_ObjectData_ptr::hash(entry),
                );
                new_entry = Self::FillEmptyEntry(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry_usize_ObjectData_ptr::hash(entry),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl TemplateHashMapImpl_Handle_Name_i32_54ca {
    pub unsafe fn Resize(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::Initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists() {
                let mut new_entry = Self::Probe_Handle_Name(this, &raw const (*entry).key, (*entry).hash());
                new_entry =
                    Self::FillEmptyEntry(this, new_entry, &raw const (*entry).key, (*entry).value, (*entry).hash());
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl TemplateHashMapImpl_c966 {
    pub unsafe fn Resize(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::Initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists() {
                let mut new_entry = Self::Probe_ff90(this, &raw const (*entry).key, (*entry).hash());
                new_entry =
                    Self::FillEmptyEntry(this, new_entry, &raw const (*entry).key, (*entry).value, (*entry).hash());
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl TemplateHashMapImpl_Literal_ptr_i32_fa46 {
    pub unsafe fn Resize(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::Initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists() {
                let mut new_entry = Self::Probe_Literal_ptr(this, &raw const (*entry).key, (*entry).hash());
                new_entry =
                    Self::FillEmptyEntry(this, new_entry, &raw const (*entry).key, (*entry).value, (*entry).hash());
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl TemplateHashMapImpl_6320 {
    pub unsafe fn Resize(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::Initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if (*entry).exists() {
                let mut new_entry =
                    Self::Probe_Tagged_SharedFunctionInfo(this, &raw const (*entry).key, (*entry).hash());
                new_entry =
                    Self::FillEmptyEntry(this, new_entry, &raw const (*entry).key, (*entry).value, (*entry).hash());
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::DeleteArray_9d0d(
            TemplateHashMapImpl_6320_Impl::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
}

impl TemplateHashMapImpl_void_ptr_97a1 {
    pub unsafe fn Resize(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::Initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
                let mut new_entry = Self::Probe_void_ptr(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry_void_ptr_void_ptr::hash(entry),
                );
                new_entry = Self::FillEmptyEntry(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry_void_ptr_void_ptr::hash(entry),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::DeleteArray_dfb5(
            TemplateHashMapImpl_void_ptr_97a1_Impl::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
}

impl TemplateHashMapImpl_void_ptr_9024 {
    pub unsafe fn Resize(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::Initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
                let mut new_entry = Self::Probe_void_ptr(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry_void_ptr_void_ptr::hash(entry),
                );
                new_entry = Self::FillEmptyEntry(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry_void_ptr_void_ptr::hash(entry),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

impl TemplateHashMapImpl_void_ptr_9936 {
    pub unsafe fn Resize(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::Initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
                let mut new_entry = Self::Probe_void_ptr(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry_void_ptr_void_ptr::hash(entry),
                );
                new_entry = Self::FillEmptyEntry(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry_void_ptr_void_ptr::hash(entry),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
        DefaultAllocationPolicy::DeleteArray_dfb5(
            TemplateHashMapImpl_void_ptr_9936_Impl::allocator(&raw mut (*this).impl_),
            old_map,
            old_capacity as usize,
        );
    }
}

impl TemplateHashMapImpl_void_ptr_3292 {
    pub unsafe fn Resize(this: *mut Self) {
        let old_map = (*this).impl_.map_;
        let old_capacity = Self::capacity(this);
        let mut n = Self::occupancy(this);
        // Allocate larger map.
        Self::Initialize(this, Self::capacity(this).wrapping_mul(2));
        // Rehash all current entries.
        let mut entry = old_map;
        while n > 0 {
            if TemplateHashMapEntry_void_ptr_void_ptr::exists(entry) {
                let mut new_entry = Self::Probe_void_ptr(
                    this,
                    &raw const (*entry).key,
                    TemplateHashMapEntry_void_ptr_void_ptr::hash(entry),
                );
                new_entry = Self::FillEmptyEntry(
                    this,
                    new_entry,
                    &raw const (*entry).key,
                    (*entry).value,
                    TemplateHashMapEntry_void_ptr_void_ptr::hash(entry),
                );
                n = n.wrapping_sub(1);
            }
            entry = entry.add(1);
        }
        // Delete old map.
    }
}

// Match function which compares hashes before executing a (potentially
// expensive) key comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEqualityThenKeyMatcher_Literal_ptr_fn {
    pub match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashEqualityThenKeyMatcher_void_ptr_fn {
    pub match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
}

impl HashEqualityThenKeyMatcher_Literal_ptr_fn {
    #[inline]
    pub unsafe fn new(match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>) -> Self { Self { match_ } }
}

impl HashEqualityThenKeyMatcher_void_ptr_fn {
    #[inline]
    pub unsafe fn new(match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>) -> Self { Self { match_ } }
}

impl HashEqualityThenKeyMatcher_Literal_ptr_fn {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: *const *mut Literal, key2: *const *mut Literal) -> bool {
        hash1 == hash2 && rt::known(self.match_)(*key1 as *mut rt::c_void, *key2 as *mut rt::c_void)
    }
}

impl HashEqualityThenKeyMatcher_void_ptr_fn {
    #[inline]
    pub unsafe fn call(
        self,
        hash1: u32,
        hash2: u32,
        key1: *const *mut rt::c_void,
        key2: *const *mut rt::c_void,
    ) -> bool {
        hash1 == hash2 && rt::known(self.match_)(*key1, *key2)
    }
}

// Hashmap<void*, void*> which takes a custom key comparison function pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomMatcherHashMap {
    pub base: TemplateHashMapImpl_void_ptr_97a1,
}

impl CustomMatcherHashMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TemplateHashMapImpl_void_ptr_97a1::dtor(this as *mut TemplateHashMapImpl_void_ptr_97a1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomMatcherTemplateHashMapImpl_ZoneAllocationPolicy {
    pub base: TemplateHashMapImpl_void_ptr_9024,
}

impl CustomMatcherHashMap {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
        capacity: u32,
        allocator: DefaultAllocationPolicy,
    ) {
        TemplateHashMapImpl_void_ptr_97a1::ctor(
            this as *mut TemplateHashMapImpl_void_ptr_97a1,
            capacity,
            HashEqualityThenKeyMatcher_void_ptr_fn::new(match_),
            allocator,
        );
    }
}

impl CustomMatcherTemplateHashMapImpl_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
        capacity: u32,
        allocator: ZoneAllocationPolicy,
    ) {
        TemplateHashMapImpl_void_ptr_9024::ctor(
            this as *mut TemplateHashMapImpl_void_ptr_9024,
            capacity,
            HashEqualityThenKeyMatcher_void_ptr_fn::new(match_),
            allocator,
        );
    }
}

// Match function which compares keys directly by equality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyEqualityMatcher_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyEqualityMatcher_Tagged_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyEqualityMatcher_void_ptr {
    pub _empty: u8,
}

impl KeyEqualityMatcher_isize {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: isize, key2: isize) -> bool { key1 == key2 }
}

impl KeyEqualityMatcher_Tagged_Object {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: Tagged_Object, key2: Tagged_Object) -> bool {
        key1.base.op_eq_1_usize(key2.base)
    }
}

impl KeyEqualityMatcher_void_ptr {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: *mut rt::c_void, key2: *mut rt::c_void) -> bool {
        key1 == key2
    }
}

// Hashmap<void*, void*> which compares the key pointers directly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashMap {
    pub base: TemplateHashMapImpl_void_ptr_9936,
}

impl HashMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TemplateHashMapImpl_void_ptr_9936::dtor(this as *mut TemplateHashMapImpl_void_ptr_9936);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTemplateHashMapImpl_ZoneAllocationPolicy {
    pub base: TemplateHashMapImpl_void_ptr_3292,
}

impl HashMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, capacity: u32, allocator: DefaultAllocationPolicy) {
        TemplateHashMapImpl_void_ptr_9936::ctor(
            this as *mut TemplateHashMapImpl_void_ptr_9936,
            capacity,
            rt::zeroed!(KeyEqualityMatcher_void_ptr),
            allocator,
        );
    }
}

impl PointerTemplateHashMapImpl_ZoneAllocationPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, capacity: u32, allocator: ZoneAllocationPolicy) {
        TemplateHashMapImpl_void_ptr_3292::ctor_u32(
            this as *mut TemplateHashMapImpl_void_ptr_3292,
            capacity,
            rt::zeroed!(KeyEqualityMatcher_void_ptr),
            allocator,
        );
    }

    #[inline]
    pub unsafe fn ctor_PointerTemplateHashMapImpl_ZoneAllocationPolicy_ref(
        this: *mut Self,
        other: *const Self,
        allocator: ZoneAllocationPolicy,
    ) {
        TemplateHashMapImpl_void_ptr_3292::ctor(
            this as *mut TemplateHashMapImpl_void_ptr_3292,
            other as *const TemplateHashMapImpl_void_ptr_3292,
            allocator,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        TemplateHashMapImpl_void_ptr_3292::op_assign(
            &raw mut (*this).base,
            other as *mut TemplateHashMapImpl_void_ptr_3292,
        );
        this
    }
}

// A hash map for pointer keys and values with an STL-like interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMap_Literal_83ba {
    pub base: TemplateHashMapImpl_void_ptr_9024,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMap_Literal_3d16 {
    pub base: TemplateHashMapImpl_void_ptr_9024,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMap_Literal_83ba_value_type {
    pub first: *mut Literal,
    pub second: *mut Accessors_ClassLiteralProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMap_Literal_3d16_value_type {
    pub first: *mut Literal,
    pub second: *mut Accessors_ObjectLiteralProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMap_Literal_83ba_Iterator_ {
    pub map_: *const TemplateHashMapImpl_void_ptr_9024,
    pub entry_: *mut TemplateHashMapEntry_void_ptr_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateHashMap_Literal_3d16_Iterator_ {
    pub map_: *const TemplateHashMapImpl_void_ptr_9024,
    pub entry_: *mut TemplateHashMapEntry_void_ptr_void_ptr,
}

impl TemplateHashMap_Literal_83ba_Iterator_ {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut TemplateHashMap_Literal_83ba_value_type {
        (*this).entry_ as *mut TemplateHashMap_Literal_83ba_value_type
    }
}

impl TemplateHashMap_Literal_3d16_Iterator_ {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut TemplateHashMap_Literal_3d16_value_type {
        (*this).entry_ as *mut TemplateHashMap_Literal_3d16_value_type
    }
}

impl TemplateHashMap_Literal_83ba_Iterator_ {
    #[inline]
    pub unsafe fn new(
        map: *const TemplateHashMapImpl_void_ptr_9024,
        entry: *mut TemplateHashMapEntry_void_ptr_void_ptr,
    ) -> Self {
        Self { map_: map, entry_: entry }
    }
}

impl TemplateHashMap_Literal_3d16_Iterator_ {
    #[inline]
    pub unsafe fn new(
        map: *const TemplateHashMapImpl_void_ptr_9024,
        entry: *mut TemplateHashMapEntry_void_ptr_void_ptr,
    ) -> Self {
        Self { map_: map, entry_: entry }
    }
}

impl TemplateHashMap_Literal_83ba {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
        allocator: ZoneAllocationPolicy,
    ) {
        TemplateHashMapImpl_void_ptr_9024::ctor(
            this as *mut TemplateHashMapImpl_void_ptr_9024,
            TemplateHashMapImpl_void_ptr_9024::kDefaultHashMapCapacity,
            HashEqualityThenKeyMatcher_void_ptr_fn::new(match_),
            allocator,
        );
    }
}

impl TemplateHashMap_Literal_3d16 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        match_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> bool>,
        allocator: ZoneAllocationPolicy,
    ) {
        TemplateHashMapImpl_void_ptr_9024::ctor(
            this as *mut TemplateHashMapImpl_void_ptr_9024,
            TemplateHashMapImpl_void_ptr_9024::kDefaultHashMapCapacity,
            HashEqualityThenKeyMatcher_void_ptr_fn::new(match_),
            allocator,
        );
    }
}

impl TemplateHashMap_Literal_83ba {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *mut Literal, insert: bool) -> TemplateHashMap_Literal_83ba_Iterator_ {
        if insert {
            return TemplateHashMap_Literal_83ba_Iterator_::new(
                this as *const TemplateHashMapImpl_void_ptr_9024,
                TemplateHashMapImpl_void_ptr_9024::LookupOrInsert(
                    this as *mut TemplateHashMapImpl_void_ptr_9024,
                    &(key as *mut rt::c_void),
                    Literal::Hash(key),
                ),
            );
        }
        TemplateHashMap_Literal_83ba_Iterator_::new(
            this as *const TemplateHashMapImpl_void_ptr_9024,
            TemplateHashMapImpl_void_ptr_9024::Lookup(
                this as *const TemplateHashMapImpl_void_ptr_9024,
                &(key as *mut rt::c_void),
                Literal::Hash(key),
            ),
        )
    }
}

impl TemplateHashMap_Literal_3d16 {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *mut Literal, insert: bool) -> TemplateHashMap_Literal_3d16_Iterator_ {
        if insert {
            return TemplateHashMap_Literal_3d16_Iterator_::new(
                this as *const TemplateHashMapImpl_void_ptr_9024,
                TemplateHashMapImpl_void_ptr_9024::LookupOrInsert(
                    this as *mut TemplateHashMapImpl_void_ptr_9024,
                    &(key as *mut rt::c_void),
                    Literal::Hash(key),
                ),
            );
        }
        TemplateHashMap_Literal_3d16_Iterator_::new(
            this as *const TemplateHashMapImpl_void_ptr_9024,
            TemplateHashMapImpl_void_ptr_9024::Lookup(
                this as *const TemplateHashMapImpl_void_ptr_9024,
                &(key as *mut rt::c_void),
                Literal::Hash(key),
            ),
        )
    }
}
