//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_destructor.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::string::basic_string;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter_Info;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MapMaskAndOr;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTable_SnapshotData, turboshaft_SnapshotTableEntry_0c7b9};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::objects::module::Module_InState_SourceTextModule_5_6;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::TrustedObject;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor<_Alloc> {
    pub __alloc_: *mut _Alloc,
    pub __s_: usize,
}

#[cfg(feature = "unittests")]
pub type __allocator_destructor_allocator_WalkState_bool = __allocator_destructor<allocator<WalkState<bool>>>;

#[cfg(feature = "unittests")]
pub type __allocator_destructor_allocator_WalkState_i32 = __allocator_destructor<allocator<WalkState<i32>>>;

#[cfg(feature = "unittests")]
pub type __allocator_destructor_allocator_WalkState_Frag = __allocator_destructor<allocator<WalkState<Frag>>>;

#[cfg(feature = "unittests")]
pub type __allocator_destructor_allocator_WalkState_Info_ptr =
    __allocator_destructor<allocator<WalkState<*mut Prefilter_Info>>>;

#[cfg(feature = "unittests")]
pub type __allocator_destructor_allocator_WalkState_Regexp_ptr =
    __allocator_destructor<allocator<WalkState<*mut Regexp>>>;

pub type __allocator_destructor_allocator_string = __allocator_destructor<allocator<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_99a7 =
    __allocator_destructor<RecyclingZoneAllocator<Handle<Module_InState_SourceTextModule_5_6>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_3196 = __allocator_destructor<RecyclingZoneAllocator<Handle<TrustedObject>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_9ea0 = __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<bool>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_953a =
    __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<*const ValueNode>>>;

#[cfg(feature = "unittests")]
pub type __allocator_destructor_5ca7 = __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<i32>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_6776 =
    __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<MapMaskAndOr>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_f2ce = __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<Type>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_8fc2 =
    __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<*mut ValueNode>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_187c =
    __allocator_destructor<RecyclingZoneAllocator<SnapshotTable_SnapshotData<ValueType>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_80b7 =
    __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<bool>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_76dc =
    __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<*const ValueNode>>>;

#[cfg(feature = "unittests")]
pub type __allocator_destructor_0651 =
    __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<i32>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_8e95 =
    __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<MapMaskAndOr>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_015f =
    __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<Type>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_2c8c =
    __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<*mut ValueNode>>>;

#[cfg(feature = "v8")]
pub type __allocator_destructor_3577 =
    __allocator_destructor<RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_0c7b9<ValueType>>>;

impl<_Alloc: Copy> __allocator_destructor<_Alloc> {
    #[inline]
    pub unsafe fn new(__a: *mut _Alloc, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl<T: Copy> __allocator_destructor<allocator<T>> {
    #[inline]
    pub unsafe fn __Cr_call_T_50a11(this: *mut Self, __p: *mut T) {
        allocator_traits::<allocator<T>>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __p, (*this).__s_);
    }

    #[inline]
    pub unsafe fn __Cr_call_T_aa665(this: *mut Self, __p: *mut T) {
        allocator_traits::<allocator<T>>::__Cr_deallocate_T_T_usize_80f13((*this).__alloc_, __p, (*this).__s_);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __allocator_destructor<RecyclingZoneAllocator<T>> {
    #[inline]
    pub unsafe fn __Cr_call_T_a6a6b(this: *mut Self, __p: *mut T) {
        allocator_traits::<RecyclingZoneAllocator<T>>::__Cr_deallocate_T_T_usize_8f731(
            (*this).__alloc_,
            __p,
            (*this).__s_,
        );
    }
}
