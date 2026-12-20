// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/heap-object-field-inl.h

use crate::include::v8_internal::{ExternalPointerTag, TagRange, kNullExternalPointerHandle};
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::common::globals::PtrComprCageBase;
use crate::src::common::ptr_compr::ExternalCodeCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, TrustedPointerSlot};
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::sandbox::bounded_size::{ReadBoundedSizeField, WriteBoundedSizeField};
use crate::src::sandbox::cppheap_pointer::{
    ReadCppHeapPointerField, ReadCppHeapPointerField_28672_28672, WriteLazilyInitializedCppHeapPointerField,
};
use crate::src::sandbox::external_pointer::{
    InitExternalPointerField, WriteExternalPointerField,
    internal_ReadExternalPointerField_usize_IsolateForSandbox_209_9c1b7,
    internal_ReadExternalPointerField_usize_IsolateForSandbox_209_c5885,
};
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::sandboxed_pointer::{ReadSandboxedPointerField, WriteSandboxedPointerField};

impl HeapObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    ///
    /// SandboxedPointer_t field accessors.
    ///
    #[inline]
    pub unsafe fn ReadSandboxedPointerField(this: *const Self, offset: usize, cage_base: PtrComprCageBase) -> usize {
        ReadSandboxedPointerField(Self::field_address(this, offset), cage_base)
    }

    #[inline]
    pub unsafe fn WriteSandboxedPointerField(this: *mut Self, offset: usize, isolate: *mut Isolate, value: usize) {
        WriteSandboxedPointerField(
            Self::field_address(this, offset),
            PtrComprCageBase::new_Isolate_ptr(isolate),
            value,
        );
    }

    ///
    /// BoundedSize field accessors.
    ///
    #[inline]
    pub unsafe fn ReadBoundedSizeField(this: *const Self, offset: usize) -> usize {
        ReadBoundedSizeField(Self::field_address(this, offset))
    }

    #[inline]
    pub unsafe fn WriteBoundedSizeField(this: *mut Self, offset: usize, value: usize) {
        WriteBoundedSizeField(Self::field_address(this, offset), value);
    }

    ///
    /// ExternalPointer_t field accessors.
    ///
    #[inline]
    pub unsafe fn InitExternalPointerField<const TAG: u16>(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
        mode: WriteBarrierMode,
    ) {
        let handle =
            InitExternalPointerField::<TAG>(Self::address(this), Self::field_address(this, offset), isolate, value);
        WriteBarrier::ForExternalPointer_IsolateForSandbox(
            isolate,
            Tagged_HeapObject::new_HeapObject_ptr(this),
            Self::RawExternalPointerField(
                Tagged_HeapObject::new_HeapObject_ptr(this).op_arrow(),
                offset as i32,
                TagRange::new(TAG),
            ),
            handle,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd<const N: u16>(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        internal_ReadExternalPointerField_usize_IsolateForSandbox_209_9c1b7::<N>(
            Self::field_address(this, offset),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_3847b<const N: u16>(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        internal_ReadExternalPointerField_usize_IsolateForSandbox_209_c5885::<N>(
            Self::field_address(this, offset),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn WriteExternalPointerField<const TAG: u16>(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        WriteExternalPointerField::<TAG>(Self::field_address(this, offset), isolate, value);
    }

    /// Writes and possibly initializes a lazily-initialized external pointer
    /// field. When the sandbox is enabled, a lazily initialized external pointer
    /// field initially contains the kNullExternalPointerHandle and will only be
    /// properly initialized (i.e. allocate an entry in the external pointer table)
    /// once a value is written into it for the first time. If the sandbox is
    /// disabled, this is equivalent to WriteExternalPointerField.
    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField<const TAG: u16>(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField_ExternalPointerTag(this, offset, isolate, value, TAG);
    }

    /// Similar to `ReadExternalPointerField()` but uses the CppHeapPointerTable.
    #[inline]
    pub unsafe fn ReadCppHeapPointerField_28672_28672(
        this: *const Self,
        offset: usize,
        isolate: IsolateForPointerCompression,
    ) -> usize {
        ReadCppHeapPointerField_28672_28672(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadCppHeapPointerField(
        this: *const Self,
        offset: usize,
        isolate: IsolateForPointerCompression,
        tag_range: TagRange,
    ) -> usize {
        ReadCppHeapPointerField(Self::field_address(this, offset), isolate, tag_range)
    }

    /// Set up a lazily-initialized external pointer field. If the sandbox is
    /// enabled, this will set the field to the kNullExternalPointerHandle. It will
    /// *not* allocate an entry in the external pointer table. That will only
    /// happen on the first call to WriteLazilyInitializedExternalPointerField. If
    /// the sandbox is disabled, this is equivalent to InitExternalPointerField
    /// with a nullptr value.
    #[inline]
    pub unsafe fn SetupLazilyInitializedExternalPointerField(this: *mut Self, offset: usize) {
        let location = Self::field_address(this, offset) as *mut u32;
        AsAtomicImpl::<i32>::Release_Store_u32(location, kNullExternalPointerHandle);
    }

    /// Returns true if the lazily-initializer external pointer field still
    /// contains the initial value. If the sandbox is enabled, returns true if
    /// the field is not equal to kNullExternalPointerHandle (this check will
    /// *not* try to read the actual value from the table). If the sandbox
    /// is disabled, returns true if the field is not equal to kNullAddress.
    #[inline]
    pub unsafe fn IsLazilyInitializedExternalPointerFieldInitialized(this: *const Self, offset: usize) -> bool {
        let location = Self::field_address(this, offset) as *mut u32;
        let handle = AsAtomicImpl::<i32>::Relaxed_Load_u32(location);
        handle != kNullExternalPointerHandle
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_ExternalPointerTag(
        this: *mut Self,
        offset: usize,
        mut isolate: IsolateForSandbox,
        value: usize,
        tag: ExternalPointerTag,
    ) {
        let table = IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, TagRange::new(tag));
        let location = Self::field_address(this, offset) as *mut u32;
        let mut handle = AsAtomicImpl::<i32>::Relaxed_Load_u32(location);
        if handle == kNullExternalPointerHandle {
            // Field has not been initialized yet.
            handle = ExternalPointerTable::AllocateAndInitializeEntry(
                table,
                IsolateForSandbox::GetExternalPointerTableSpaceFor(
                    &raw mut isolate,
                    TagRange::new(tag),
                    Self::address(this),
                ),
                value,
                tag,
            );
            AsAtomicImpl::<i32>::Release_Store_u32(location, handle);
            // In this case, we're adding a reference from an existing object to a new
            // table entry, so we always require a write barrier.
            WriteBarrier::ForExternalPointer_IsolateForSandbox(
                isolate,
                Tagged_HeapObject::new_HeapObject_ptr(this),
                Self::RawExternalPointerField(
                    Tagged_HeapObject::new_HeapObject_ptr(this).op_arrow(),
                    offset as i32,
                    TagRange::new(tag),
                ),
                handle,
                UPDATE_WRITE_BARRIER,
            );
        } else {
            ExternalPointerTable::Set(table, handle, value, tag);
        }
    }

    #[inline]
    pub unsafe fn SetupLazilyInitializedCppHeapPointerField(this: *mut Self, offset: usize) {
        CppHeapPointerSlot::new(Self::field_address(this, offset)).init();
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedCppHeapPointerField(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForPointerCompression,
        value: usize,
        tag: CppHeapPointerTag,
    ) {
        WriteLazilyInitializedCppHeapPointerField(Self::field_address(this, offset), isolate, value, tag);
    }

    /// Returns the field at offset in obj, as a read/write Object reference.
    /// Does no checking, and is safe to use during GC, while maps are invalid.
    /// Does not invoke write barrier, so should only be assigned to
    /// during marking GC.
    #[inline]
    pub unsafe fn RawField(this: *const Self, byte_offset: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new(Self::field_address(this, byte_offset as usize))
    }

    #[inline]
    pub unsafe fn RawMaybeWeakField(this: *const Self, byte_offset: i32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new(Self::field_address(this, byte_offset as usize))
    }

    #[inline]
    pub unsafe fn RawInstructionStreamField(
        this: *const Self,
        byte_offset: i32,
    ) -> OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme> {
        OffHeapCompressedObjectSlot::<ExternalCodeCompressionScheme>::new(Self::field_address(
            this,
            byte_offset as usize,
        ))
    }

    #[inline]
    pub unsafe fn RawExternalPointerField(
        this: *const Self,
        byte_offset: i32,
        tag_range: TagRange,
    ) -> ExternalPointerSlot {
        ExternalPointerSlot::new_ExternalPointerTagRange(Self::field_address(this, byte_offset as usize), tag_range)
    }

    #[inline]
    pub unsafe fn RawCppHeapPointerField(this: *const Self, byte_offset: i32) -> CppHeapPointerSlot {
        CppHeapPointerSlot::new(Self::field_address(this, byte_offset as usize))
    }

    #[inline]
    pub unsafe fn RawTrustedPointerField(
        this: *const Self,
        byte_offset: i32,
        tag_range: TagRange,
    ) -> TrustedPointerSlot {
        TrustedPointerSlot::new_usize(Self::field_address(this, byte_offset as usize), tag_range)
    }
}
