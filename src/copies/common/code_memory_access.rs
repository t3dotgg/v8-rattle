// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/code-memory-access-inl.h, src/common/code-memory-access.cc, src/common/code-memory-access.h

use crate::lib::atomic::{AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_RELAXED};
use crate::lib::map::{MapJitPage, __map_iterator};
use crate::lib::optional::{OptionalMoveBaseRwxMemoryWriteScope, optional_2};
use crate::lib::tree::{TreeIteratorJitAllocation, TreeNodeJitAllocation, TreeNodeJitPage};
use crate::src::base::logging::{check_le, unreachable, v8_fatal};
use crate::src::common::code_memory_access::{
    JitAllocationType, JitPage, RwxMemoryWriteScope, TRUSTED_DATA, ThreadIsolation, ThreadIsolationStlAllocator,
    ThreadIsolationStlAllocatorJitAllocation, WritableFreeSpace, WritableJitAllocation,
};
use crate::src::common::globals::{RelaxedStoreTag, ReleaseStoreTag};
use crate::src::common::ptr_compr::write_maybe_unaligned_value;
use crate::src::copies::base::logging::cmp_eq_impl_jit_allocation_type;
use crate::src::libplatform::default_thread_isolated_allocator::DefaultThreadIsolatedAllocator;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::{TaggedField, TaggedFieldCode};

impl ThreadIsolationStlAllocatorJitAllocation {
    #[inline]
    pub unsafe fn new(p1: ThreadIsolationStlAllocator<TreeNodeJitAllocation>) -> Self {
        Self { _empty: 0, _of: std::marker::PhantomData }
    }
}

pub unsafe fn eq(p1: ThreadIsolationStlAllocatorJitAllocation, p2: ThreadIsolationStlAllocatorJitAllocation) -> bool {
    true
}

impl WritableJitAllocation {
    /// Writes a header slot either as a primitive or as a Tagged value.
    /// Important: this function will not trigger a write barrier by itself,
    /// since we want to keep the code running with write access to executable
    /// memory to a minimum. You should trigger the write barriers after this
    /// function goes out of scope.
    #[inline(always)]
    pub unsafe fn write_header_slot_u32(this: *mut Self, value: u32) {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        // This assert is no strict requirement, it just guards against
        // non-implemented functionality.
        write_maybe_unaligned_value::<u32>((*this).address.wrapping_add(12), value);
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_map_word(this: *mut Self, value: MapWord) {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        // This assert is no strict requirement, it just guards against
        // non-implemented functionality.
        <TaggedField<MapWord>>::relaxed_store_map_word(HeapObject::from_address((*this).address), value);
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_smi(this: *mut Self, value: TaggedSmi, p2: ReleaseStoreTag) {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        // These asserts are no strict requirements, they just guard against
        // non-implemented functionality.
        <TaggedField<Smi, 4>>::release_store(HeapObject::from_address((*this).address), value);
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_map(this: *mut Self, value: Tagged<Map>, p2: RelaxedStoreTag) {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        <TaggedField<Map>>::relaxed_store_map_word(HeapObject::from_address((*this).address), value);
    }

    #[inline(always)]
    pub unsafe fn write_protected_pointer_header_slot_code(this: *mut Self, value: Tagged<Code>, p2: ReleaseStoreTag) {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        TaggedFieldCode::release_store(HeapObject::from_address((*this).address), value);
    }

    #[inline(always)]
    pub unsafe fn write_header_slot_usize(this: *mut Self, address: usize, value: TaggedObject, tag: RelaxedStoreTag) {
        let _cmp = cmp_eq_impl_jit_allocation_type((*this).allocation.type_(), JitAllocationType::InstructionStream);
        rt::check!(_cmp, v8_fatal, c"allocation_.Type() == ThreadIsolation::JitAllocationType::kInstructionStream");
        let offset = address.wrapping_sub((*this).address);
        match offset {
            4 /* kCodeOffset */ => {
                Self::write_protected_pointer_header_slot::<TaggedObject, Object, 4, 4>(this, value, tag);
            }
            8 /* kRelocationInfoOffset */ => {
                Self::write_protected_pointer_header_slot::<TaggedObject, Object, 8, 8>(this, value, tag);
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline(always)]
    pub unsafe fn write_value_usize(this: *mut Self, address: usize, value: usize, p3: RelaxedStoreTag) {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        AtomicBaseUsize::store(&raw mut (*(address as *mut AtomicUsize)).base.base, value, MEMORY_ORDER_RELAXED);
    }
}

impl WritableFreeSpace {
    #[inline(always)]
    pub unsafe fn write_header_slot_map(this: *const Self, value: Tagged<Map>, p2: RelaxedStoreTag) {
        let object = HeapObject::from_address((*this).address);
        // TODO(v8:13355): add validation before the write.
        <TaggedField<Map>>::relaxed_store_map_word(object, value);
    }
}

impl ThreadIsolation {
    /// Allocate and construct C++ objects using memory backed by the
    /// ThreadIsolated allocator.
    pub unsafe fn construct_new_jit_page(ptr: *mut *mut JitPage, args: *mut usize) {
        if Self::enabled() {
            let object = (*TRUSTED_DATA.p()).allocator;
            *ptr = DefaultThreadIsolatedAllocator::allocate(
                object as *mut DefaultThreadIsolatedAllocator,
                size_of::<JitPage>(),
            ) as *mut JitPage;
            if (*ptr).is_null() {
                return;
            }
            JitPage::construct(*ptr, *args);
        } else {
            let p = rt::operator_new(size_of::<JitPage>()) as *mut JitPage;
            JitPage::construct(p, *args);
            *ptr = p;
        }
    }

    pub unsafe fn delete_usize(ptr: *mut MapJitPage) {
        if Self::enabled() {
            MapJitPage::destroy_4::<ThreadIsolationStlAllocator<TreeNodeJitPage>>(ptr);
            let object = (*TRUSTED_DATA.p()).allocator;
            DefaultThreadIsolatedAllocator::free(object as *mut DefaultThreadIsolatedAllocator, ptr as *mut rt::c_void);
        } else if !ptr.is_null() {
            MapJitPage::destroy_4::<ThreadIsolationStlAllocator<TreeNodeJitPage>>(ptr);
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }
}

pub unsafe fn allocation_is_behind_range(
    range_start: usize,
    range_size: usize,
    it: *const __map_iterator<TreeIteratorJitAllocation>,
) -> bool {
    let range_end = range_start.wrapping_add(range_size);
    let allocation_start = (*__map_iterator::<TreeIteratorJitAllocation>::arrow(it)).first;
    let allocation_size = (*__map_iterator::<TreeIteratorJitAllocation>::arrow(it)).second.size();
    let allocation_end = allocation_start.wrapping_add(allocation_size);
    if allocation_start >= range_end {
        return true;
    }
    check_le!(allocation_end, range_end, c"allocation_end <= range_end");
    false
}
