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

    #[inline]
    pub unsafe fn ReadBoundedSizeField(this: *const Self, offset: usize) -> usize {
        ReadBoundedSizeField(Self::field_address(this, offset))
    }

    #[inline]
    pub unsafe fn WriteBoundedSizeField(this: *mut Self, offset: usize, value: usize) {
        WriteBoundedSizeField(Self::field_address(this, offset), value);
    }

    #[inline]
    pub unsafe fn InitExternalPointerField<const tag: u16>(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
        mode: WriteBarrierMode,
    ) {
        let handle =
            InitExternalPointerField::<tag>(Self::address(this), Self::field_address(this, offset), isolate, value);
        WriteBarrier::ForExternalPointer_IsolateForSandbox(
            isolate,
            Tagged_HeapObject::new_HeapObject_ptr(this),
            Self::RawExternalPointerField(
                Tagged_HeapObject::new_HeapObject_ptr(this).op_arrow(),
                offset as i32,
                TagRange::new(tag),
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
    pub unsafe fn WriteExternalPointerField<const tag: u16>(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        WriteExternalPointerField::<tag>(Self::field_address(this, offset), isolate, value);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField<const tag: u16>(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField_ExternalPointerTag(this, offset, isolate, value, tag);
    }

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

    #[inline]
    pub unsafe fn SetupLazilyInitializedExternalPointerField(this: *mut Self, offset: usize) {
        let location = Self::field_address(this, offset) as *mut u32;
        AsAtomicImpl::<i32>::Release_Store_u32(location, kNullExternalPointerHandle);
    }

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
