// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/embedder-data-slot-inl.h, src/objects/embedder-data-slot.h

use crate::include::v8_isolate;
use crate::include::cppgc::allocation::make_garbage_collected_void;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::{
    ExternalPointerTag, FIRST_EMBEDDER_DATA_TAG, HEAP_OBJECT_TAG, LAST_EMBEDDER_DATA_TAG, NULL_ADDRESS,
    NULL_CPP_HEAP_POINTER_HANDLE, SMI_SHIFT_SIZE, TagRange,
};
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::logging::check;
use crate::src::base::memory::read_unaligned_value;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{INT32_SIZE, TAGGED_SIZE};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::object_macros::field_addr;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::slots::{CppHeapPointerSlot, SlotBaseEmbedderDataSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::union::UnionCppHeapExternalObject;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::cppheap_pointer_tag::EMBEDDER_DATA_SLOT_TAG;
use crate::src::sandbox::isolate::IsolateForPointerCompression;

/// A wrapper CppGC object referenced by the CppHeapPointerTable for entries in
/// EmbedderDataSlot that store arbitrary C++ pointers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderDataSlotWrapper {
    pub pointer: *mut rt::c_void,
    pub tag: ExternalPointerTag,
}

impl EmbedderDataSlotWrapper {
    #[inline]
    pub unsafe fn new(pointer: *mut rt::c_void, tag: ExternalPointerTag) -> Self { Self { pointer, tag } }

    #[inline]
    pub unsafe fn pointer(self) -> *mut rt::c_void { self.pointer }

    #[inline]
    pub unsafe fn tag(self) -> ExternalPointerTag { self.tag }
}

/// An EmbedderDataSlot instance describes a EMBEDDER_DATA_SLOT_SIZE field ("slot")
/// holding an embedder data which may contain raw aligned pointer or a tagged
/// pointer (smi or heap object).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using respective load_XX() and
/// store_XX() methods.
/// Storing heap object through this slot may require triggering write barriers
/// so this operation must be done via static store_tagged() methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderDataSlot {
    pub base: SlotBaseEmbedderDataSlot,
}

impl EmbedderDataSlot {
    /// When the sandbox is enabled, an EmbedderDataSlot always contains a valid
    /// CppHeap pointer table index (initially, zero) in its "raw" part and a
    /// valid tagged value in its 32-bit "tagged" part.
    /// When pointer compression is disabled, an EmbedderDataSlot similarly
    /// contains two separate fields: a tagged value in its "tagged" part and a
    /// raw external pointer in its "raw" part.
    ///
    /// Layout (sandbox or no pointer compression):
    /// +-----------------------------------+-----------------------------------+
    /// | Tagged (Smi/Pointer)              | CppHeap Pointer Table Index /     |
    /// |                                   | CppHeap Pointer                   |
    /// +-----------------------------------+-----------------------------------+
    /// ^                                   ^
    /// TAGGED_PAYLOAD_OFFSET                CPP_HEAP_POINTER_OFFSET
    pub const TAGGED_PAYLOAD_OFFSET: i32 = 0;

    pub const CPP_HEAP_POINTER_OFFSET: i32 = TAGGED_SIZE;
}

pub trait New<T>: Sized {
    unsafe fn new(array: Tagged<T>, entry_index: i32) -> EmbedderDataSlot;
}

impl EmbedderDataSlot {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline(always)]
    pub unsafe fn new(array: Tagged<EmbedderDataArray>, entry_index: i32) -> Self {
        Self {
            base: SlotBaseEmbedderDataSlot::new(field_addr!(
                array,
                EmbedderDataArray::offset_of_element_at(entry_index) as usize
            )),
        }
    }
}

impl New<EmbedderDataArray> for EmbedderDataSlot {
    #[inline(always)]
    unsafe fn new(array: Tagged<EmbedderDataArray>, entry_index: i32) -> Self {
        EmbedderDataSlot::new(array, entry_index)
    }
}

impl EmbedderDataSlot {
    #[inline(always)]
    pub unsafe fn with_object(object: Tagged<JSObject>, embedder_field_index: i32) -> Self {
        Self {
            base: SlotBaseEmbedderDataSlot::new(field_addr!(
                object,
                JSObject::get_embedder_field_offset(object.arrow(), embedder_field_index) as usize
            )),
        }
    }
}

impl New<JSObject> for EmbedderDataSlot {
    #[inline(always)]
    unsafe fn new(object: Tagged<JSObject>, embedder_field_index: i32) -> Self {
        EmbedderDataSlot::with_object(object, embedder_field_index)
    }
}

impl EmbedderDataSlot {
    #[inline(always)]
    pub unsafe fn initialize(this: *mut Self, initial_value: TaggedObject) {
        // TODO(v8) initialize the slot with Smi::zero() instead. This'll also
        // guarantee that we don't need a write barrier.
        CompressedObjectSlot::new((*this).base.address() + Self::TAGGED_PAYLOAD_OFFSET as usize)
            .relaxed_store(initial_value);
        Self::clear_cpp_heap_pointer_field((*this).base.address());
    }

    #[inline(always)]
    pub unsafe fn load_tagged(self) -> TaggedObject {
        CompressedObjectSlot::new(self.base.address() + Self::TAGGED_PAYLOAD_OFFSET as usize).relaxed_load()
    }

    #[inline(always)]
    pub unsafe fn store_smi(this: *mut Self, value: TaggedSmi) {
        CompressedObjectSlot::new((*this).base.address() + Self::TAGGED_PAYLOAD_OFFSET as usize)
            .relaxed_store(TaggedObject::from_tagged_impl(value.base));
        // See store_raw() for the reasons behind two stores.
        Self::clear_cpp_heap_pointer_field((*this).base.address());
    }

    /// Setting an arbitrary tagged value requires triggering a write barrier
    /// which requires separate object and offset values, therefore these static
    /// functions also has the target object parameter.
    #[inline(always)]
    pub unsafe fn store_tagged(array: Tagged<EmbedderDataArray>, entry_index: i32, value: TaggedObject) {
        check!(is_smi_object(value) || V8HeapCompressionSchemeImpl::<MainCage>::get_ptr_compr_cage_base_address(value.base.ptr()) == V8HeapCompressionSchemeImpl::<MainCage>::get_ptr_compr_cage_base_address(array.base.base.ptr()), c"IsSmi(value) || V8HeapCompressionScheme::GetPtrComprCageBaseAddress(value.ptr()) == V8HeapCompressionScheme::GetPtrComprCageBaseAddress(array.ptr())");
        let slot_offset = EmbedderDataArray::offset_of_element_at(entry_index);
        let tagged_addr = (HeapObject::ptr(array.arrow() as *const HeapObject).wrapping_add(slot_offset as usize)
            + Self::TAGGED_PAYLOAD_OFFSET as usize)
            .wrapping_sub(HEAP_OBJECT_TAG as usize);
        CompressedObjectSlot::new(tagged_addr).relaxed_store(value);
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            array.deref() as *mut HeapObject,
            CompressedMaybeObjectSlot::new(tagged_addr),
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // See store_raw() for the reasons behind two stores.
        Self::clear_cpp_heap_pointer_field(field_addr!(array, slot_offset as usize));
    }

    #[inline(always)]
    pub unsafe fn store_tagged_js_object(object: Tagged<JSObject>, embedder_field_index: i32, value: TaggedObject) {
        check!(is_smi_object(value) || V8HeapCompressionSchemeImpl::<MainCage>::get_ptr_compr_cage_base_address(value.base.ptr()) == V8HeapCompressionSchemeImpl::<MainCage>::get_ptr_compr_cage_base_address(object.base.base.ptr()), c"IsSmi(value) || V8HeapCompressionScheme::GetPtrComprCageBaseAddress(value.ptr()) == V8HeapCompressionScheme::GetPtrComprCageBaseAddress(object.ptr())");
        let slot_offset = JSObject::get_embedder_field_offset(object.arrow(), embedder_field_index);
        CompressedObjectSlot::new(
            (HeapObject::ptr(object.arrow() as *const HeapObject).wrapping_add(slot_offset as usize)
                + Self::TAGGED_PAYLOAD_OFFSET as usize)
                .wrapping_sub(HEAP_OBJECT_TAG as usize),
        )
        .relaxed_store(value);
        WriteBarrier::for_value_object(
            object.base,
            HeapObject::raw_maybe_weak_field(
                object.arrow() as *const HeapObject,
                slot_offset + Self::TAGGED_PAYLOAD_OFFSET,
            ),
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // See store_raw() for the reasons behind two stores.
        Self::clear_cpp_heap_pointer_field(field_addr!(object, slot_offset as usize));
    }

    #[inline(always)]
    pub unsafe fn clear_cpp_heap_pointer_field(slot_address: usize) {
        CppHeapPointerSlot::new(slot_address.wrapping_add(Self::CPP_HEAP_POINTER_OFFSET as usize))
            .relaxed_store_handle(NULL_CPP_HEAP_POINTER_HANDLE);
    }

    #[inline(always)]
    pub unsafe fn to_aligned_pointer(
        self,
        mut isolate: IsolateForPointerCompression,
        out_pointer: *mut *mut rt::c_void,
        tag_range: TagRange,
    ) -> bool {
        // We don't care about atomicity of access here because embedder slots
        // are accessed this way only from the main thread via API during "mutator"
        // phase which is properly synched with GC (concurrent marker may still look
        // at the tagged part of the embedder slot but read-only access is ok).

        let slot = CppHeapPointerSlot::new(self.base.address().wrapping_add(Self::CPP_HEAP_POINTER_OFFSET as usize));
        let handle = slot.relaxed_load_handle();
        if handle == NULL_CPP_HEAP_POINTER_HANDLE {
            *out_pointer = std::ptr::null_mut::<rt::c_void>();
            return true;
        }
        let wrapper_addr = CppHeapPointerTable::get(
            IsolateForPointerCompression::get_cpp_heap_pointer_table(&raw mut isolate),
            handle,
            tag_range,
        );
        if wrapper_addr == NULL_ADDRESS {
            *out_pointer = std::ptr::null_mut::<rt::c_void>();
            return true;
        }
        *out_pointer = wrapper_addr as *mut rt::c_void;
        true
    }

    /// Tries reinterpret the value as an aligned pointer and sets *out_result to
    /// the pointer-like value. Note, that some Smis could still look like an
    /// aligned pointers.
    /// Returns true on success.
    /// When the sandbox is enabled, calling this method when the raw part of the
    /// slot does not contain valid external pointer table index is undefined
    /// behaviour and most likely result in crashes.
    #[inline(always)]
    pub unsafe fn to_aligned_pointer_external_pointer_tag_range(
        self,
        isolate: IsolateForPointerCompression,
        out_pointer: *mut *mut rt::c_void,
        tag_range: TagRange,
    ) -> bool {
        let mut raw_ptr: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        if !self.to_aligned_pointer(isolate, &raw mut raw_ptr, TagRange::new(EMBEDDER_DATA_SLOT_TAG)) {
            *out_pointer = std::ptr::null_mut::<rt::c_void>();
            return false;
        }
        if raw_ptr.is_null() {
            *out_pointer = std::ptr::null_mut::<rt::c_void>();
            return true;
        }
        let wrapper = raw_ptr as *mut EmbedderDataSlotWrapper;
        if tag_range.contains((*wrapper).tag()) {
            *out_pointer = (*wrapper).pointer();
            return true;
        }
        *out_pointer = std::ptr::null_mut::<rt::c_void>();
        true
    }

    /// Deprecated, either use to_aligned_pointer with a `tag_range`, or use
    /// `ToGenericAlignedPointer to indicate that the read pointer will not be
    /// dereferenced.
    #[inline(always)]
    pub unsafe fn deprecated_to_aligned_pointer(
        self,
        isolate: IsolateForPointerCompression,
        out_pointer: *mut *mut rt::c_void,
    ) -> bool {
        self.to_aligned_pointer_external_pointer_tag_range(
            isolate,
            out_pointer,
            TagRange::with_last(FIRST_EMBEDDER_DATA_TAG, LAST_EMBEDDER_DATA_TAG),
        )
    }

    /// Returns true if the pointer was successfully stored or false if the pointer
    /// was improperly aligned.
    #[inline(always)]
    pub unsafe fn store_aligned_pointer(
        this: *mut Self,
        isolate: *mut Isolate,
        host: TaggedHeapObject,
        ptr: *mut rt::c_void,
        tag: CppHeapPointerTag,
    ) -> bool {
        let value = ptr as usize;
        let slot = CppHeapPointerSlot::new((*this).base.address().wrapping_add(Self::CPP_HEAP_POINTER_OFFSET as usize));
        let mut handle = slot.relaxed_load_handle();
        let table =
            IsolateForPointerCompression::get_cpp_heap_pointer_table(&mut IsolateForPointerCompression::new(isolate));
        if ptr.is_null() {
            if handle != NULL_CPP_HEAP_POINTER_HANDLE {
                CppHeapPointerTable::set(table, handle, NULL_ADDRESS, tag);
            }
        } else {
            if handle == NULL_CPP_HEAP_POINTER_HANDLE {
                let space = IsolateForPointerCompression::get_cpp_heap_pointer_table_space(
                    &mut IsolateForPointerCompression::new(isolate),
                );
                handle = CppHeapPointerTable::allocate_and_initialize_entry(table, space, value, tag);
                slot.release_store_handle(handle);
            } else {
                CppHeapPointerTable::set(table, handle, value, tag);
            }
            WriteBarrier::for_cpp_heap_pointer(
                cast::<TaggedHeapObject, TaggedUnion<UnionCppHeapExternalObject>, UnionCppHeapExternalObject, HeapObject>(
                    host,
                ),
                slot,
                ptr,
            );
        }
        CompressedObjectSlot::new((*this).base.address() + Self::TAGGED_PAYLOAD_OFFSET as usize)
            .relaxed_store(TaggedObject::from_tagged_impl(Smi::zero().base));
        true
    }

    #[inline(always)]
    pub unsafe fn store_aligned_pointer_direct_handle<T: Copy>(
        isolate: *mut Isolate,
        host: DirectHandle<T>,
        entry_or_embedder_field_index: i32,
        mut ptr: *mut rt::c_void,
        mut tag: ExternalPointerTag,
    ) -> bool
    where
        Self: New<T>,
    {
        let mut wrapper: *mut EmbedderDataSlotWrapper = std::ptr::null_mut::<EmbedderDataSlotWrapper>();
        if !ptr.is_null() {
            let v8_isolate = isolate as *mut v8_isolate::Isolate;
            let alloc_handle = CppHeap::get_allocation_handle(v8_isolate::Isolate::get_cpp_heap(v8_isolate));
            wrapper = make_garbage_collected_void(alloc_handle, &raw mut ptr, &raw mut tag);
        }
        let mut slot = <Self as New<T>>::new(host.deref(), entry_or_embedder_field_index);
        Self::store_aligned_pointer(
            &raw mut slot,
            isolate,
            host.deref().base,
            wrapper as *mut rt::c_void,
            EMBEDDER_DATA_SLOT_TAG,
        )
    }

    #[inline(always)]
    pub unsafe fn store_tagged_without_barrier(this: *mut Self, value: TaggedObject) {
        CompressedObjectSlot::new((*this).base.address() + Self::TAGGED_PAYLOAD_OFFSET as usize).relaxed_store(value);
        Self::clear_cpp_heap_pointer_field((*this).base.address());
    }

    #[inline(always)]
    pub unsafe fn store_handle_without_barrier(
        this: *mut Self,
        mut isolate: IsolateForPointerCompression,
        handle: u32,
    ) -> bool {
        let table = IsolateForPointerCompression::get_cpp_heap_pointer_table(&raw mut isolate);
        let space = IsolateForPointerCompression::get_cpp_heap_pointer_table_space(&raw mut isolate);
        let new_handle = CppHeapPointerTable::duplicate_entry(table, space, handle);
        if new_handle == NULL_CPP_HEAP_POINTER_HANDLE {
            return false;
        }
        let slot = CppHeapPointerSlot::new((*this).base.address().wrapping_add(Self::CPP_HEAP_POINTER_OFFSET as usize));
        slot.release_store_handle(new_handle);
        CompressedObjectSlot::new((*this).base.address() + Self::TAGGED_PAYLOAD_OFFSET as usize)
            .relaxed_store(TaggedObject::from_tagged_impl(Smi::zero().base));
        true
    }

    /// IMPORTANT: load_raw and store_raw are strictly intended for temporary
    /// in-place save-and-restore of an object's embedder slots during snapshot
    /// serialization (see ContextSerializer::serialize_object_with_embedder_fields).
    /// They must NEVER be used to copy or duplicate embedder slot contents across
    /// different objects or slots, as doing so would duplicate raw
    /// CppHeapPointerHandles without updating the CppHeapPointerTable.
    #[inline(always)]
    pub unsafe fn load_raw(
        self,
        isolate: IsolateForPointerCompression,
        no_gc: PerThreadAssertScopeEmpty<false>,
    ) -> usize {
        // We don't care about atomicity of access here because embedder slots
        // are accessed this way only by serializer from the main thread when
        // GC is not active (concurrent marker may still look at the tagged part
        // of the embedder slot but read-only access is ok).

        // TODO(ishell, v8:8875): When pointer compression is enabled 8-byte size
        // fields (external pointers, doubles and BigInt data) are only TAGGED_SIZE
        // aligned so we have to use unaligned pointer friendly way of accessing them
        // in order to avoid undefined behavior in C++ code.
        read_unaligned_value::<usize>(self.base.address())
    }

    /// IMPORTANT: load_raw and store_raw are strictly intended for temporary
    /// in-place save-and-restore of an object's embedder slots during snapshot
    /// serialization (see ContextSerializer::serialize_object_with_embedder_fields).
    /// They must NEVER be used to copy or duplicate embedder slot contents across
    /// different objects or slots, as doing so would duplicate raw
    /// CppHeapPointerHandles without updating the CppHeapPointerTable.
    #[inline(always)]
    pub unsafe fn store_raw(
        this: *mut Self,
        isolate: IsolateForPointerCompression,
        value: usize,
        no_gc: PerThreadAssertScopeEmpty<false>,
    ) {
        const { assert!(SMI_SHIFT_SIZE == 0) };
        const { assert!(TAGGED_SIZE == INT32_SIZE) };
        // We have to do two 32-bit stores here because
        // 1) tagged part modifications must be atomic to be properly synchronized
        //    with the concurrent marker.
        // 2) atomicity of full pointer store is not guaranteed for embedder slots
        //    since the address of the slot may not be SYSTEM_POINTER_SIZE aligned
        //    (only TAGGED_SIZE alignment is guaranteed).
        // TODO(ishell, v8:8875): revisit this once the allocation alignment
        // inconsistency is fixed.
        let lo = value as i32 as usize;
        CompressedObjectSlot::new((*this).base.address() + Self::TAGGED_PAYLOAD_OFFSET as usize)
            .relaxed_store(TaggedObject::from_tagged_impl(TaggedSmi::with_ptr(lo).base));
        let hi = (value >> 32) as u32;
        // The raw part of the payload does not contain a valid tagged value, so we
        // need to use a raw store operation for it here.
        AsAtomicImpl::<i32>::relaxed_store_2(
            (*this).base.address().wrapping_add(Self::CPP_HEAP_POINTER_OFFSET as usize) as *mut i32,
            hi as i32,
        );
    }

    #[inline(always)]
    pub unsafe fn must_clear_during_serialization(this: *mut Self, no_gc: PerThreadAssertScopeEmpty<false>) -> bool {
        // Serialization must avoid writing external pointer handles.  If we were to
        // accidentally write an external pointer handle, that ends up deserializing
        // as a dangling pointer.  For consistency it would be nice to avoid writing
        // external pointers also in the wide-pointer case, but as we can't
        // distinguish between Smi values and pointers we just leave them be.

        let location = (*this).base.address().wrapping_add(Self::CPP_HEAP_POINTER_OFFSET as usize) as *mut u32;
        AsAtomicImpl::<i32>::relaxed_load_u32(location) != NULL_CPP_HEAP_POINTER_HANDLE
    }
}
