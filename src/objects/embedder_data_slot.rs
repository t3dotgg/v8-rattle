// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/embedder-data-slot-inl.h, src/objects/embedder-data-slot.h

use crate::include::cppgc::allocation::MakeGarbageCollected_3b84;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::{
    ExternalPointerTag, TagRange, kFirstEmbedderDataTag, kHeapObjectTag, kLastEmbedderDataTag, kNullAddress,
    kNullCppHeapPointerHandle, kSmiShiftSize,
};
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::base_ReadUnalignedValue_usize_28_77a81;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{kInt32Size, kTaggedSize};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::internal_Cast_Tagged_HeapObject_SourceLocation_520_4cb01;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::slots::{CppHeapPointerSlot, SlotBase};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::union::Union_JSObject_bc8a;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::cppheap_pointer_tag::kEmbedderDataSlotTag;
use crate::src::sandbox::isolate::IsolateForPointerCompression;

impl EmbedderDataSlot {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline(always)]
    pub unsafe fn new_Tagged_EmbedderDataArray(
        array: internal_Tagged_c3d49<EmbedderDataArray>,
        entry_index: i32,
    ) -> Self {
        Self {
            base: <SlotBase<Self, usize>>::new(
                HeapObject::ptr(array.op_arrow() as *const HeapObject)
                    .wrapping_add(EmbedderDataArray::OffsetOfElementAt(entry_index) as usize)
                    .wrapping_sub(kHeapObjectTag as usize),
            ),
        }
    }

    #[inline(always)]
    pub unsafe fn new(object: internal_Tagged_c3d49<JSObject>, embedder_field_index: i32) -> Self {
        Self {
            base: <SlotBase<Self, usize>>::new(
                HeapObject::ptr(object.op_arrow() as *const HeapObject)
                    .wrapping_add(JSObject::GetEmbedderFieldOffset(object.op_arrow(), embedder_field_index) as usize)
                    .wrapping_sub(kHeapObjectTag as usize),
            ),
        }
    }

    #[inline(always)]
    pub unsafe fn Initialize(this: *mut Self, initial_value: Tagged_Object) {
        // TODO(v8) initialize the slot with Smi::zero() instead. This'll also
        // guarantee that we don't need a write barrier.
        CompressedObjectSlot::new((*this).base.address().wrapping_add(Self::kTaggedPayloadOffset as usize))
            .Relaxed_Store(initial_value);
        Self::clear_cpp_heap_pointer_field((*this).base.address());
    }

    #[inline(always)]
    pub unsafe fn load_tagged(self) -> Tagged_Object {
        CompressedObjectSlot::new(self.base.address().wrapping_add(Self::kTaggedPayloadOffset as usize)).Relaxed_Load()
    }

    #[inline(always)]
    pub unsafe fn store_smi(this: *mut Self, value: Tagged_Smi) {
        CompressedObjectSlot::new((*this).base.address().wrapping_add(Self::kTaggedPayloadOffset as usize))
            .Relaxed_Store(Tagged_Object::new_TaggedImpl_1_usize(value.base));
        // See store_raw() for the reasons behind two stores.
        Self::clear_cpp_heap_pointer_field((*this).base.address());
    }

    /// Setting an arbitrary tagged value requires triggering a write barrier
    /// which requires separate object and offset values, therefore these static
    /// functions also has the target object parameter.
    #[inline(always)]
    pub unsafe fn store_tagged_Tagged_EmbedderDataArray(
        array: internal_Tagged_c3d49<EmbedderDataArray>,
        entry_index: i32,
        value: Tagged_Object,
    ) {
        rt::check!(IsSmi_Tagged_Object(value) || V8HeapCompressionSchemeImpl::<MainCage>::GetPtrComprCageBaseAddress(value.base.ptr()) == V8HeapCompressionSchemeImpl::<MainCage>::GetPtrComprCageBaseAddress(array.base.base.ptr()), V8_Fatal, c"IsSmi(value) || V8HeapCompressionScheme::GetPtrComprCageBaseAddress(value.ptr()) == V8HeapCompressionScheme::GetPtrComprCageBaseAddress(array.ptr())");
        let slot_offset = EmbedderDataArray::OffsetOfElementAt(entry_index);
        let tagged_addr = HeapObject::ptr(array.op_arrow() as *const HeapObject)
            .wrapping_add(slot_offset as usize)
            .wrapping_add(Self::kTaggedPayloadOffset as usize)
            .wrapping_sub(kHeapObjectTag as usize);
        CompressedObjectSlot::new(tagged_addr).Relaxed_Store(value);
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            array.op_deref() as *mut HeapObject,
            CompressedMaybeObjectSlot::new(tagged_addr),
            value,
            UPDATE_WRITE_BARRIER,
        );
        // See store_raw() for the reasons behind two stores.
        Self::clear_cpp_heap_pointer_field(
            HeapObject::ptr(array.op_arrow() as *const HeapObject)
                .wrapping_add(slot_offset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
        );
    }

    #[inline(always)]
    pub unsafe fn store_tagged(
        object: internal_Tagged_c3d49<JSObject>,
        embedder_field_index: i32,
        value: Tagged_Object,
    ) {
        rt::check!(IsSmi_Tagged_Object(value) || V8HeapCompressionSchemeImpl::<MainCage>::GetPtrComprCageBaseAddress(value.base.ptr()) == V8HeapCompressionSchemeImpl::<MainCage>::GetPtrComprCageBaseAddress(object.base.base.ptr()), V8_Fatal, c"IsSmi(value) || V8HeapCompressionScheme::GetPtrComprCageBaseAddress(value.ptr()) == V8HeapCompressionScheme::GetPtrComprCageBaseAddress(object.ptr())");
        let slot_offset = JSObject::GetEmbedderFieldOffset(object.op_arrow(), embedder_field_index);
        CompressedObjectSlot::new(
            HeapObject::ptr(object.op_arrow() as *const HeapObject)
                .wrapping_add(slot_offset as usize)
                .wrapping_add(Self::kTaggedPayloadOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
        )
        .Relaxed_Store(value);
        WriteBarrier::ForValue_Object_Tagged_HeapObject(
            object.base,
            HeapObject::RawMaybeWeakField(
                object.op_arrow() as *const HeapObject,
                slot_offset.wrapping_add(Self::kTaggedPayloadOffset),
            ),
            value,
            UPDATE_WRITE_BARRIER,
        );
        // See store_raw() for the reasons behind two stores.
        Self::clear_cpp_heap_pointer_field(
            HeapObject::ptr(object.op_arrow() as *const HeapObject)
                .wrapping_add(slot_offset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
        );
    }

    #[inline(always)]
    pub unsafe fn clear_cpp_heap_pointer_field(slot_address: usize) {
        CppHeapPointerSlot::new(slot_address.wrapping_add(Self::kCppHeapPointerOffset as usize))
            .Relaxed_StoreHandle(kNullCppHeapPointerHandle);
    }

    #[inline(always)]
    pub unsafe fn ToAlignedPointer(
        self,
        mut isolate: IsolateForPointerCompression,
        out_pointer: *mut *mut rt::c_void,
        tag_range: TagRange,
    ) -> bool {
        // We don't care about atomicity of access here because embedder slots
        // are accessed this way only from the main thread via API during "mutator"
        // phase which is properly synched with GC (concurrent marker may still look
        // at the tagged part of the embedder slot but read-only access is ok).

        let slot = CppHeapPointerSlot::new(self.base.address().wrapping_add(Self::kCppHeapPointerOffset as usize));
        let handle = slot.Relaxed_LoadHandle();
        if handle == kNullCppHeapPointerHandle {
            *out_pointer = std::ptr::null_mut::<rt::c_void>();
            return true;
        }
        let wrapper_addr = CppHeapPointerTable::Get(
            IsolateForPointerCompression::GetCppHeapPointerTable(&raw mut isolate),
            handle,
            tag_range,
        );
        if wrapper_addr == kNullAddress {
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
    pub unsafe fn ToAlignedPointer_ExternalPointerTagRange(
        self,
        isolate: IsolateForPointerCompression,
        out_pointer: *mut *mut rt::c_void,
        tag_range: TagRange,
    ) -> bool {
        let mut raw_ptr: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        if !self.ToAlignedPointer(isolate, &raw mut raw_ptr, TagRange::new(kEmbedderDataSlotTag)) {
            *out_pointer = std::ptr::null_mut::<rt::c_void>();
            return false;
        }
        if raw_ptr.is_null() {
            *out_pointer = std::ptr::null_mut::<rt::c_void>();
            return true;
        }
        let wrapper = raw_ptr as *mut EmbedderDataSlotWrapper;
        if tag_range.internal_Contains_T_const_a3e8b((*wrapper).tag()) {
            *out_pointer = (*wrapper).pointer();
            return true;
        }
        *out_pointer = std::ptr::null_mut::<rt::c_void>();
        true
    }

    /// Deprecated, either use ToAlignedPointer with a `tag_range`, or use
    /// `ToGenericAlignedPointer to indicate that the read pointer will not be
    /// dereferenced.
    #[inline(always)]
    pub unsafe fn DeprecatedToAlignedPointer(
        self,
        isolate: IsolateForPointerCompression,
        out_pointer: *mut *mut rt::c_void,
    ) -> bool {
        self.ToAlignedPointer_ExternalPointerTagRange(
            isolate,
            out_pointer,
            TagRange::new_T(kFirstEmbedderDataTag, kLastEmbedderDataTag),
        )
    }

    /// Returns true if the pointer was successfully stored or false if the pointer
    /// was improperly aligned.
    #[inline(always)]
    pub unsafe fn store_aligned_pointer(
        this: *mut Self,
        isolate: *mut Isolate,
        host: Tagged_HeapObject,
        ptr: *mut rt::c_void,
        tag: CppHeapPointerTag,
    ) -> bool {
        let value = ptr as usize;
        let slot = CppHeapPointerSlot::new((*this).base.address().wrapping_add(Self::kCppHeapPointerOffset as usize));
        let mut handle = slot.Relaxed_LoadHandle();
        let table = IsolateForPointerCompression::GetCppHeapPointerTable(
            &mut IsolateForPointerCompression::new_Isolate(isolate),
        );
        if ptr.is_null() {
            if handle != kNullCppHeapPointerHandle {
                CppHeapPointerTable::Set(table, handle, kNullAddress, tag);
            }
        } else {
            if handle == kNullCppHeapPointerHandle {
                let space = IsolateForPointerCompression::GetCppHeapPointerTableSpace(
                    &mut IsolateForPointerCompression::new_Isolate(isolate),
                );
                handle = CppHeapPointerTable::AllocateAndInitializeEntry(table, space, value, tag);
                slot.Release_StoreHandle(handle);
            } else {
                CppHeapPointerTable::Set(table, handle, value, tag);
            }
            WriteBarrier::ForCppHeapPointer(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_4cb01::<Union_JSObject_bc8a>(
                    host,
                    SourceLocation::CurrentIfDebug(),
                ),
                slot,
                ptr,
            );
        }
        CompressedObjectSlot::new((*this).base.address().wrapping_add(Self::kTaggedPayloadOffset as usize))
            .Relaxed_Store(Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base));
        true
    }

    #[inline(always)]
    pub unsafe fn store_aligned_pointer_EmbedderDataArray(
        isolate: *mut Isolate,
        host: DirectHandle<EmbedderDataArray>,
        entry_or_embedder_field_index: i32,
        mut ptr: *mut rt::c_void,
        mut tag: ExternalPointerTag,
    ) -> bool {
        let mut wrapper: *mut EmbedderDataSlotWrapper = std::ptr::null_mut::<EmbedderDataSlotWrapper>();
        if !ptr.is_null() {
            let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
            let alloc_handle =
                CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(v8_isolate));
            wrapper = MakeGarbageCollected_3b84(alloc_handle, &raw mut ptr, &raw mut tag);
        }
        let mut slot =
            Self::new_Tagged_EmbedderDataArray(host.internal_op_deref_const_6bcd5(), entry_or_embedder_field_index);
        Self::store_aligned_pointer(
            &raw mut slot,
            isolate,
            host.internal_op_deref_const_6bcd5().base,
            wrapper as *mut rt::c_void,
            kEmbedderDataSlotTag,
        )
    }

    #[inline(always)]
    pub unsafe fn store_aligned_pointer_JSObject(
        isolate: *mut Isolate,
        host: DirectHandle<JSObject>,
        entry_or_embedder_field_index: i32,
        mut ptr: *mut rt::c_void,
        mut tag: ExternalPointerTag,
    ) -> bool {
        let mut wrapper: *mut EmbedderDataSlotWrapper = std::ptr::null_mut::<EmbedderDataSlotWrapper>();
        if !ptr.is_null() {
            let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
            let alloc_handle =
                CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(v8_isolate));
            wrapper = MakeGarbageCollected_3b84(alloc_handle, &raw mut ptr, &raw mut tag);
        }
        let mut slot = Self::new(host.internal_op_deref_const_6bcd5(), entry_or_embedder_field_index);
        Self::store_aligned_pointer(
            &raw mut slot,
            isolate,
            host.internal_op_deref_const_6bcd5().base,
            wrapper as *mut rt::c_void,
            kEmbedderDataSlotTag,
        )
    }

    #[inline(always)]
    pub unsafe fn store_tagged_without_barrier(this: *mut Self, value: Tagged_Object) {
        CompressedObjectSlot::new((*this).base.address().wrapping_add(Self::kTaggedPayloadOffset as usize))
            .Relaxed_Store(value);
        Self::clear_cpp_heap_pointer_field((*this).base.address());
    }

    #[inline(always)]
    pub unsafe fn store_handle_without_barrier(
        this: *mut Self,
        mut isolate: IsolateForPointerCompression,
        handle: u32,
    ) -> bool {
        let table = IsolateForPointerCompression::GetCppHeapPointerTable(&raw mut isolate);
        let space = IsolateForPointerCompression::GetCppHeapPointerTableSpace(&raw mut isolate);
        let new_handle = CppHeapPointerTable::DuplicateEntry(table, space, handle);
        if new_handle == kNullCppHeapPointerHandle {
            return false;
        }
        let slot = CppHeapPointerSlot::new((*this).base.address().wrapping_add(Self::kCppHeapPointerOffset as usize));
        slot.Release_StoreHandle(new_handle);
        CompressedObjectSlot::new((*this).base.address().wrapping_add(Self::kTaggedPayloadOffset as usize))
            .Relaxed_Store(Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base));
        true
    }

    /// IMPORTANT: load_raw and store_raw are strictly intended for temporary
    /// in-place save-and-restore of an object's embedder slots during snapshot
    /// serialization (see ContextSerializer::SerializeObjectWithEmbedderFields).
    /// They must NEVER be used to copy or duplicate embedder slot contents across
    /// different objects or slots, as doing so would duplicate raw
    /// CppHeapPointerHandles without updating the CppHeapPointerTable.
    #[inline(always)]
    pub unsafe fn load_raw(
        self,
        isolate: IsolateForPointerCompression,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> usize {
        // We don't care about atomicity of access here because embedder slots
        // are accessed this way only by serializer from the main thread when
        // GC is not active (concurrent marker may still look at the tagged part
        // of the embedder slot but read-only access is ok).

        // TODO(ishell, v8:8875): When pointer compression is enabled 8-byte size
        // fields (external pointers, doubles and BigInt data) are only kTaggedSize
        // aligned so we have to use unaligned pointer friendly way of accessing them
        // in order to avoid undefined behavior in C++ code.
        base_ReadUnalignedValue_usize_28_77a81::<usize>(self.base.address())
    }

    /// IMPORTANT: load_raw and store_raw are strictly intended for temporary
    /// in-place save-and-restore of an object's embedder slots during snapshot
    /// serialization (see ContextSerializer::SerializeObjectWithEmbedderFields).
    /// They must NEVER be used to copy or duplicate embedder slot contents across
    /// different objects or slots, as doing so would duplicate raw
    /// CppHeapPointerHandles without updating the CppHeapPointerTable.
    #[inline(always)]
    pub unsafe fn store_raw(
        this: *mut Self,
        isolate: IsolateForPointerCompression,
        value: usize,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        const { assert!(kSmiShiftSize == 0) };
        const { assert!(kTaggedSize == kInt32Size) };
        // We have to do two 32-bit stores here because
        // 1) tagged part modifications must be atomic to be properly synchronized
        //    with the concurrent marker.
        // 2) atomicity of full pointer store is not guaranteed for embedder slots
        //    since the address of the slot may not be kSystemPointerSize aligned
        //    (only kTaggedSize alignment is guaranteed).
        // TODO(ishell, v8:8875): revisit this once the allocation alignment
        // inconsistency is fixed.
        let lo = value as i32 as usize;
        CompressedObjectSlot::new((*this).base.address().wrapping_add(Self::kTaggedPayloadOffset as usize))
            .Relaxed_Store(Tagged_Object::new_TaggedImpl_1_usize(Tagged_Smi::new_usize(lo).base));
        let hi = (value >> 32) as u32;
        // The raw part of the payload does not contain a valid tagged value, so we
        // need to use a raw store operation for it here.
        AsAtomicImpl::<i32>::Relaxed_Store_i32(
            (*this).base.address().wrapping_add(Self::kCppHeapPointerOffset as usize) as *mut i32,
            hi as i32,
        );
    }

    #[inline(always)]
    pub unsafe fn MustClearDuringSerialization(
        this: *mut Self,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        // Serialization must avoid writing external pointer handles.  If we were to
        // accidentally write an external pointer handle, that ends up deserializing
        // as a dangling pointer.  For consistency it would be nice to avoid writing
        // external pointers also in the wide-pointer case, but as we can't
        // distinguish between Smi values and pointers we just leave them be.

        let location = (*this).base.address().wrapping_add(Self::kCppHeapPointerOffset as usize) as *mut u32;
        AsAtomicImpl::<i32>::Relaxed_Load_u32(location) != kNullCppHeapPointerHandle
    }
}

/// A wrapper CppGC object referenced by the CppHeapPointerTable for entries in
/// EmbedderDataSlot that store arbitrary C++ pointers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderDataSlotWrapper {
    pub pointer_: *mut rt::c_void,
    pub tag_: ExternalPointerTag,
}

impl EmbedderDataSlotWrapper {
    #[inline]
    pub unsafe fn new(pointer: *mut rt::c_void, tag: ExternalPointerTag) -> Self {
        Self { pointer_: pointer, tag_: tag }
    }

    #[inline]
    pub unsafe fn pointer(self) -> *mut rt::c_void { self.pointer_ }

    #[inline]
    pub unsafe fn tag(self) -> ExternalPointerTag { self.tag_ }
}

/// An EmbedderDataSlot instance describes a kEmbedderDataSlotSize field ("slot")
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
    pub base: SlotBase<EmbedderDataSlot, usize>,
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
    /// kTaggedPayloadOffset                kCppHeapPointerOffset
    pub const kTaggedPayloadOffset: i32 = 0;

    pub const kCppHeapPointerOffset: i32 = kTaggedSize;
}
