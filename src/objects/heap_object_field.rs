// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/heap-object-field-inl.h

use crate::include::v8_internal::{ExternalPointerTag, kNullExternalPointerHandle};
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::common::globals::PtrComprCageBase;
use crate::src::copies::include::v8_internal::{CppHeapPointerTagRange, ExternalPointerTagRange, TrustedPointerTagRange};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, TrustedPointerSlot};
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::sandbox::bounded_size::{ReadBoundedSizeField, WriteBoundedSizeField};
use crate::src::sandbox::cppheap_pointer::{
    ReadCppHeapPointerField, ReadCppHeapPointerField_28672_28672, WriteLazilyInitializedCppHeapPointerField,
};
use crate::src::sandbox::external_pointer::{
    InitExternalPointerField_59, InitExternalPointerField_60, InitExternalPointerField_96, InitExternalPointerField_97,
    ReadExternalPointerField_59_59, ReadExternalPointerField_60_60, ReadExternalPointerField_61_61,
    ReadExternalPointerField_62_62, ReadExternalPointerField_63_63, ReadExternalPointerField_64_64,
    ReadExternalPointerField_65_65, ReadExternalPointerField_66_66, ReadExternalPointerField_67_67,
    ReadExternalPointerField_68_68, ReadExternalPointerField_69_69, ReadExternalPointerField_70_70,
    ReadExternalPointerField_71_71, ReadExternalPointerField_72_72, ReadExternalPointerField_73_73,
    ReadExternalPointerField_74_74, ReadExternalPointerField_75_75, ReadExternalPointerField_76_76,
    ReadExternalPointerField_97_97, WriteExternalPointerField_59, WriteExternalPointerField_60,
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
    pub unsafe fn InitExternalPointerField_59(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
        mode: WriteBarrierMode,
    ) {
        let handle =
            InitExternalPointerField_59(Self::address(this), Self::field_address(this, offset), isolate, value);
        WriteBarrier::ForExternalPointer_IsolateForSandbox(
            isolate,
            Tagged_HeapObject::new_HeapObject_ptr(this),
            Self::RawExternalPointerField(
                Tagged_HeapObject::new_HeapObject_ptr(this).op_arrow(),
                offset as i32,
                ExternalPointerTagRange::new(59),
            ),
            handle,
            mode,
        );
    }

    #[inline]
    pub unsafe fn InitExternalPointerField_60(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
        mode: WriteBarrierMode,
    ) {
        let handle =
            InitExternalPointerField_60(Self::address(this), Self::field_address(this, offset), isolate, value);
        WriteBarrier::ForExternalPointer_IsolateForSandbox(
            isolate,
            Tagged_HeapObject::new_HeapObject_ptr(this),
            Self::RawExternalPointerField(
                Tagged_HeapObject::new_HeapObject_ptr(this).op_arrow(),
                offset as i32,
                ExternalPointerTagRange::new(60),
            ),
            handle,
            mode,
        );
    }

    #[inline]
    pub unsafe fn InitExternalPointerField_97(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
        mode: WriteBarrierMode,
    ) {
        let handle =
            InitExternalPointerField_97(Self::address(this), Self::field_address(this, offset), isolate, value);
        WriteBarrier::ForExternalPointer_IsolateForSandbox(
            isolate,
            Tagged_HeapObject::new_HeapObject_ptr(this),
            Self::RawExternalPointerField(
                Tagged_HeapObject::new_HeapObject_ptr(this).op_arrow(),
                offset as i32,
                ExternalPointerTagRange::new(97),
            ),
            handle,
            mode,
        );
    }

    #[inline]
    pub unsafe fn InitExternalPointerField_96(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
        mode: WriteBarrierMode,
    ) {
        let handle =
            InitExternalPointerField_96(Self::address(this), Self::field_address(this, offset), isolate, value);
        WriteBarrier::ForExternalPointer_IsolateForSandbox(
            isolate,
            Tagged_HeapObject::new_HeapObject_ptr(this),
            Self::RawExternalPointerField(
                Tagged_HeapObject::new_HeapObject_ptr(this).op_arrow(),
                offset as i32,
                ExternalPointerTagRange::new(96),
            ),
            handle,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_59_59(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_59_59(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_60_60(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_60_60(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_61_61(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_61_61(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_62_62(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_62_62(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_63_63(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_63_63(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_64_64(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_64_64(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_65_65(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_65_65(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_66_66(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_66_66(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_67_67(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_67_67(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_68_68(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_68_68(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_69_69(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_69_69(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_70_70(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_70_70(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_71_71(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_71_71(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_72_72(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_72_72(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_73_73(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_73_73(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_74_74(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_74_74(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_75_75(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_75_75(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_76_76(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_76_76(Self::field_address(this, offset), isolate)
    }

    #[inline]
    pub unsafe fn ReadExternalPointerField_97_97(
        this: *const Self,
        offset: usize,
        isolate: IsolateForSandbox,
    ) -> usize {
        ReadExternalPointerField_97_97(Self::field_address(this, offset), isolate)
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
        tag_range: CppHeapPointerTagRange,
    ) -> usize {
        ReadCppHeapPointerField(Self::field_address(this, offset), isolate, tag_range)
    }

    #[inline]
    pub unsafe fn WriteExternalPointerField_59(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        WriteExternalPointerField_59(Self::field_address(this, offset), isolate, value);
    }

    #[inline]
    pub unsafe fn WriteExternalPointerField_60(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        WriteExternalPointerField_60(Self::field_address(this, offset), isolate, value);
    }

    #[inline]
    pub unsafe fn SetupLazilyInitializedExternalPointerField(this: *mut Self, offset: usize) {
        let location = Self::field_address(this, offset) as *mut u32;
        AsAtomic32::Release_Store_u32(location, kNullExternalPointerHandle);
    }

    #[inline]
    pub unsafe fn IsLazilyInitializedExternalPointerFieldInitialized(this: *const Self, offset: usize) -> bool {
        let location = Self::field_address(this, offset) as *mut u32;
        let handle = AsAtomic32::Relaxed_Load_u32(location);
        handle != kNullExternalPointerHandle
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_72(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 72);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_73(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 73);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_71(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 71);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_74(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 74);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_69(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 69);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_75(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 75);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_76(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 76);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_68(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 68);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_70(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 70);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_65(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 65);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_66(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 66);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_64(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 64);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_67(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 67);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_62(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 62);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_63(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 63);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField_61(
        this: *mut Self,
        offset: usize,
        isolate: IsolateForSandbox,
        value: usize,
    ) {
        Self::WriteLazilyInitializedExternalPointerField(this, offset, isolate, value, 61);
    }

    #[inline]
    pub unsafe fn WriteLazilyInitializedExternalPointerField(
        this: *mut Self,
        offset: usize,
        mut isolate: IsolateForSandbox,
        value: usize,
        tag: ExternalPointerTag,
    ) {
        let table: *mut ExternalPointerTable =
            IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(tag));
        let location = Self::field_address(this, offset) as *mut u32;
        let mut handle = AsAtomic32::Relaxed_Load_u32(location);
        if handle == kNullExternalPointerHandle {
            // Field has not been initialized yet.
            handle = ExternalPointerTable::AllocateAndInitializeEntry(
                table,
                IsolateForSandbox::GetExternalPointerTableSpaceFor(
                    &raw mut isolate,
                    ExternalPointerTagRange::new(tag),
                    Self::address(this),
                ),
                value,
                tag,
            );
            AsAtomic32::Release_Store_u32(location, handle);
            WriteBarrier::ForExternalPointer_IsolateForSandbox(
                isolate,
                Tagged_HeapObject::new_HeapObject_ptr(this),
                Self::RawExternalPointerField(
                    Tagged_HeapObject::new_HeapObject_ptr(this).op_arrow(),
                    offset as i32,
                    ExternalPointerTagRange::new(tag),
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
    pub unsafe fn RawInstructionStreamField(this: *const Self, byte_offset: i32) -> InstructionStreamSlot {
        InstructionStreamSlot::new(Self::field_address(this, byte_offset as usize))
    }

    #[inline]
    pub unsafe fn RawExternalPointerField(
        this: *const Self,
        byte_offset: i32,
        tag_range: ExternalPointerTagRange,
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
        tag_range: TrustedPointerTagRange,
    ) -> TrustedPointerSlot {
        TrustedPointerSlot::new(Self::field_address(this, byte_offset as usize), tag_range)
    }
}
