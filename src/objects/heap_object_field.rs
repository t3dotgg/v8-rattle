// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/heap-object-field-inl.h

use crate::include::v8_internal::{CppHeapPointerTagRange, ExternalPointerTag, NULL_EXTERNAL_POINTER_HANDLE};
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::common::globals::PtrComprCageBase;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, TrustedPointerSlot};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::sandbox::bounded_size::{read_bounded_size_field, write_bounded_size_field};
use crate::src::sandbox::cppheap_pointer::{
    read_cpp_heap_pointer_field, read_cpp_heap_pointer_field_with_tag_range,
    write_lazily_initialized_cpp_heap_pointer_field,
};
use crate::src::sandbox::external_pointer::{
    init_external_pointer_field, read_external_pointer_field, read_external_pointer_field_2,
    write_external_pointer_field,
};
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::sandboxed_pointer::{read_sandboxed_pointer_field, write_sandboxed_pointer_field};
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::EXTERNAL_POINTER_NULL_TAG};

impl HeapObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    ///
    /// SandboxedPointer_t field accessors.
    #[inline]
    pub unsafe fn read_sandboxed_pointer_field(this: *const Self, offset: usize, cage_base: PtrComprCageBase) -> usize {
        read_sandboxed_pointer_field(Self::field_address(this, offset), cage_base)
    }

    #[inline]
    pub unsafe fn write_sandboxed_pointer_field(this: *mut Self, offset: usize, isolate: *mut Isolate, value: usize) {
        write_sandboxed_pointer_field(
            Self::field_address(this, offset),
            PtrComprCageBase::from_isolate(isolate),
            value,
        );
    }

    ///
    /// BoundedSize field accessors.
    #[inline]
    pub unsafe fn read_bounded_size_field(this: *const Self, offset: usize) -> usize {
        read_bounded_size_field(Self::field_address(this, offset))
    }

    #[inline]
    pub unsafe fn write_bounded_size_field(this: *mut Self, offset: usize, value: usize) {
        write_bounded_size_field(Self::field_address(this, offset), value);
    }

    ///
    /// ExternalPointer_t field accessors.
    #[inline]
    pub unsafe fn init_external_pointer_field<const TAG: u16>(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
        mode: WriteBarrierMode,
    ) {
        let handle =
            init_external_pointer_field::<TAG>(Self::address(this), Self::field_address(this, offset), isolate, value);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_external_pointer(
            isolate,
            TaggedHeapObject::from_heap_object(this),
            Self::raw_external_pointer_field(
                TaggedHeapObject::from_heap_object(this).arrow(),
                offset as i32,
                CppHeapPointerTagRange::new(TAG),
            ),
            handle,
            mode,
        );
    }

    #[inline]
    pub unsafe fn read_external_pointer_field<const N: u16>(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        read_external_pointer_field::<N>(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn read_external_pointer_field_2<const N: u16>(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        read_external_pointer_field_2::<N>(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn write_external_pointer_field<const TAG: u16>(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        write_external_pointer_field::<TAG>(Self::field_address(this, offset), isolate, value);
    }

    /// Writes and possibly initializes a lazily-initialized external pointer
    /// field. When the sandbox is enabled, a lazily initialized external pointer
    /// field initially contains the NULL_EXTERNAL_POINTER_HANDLE and will only be
    /// properly initialized (i.e. allocate an entry in the external pointer table)
    /// once a value is written into it for the first time. If the sandbox is
    /// disabled, this is equivalent to write_external_pointer_field.
    #[inline]
    pub unsafe fn write_lazily_initialized_external_pointer_field<const TAG: u16>(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::write_lazily_initialized_external_pointer_field_with_tag(this, offset, isolate, value, TAG);
    }

    /// Similar to `read_external_pointer_field()` but uses the CppHeapPointerTable.
    #[inline]
    pub unsafe fn read_cpp_heap_pointer_field(
        this: *const Self,
        offset: usize,
        isolate: IsolateForPointerCompression,
    ) -> usize {
        read_cpp_heap_pointer_field(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn read_cpp_heap_pointer_field_with_tag_range(
        this: *const Self,
        offset: usize,
        isolate: IsolateForPointerCompression,
        tag_range: CppHeapPointerTagRange,
    ) -> usize {
        read_cpp_heap_pointer_field_with_tag_range(Self::field_address(this, offset), isolate, tag_range)
    }

    /// Set up a lazily-initialized external pointer field. If the sandbox is
    /// enabled, this will set the field to the NULL_EXTERNAL_POINTER_HANDLE. It will
    /// *not* allocate an entry in the external pointer table. That will only
    /// happen on the first call to write_lazily_initialized_external_pointer_field. If
    /// the sandbox is disabled, this is equivalent to init_external_pointer_field
    /// with a nullptr value.
    #[inline]
    pub unsafe fn setup_lazily_initialized_external_pointer_field(this: *mut Self, offset: usize) {
        let location = Self::field_address(this, offset) as *mut u32;
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(location, NULL_EXTERNAL_POINTER_HANDLE);
    }

    /// Returns true if the lazily-initializer external pointer field still
    /// contains the initial value. If the sandbox is enabled, returns true if
    /// the field is not equal to NULL_EXTERNAL_POINTER_HANDLE (this check will
    /// *not* try to read the actual value from the table). If the sandbox
    /// is disabled, returns true if the field is not equal to NULL_ADDRESS.
    #[inline]
    pub unsafe fn is_lazily_initialized_external_pointer_field_initialized(this: *const Self, offset: usize) -> bool {
        let location = Self::field_address(this, offset) as *mut u32;
        let handle = AsAtomic32::relaxed_load_u32(location);
        handle != NULL_EXTERNAL_POINTER_HANDLE
    }

    #[inline]
    pub unsafe fn write_lazily_initialized_external_pointer_field_with_tag(
        this: *mut Self,
        offset: usize,
        mut isolate: IsolateForSandbox,
        value: usize,
        tag: ExternalPointerTag,
    ) {
        rt::dcheck!(tag != EXTERNAL_POINTER_NULL_TAG);
        let table =
            IsolateForSandbox::get_external_pointer_table_for(&raw mut isolate, CppHeapPointerTagRange::new(tag));
        let location = Self::field_address(this, offset) as *mut u32;
        let mut handle = AsAtomic32::relaxed_load_u32(location);
        if handle == NULL_EXTERNAL_POINTER_HANDLE {
            // Field has not been initialized yet.
            handle = ExternalPointerTable::allocate_and_initialize_entry(
                table,
                IsolateForSandbox::get_external_pointer_table_space_for(
                    &raw mut isolate,
                    CppHeapPointerTagRange::new(tag),
                    Self::address(this),
                ),
                value,
                tag,
            );
            AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(location, handle);
            // In this case, we're adding a reference from an existing object to a new
            // table entry, so we always require a write barrier.
            // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
            WriteBarrier::for_external_pointer(
                isolate,
                TaggedHeapObject::from_heap_object(this),
                Self::raw_external_pointer_field(
                    TaggedHeapObject::from_heap_object(this).arrow(),
                    offset as i32,
                    CppHeapPointerTagRange::new(tag),
                ),
                handle,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            ExternalPointerTable::set(table, handle, value, tag);
        }
    }

    #[inline]
    pub unsafe fn setup_lazily_initialized_cpp_heap_pointer_field(this: *mut Self, offset: usize) {
        CppHeapPointerSlot::new(Self::field_address(this, offset)).init();
    }

    #[inline]
    pub unsafe fn write_lazily_initialized_cpp_heap_pointer_field(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForPointerCompression,
        value: usize,
        tag: CppHeapPointerTag,
    ) {
        write_lazily_initialized_cpp_heap_pointer_field(Self::field_address(this, offset), isolate, value, tag);
    }

    /// Returns the field at offset in obj, as a read/write Object reference.
    /// Does no checking, and is safe to use during GC, while maps are invalid.
    /// Does not invoke write barrier, so should only be assigned to
    /// during marking GC.
    #[inline]
    pub unsafe fn raw_field(this: *const Self, byte_offset: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new(Self::field_address(this, byte_offset as usize))
    }

    #[inline]
    pub unsafe fn raw_maybe_weak_field(this: *const Self, byte_offset: i32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new(Self::field_address(this, byte_offset as usize))
    }

    #[inline]
    pub unsafe fn raw_instruction_stream_field(this: *const Self, byte_offset: i32) -> InstructionStreamSlot {
        InstructionStreamSlot::new(Self::field_address(this, byte_offset as usize))
    }

    #[inline]
    pub unsafe fn raw_external_pointer_field(
        this: *const Self,
        byte_offset: i32,
        tag_range: CppHeapPointerTagRange,
    ) -> ExternalPointerSlot {
        ExternalPointerSlot::with_ptr_external_pointer_tag_range(
            Self::field_address(this, byte_offset as usize),
            tag_range,
        )
    }

    #[inline]
    pub unsafe fn raw_cpp_heap_pointer_field(this: *const Self, byte_offset: i32) -> CppHeapPointerSlot {
        CppHeapPointerSlot::new(Self::field_address(this, byte_offset as usize))
    }

    #[inline]
    pub unsafe fn raw_trusted_pointer_field(
        this: *const Self,
        byte_offset: i32,
        tag_range: CppHeapPointerTagRange,
    ) -> TrustedPointerSlot {
        TrustedPointerSlot::with_ptr(Self::field_address(this, byte_offset as usize), tag_range)
    }
}
