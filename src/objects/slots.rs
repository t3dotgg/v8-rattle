// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/slots-inl.h, src/objects/slots.h

use crate::include::v8_internal::{
    ExternalPointerTag, kNullAddress, kNullCppHeapPointerHandle, kNullExternalPointerHandle, kNullTrustedPointerHandle,
};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicWord};
use crate::src::base::memory::{
    ReadUnalignedValue_f32, ReadUnalignedValue_f64, ReadUnalignedValue_i16, ReadUnalignedValue_i32,
    ReadUnalignedValue_i8, ReadUnalignedValue_isize, ReadUnalignedValue_u16, ReadUnalignedValue_u32,
    ReadUnalignedValue_u8, ReadUnalignedValue_usize, WriteUnalignedValue_f32, WriteUnalignedValue_f64,
    WriteUnalignedValue_i16, WriteUnalignedValue_i32, WriteUnalignedValue_i8, WriteUnalignedValue_isize,
    WriteUnalignedValue_u16, WriteUnalignedValue_u32, WriteUnalignedValue_u8, WriteUnalignedValue_usize,
};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{PtrComprCageBase, kRelaxedStore};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::include::v8_internal::{ExternalPointerTagRange, TrustedPointerTagRange};
use crate::src::copies::lib::__algorithm::fill_n::{fill_n_u32_ptr_usize_u32, fill_n_usize_ptr_usize_usize};
use crate::src::objects::casting::{Cast_925b, Cast_HeapObject_Object_Tagged};
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapObjectSlot, ProtectedMaybeObjectSlot, ProtectedPointerSlot,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_ExposedTrustedObject, Tagged_HeapObject, Tagged_HeapObjectReference, Tagged_MaybeObject, Tagged_Object,
};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::external_pointer::{
    ExternalPointerMember_18_57, ExternalPointerMember_1_1, ExternalPointerMember_58_58, ExternalPointerMember_77_95,
};
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::{
    CodePointerMember, TrustedPointerMember_BytecodeArray_12_12, TrustedPointerMember_RegExpData_7_7,
    TrustedPointerMember_WasmDispatchTable_5_5, TrustedPointerMember_WasmInternalFunction_3_3,
    TrustedPointerMember_WasmSuspenderObject_6_6, TrustedPointerMember_WasmTrustedInstanceData_4_4,
};
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::sandbox::trusted_pointer_tag::{
    kBytecodeArrayTrustedPointerTag, kRegExpDataTrustedPointerTag, kWasmDispatchTableTrustedPointerTag,
    kWasmSuspenderTrustedPointerTag, kWasmTrustedInstanceDataTrustedPointerTag,
};
use crate::src::utils::memcopy::Relaxed_Memset_u32;
use std::mem::offset_of;

impl FullObjectSlot {
    #[inline]
    pub unsafe fn new_TaggedImpl_1_usize_ptr(object: *mut TaggedImpl_1_usize) -> Self {
        Self { base: SlotBase_FullObjectSlot_usize_8::new(&raw mut (*object).ptr_ as usize) }
    }

    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_Object { Tagged_Object::new_usize(*self.base.location()) }

    #[inline]
    pub unsafe fn load(self) -> Tagged_Object { self.op_deref() }

    #[inline]
    pub unsafe fn load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_Object { self.load() }

    #[inline]
    pub unsafe fn store(self, value: Tagged_Object) { *self.base.location() = value.base.ptr(); }

    #[inline]
    pub unsafe fn Relaxed_Load(self) -> Tagged_Object {
        Tagged_Object::new_usize(AsAtomicWord::Relaxed_Load_usize(self.base.location()))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        self.Relaxed_Load()
    }

    #[inline]
    pub unsafe fn Relaxed_Load_Raw(self) -> usize { AsAtomicWord::Relaxed_Load_usize(self.base.location()) }

    // static
    #[inline]
    pub unsafe fn RawToTagged(cage_base: PtrComprCageBase, raw: usize) -> Tagged_Object {
        Tagged_Object::new_usize(raw)
    }

    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_Object) {
        AsAtomicWord::Relaxed_Store_usize(self.base.location(), value.base.ptr());
    }

    #[inline]
    pub unsafe fn Relaxed_CompareAndSwap(self, old: Tagged_Object, target: Tagged_Object) -> Tagged_Object {
        let result =
            AsAtomicWord::Relaxed_CompareAndSwap_usize(self.base.location(), old.base.ptr(), target.base.ptr());
        Tagged_Object::new_usize(result)
    }
}

impl FullMaybeObjectSlot {
    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_MaybeObject { Tagged_MaybeObject::new_usize(*self.base.location()) }

    #[inline]
    pub unsafe fn store(self, value: Tagged_MaybeObject) { *self.base.location() = value.base.ptr(); }

    #[inline]
    pub unsafe fn Relaxed_Load(self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::new_usize(AsAtomicWord::Relaxed_Load_usize(self.base.location()))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_MaybeObject {
        self.Relaxed_Load()
    }

    #[inline]
    pub unsafe fn Relaxed_Load_Raw(self) -> usize { AsAtomicWord::Relaxed_Load_usize(self.base.location()) }

    // static
    #[inline]
    pub unsafe fn RawToTagged(cage_base: PtrComprCageBase, raw: usize) -> Tagged_Object {
        Tagged_Object::new_usize(raw)
    }

    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_MaybeObject) {
        AsAtomicWord::Relaxed_Store_usize(self.base.location(), value.base.ptr());
    }
}

impl FullHeapObjectSlot {
    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_HeapObjectReference {
        Cast_925b(Tagged_MaybeObject::new_usize(*self.base.location()), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn store(self, value: Tagged_HeapObjectReference) { *self.base.location() = value.base.ptr(); }

    #[inline]
    pub unsafe fn ToHeapObject(self) -> Tagged_HeapObject {
        let value = *self.base.location();
        Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(value), SourceLocation::CurrentIfDebug())
    }
}

impl ExternalPointerSlot {
    #[inline]
    pub unsafe fn init_lazily_initialized(this: *mut Self) { (*this).Relaxed_StoreHandle(kNullExternalPointerHandle); }

    #[inline]
    pub unsafe fn init(
        this: *mut Self,
        mut isolate: IsolateForSandbox,
        host: Tagged_HeapObject,
        value: usize,
        tag: ExternalPointerTag,
    ) {
        let table: *mut ExternalPointerTable =
            IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, ExternalPointerTagRange::new(tag));
        let handle = ExternalPointerTable::AllocateAndInitializeEntry(
            table,
            IsolateForSandbox::GetExternalPointerTableSpaceFor(
                &raw mut isolate,
                ExternalPointerTagRange::new(tag),
                host.address(),
            ),
            value,
            tag,
        );
        // Use a Release_Store to ensure that the store of the pointer into the
        // table is not reordered after the store of the handle. Otherwise, other
        // threads may access an uninitialized table entry and crash.
        (*this).Release_StoreHandle(handle);
    }

    #[inline]
    pub unsafe fn Relaxed_LoadHandle(self) -> u32 { AsAtomic32::Relaxed_Load_u32(self.handle_location()) }

    #[inline]
    pub unsafe fn Relaxed_StoreHandle(self, handle: u32) {
        AsAtomic32::Relaxed_Store_u32(self.handle_location(), handle);
    }

    #[inline]
    pub unsafe fn Release_StoreHandle(self, handle: u32) {
        AsAtomic32::Release_Store_u32(self.handle_location(), handle);
    }

    #[inline]
    pub unsafe fn load(this: *mut Self, mut isolate: IsolateForSandbox) -> usize {
        let table: *const ExternalPointerTable =
            IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, (*this).tag_range_);
        let handle: u32 = (*this).Relaxed_LoadHandle();
        ExternalPointerTable::Get(table, handle, (*this).tag_range_)
    }

    #[inline]
    pub unsafe fn load_tag(this: *mut Self, mut isolate: IsolateForSandbox) -> ExternalPointerTag {
        let table: *const ExternalPointerTable =
            IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, (*this).tag_range_);
        let handle: u32 = (*this).Relaxed_LoadHandle();
        ExternalPointerTable::GetTag(table, handle)
    }

    #[inline]
    pub unsafe fn ReplaceContentWithIndexForSerialization(
        this: *mut Self,
        no_gc: DisallowGarbageCollection,
        index: u32,
    ) {
        (*this).Relaxed_StoreHandle(index);
    }

    #[inline]
    pub unsafe fn GetContentAsIndexAfterDeserialization(this: *mut Self, no_gc: DisallowGarbageCollection) -> u32 {
        (*this).Relaxed_LoadHandle()
    }
}

impl CppHeapPointerSlot {
    #[inline]
    pub unsafe fn Relaxed_LoadHandle(self) -> u32 { AsAtomic32::Relaxed_Load_u32(self.base.location()) }

    #[inline]
    pub unsafe fn Release_StoreHandle(self, handle: u32) {
        AsAtomic32::Release_Store_u32(self.base.location(), handle);
    }

    #[inline]
    pub unsafe fn Relaxed_StoreHandle(self, handle: u32) {
        AsAtomic32::Relaxed_Store_u32(self.base.location(), handle);
    }

    #[inline]
    pub unsafe fn init(self) { AsAtomic32::Release_Store_u32(self.base.location(), kNullCppHeapPointerHandle); }
}

impl TrustedPointerSlot {
    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Object {
        Self::Relaxed_Load(this, isolate)
    }

    #[inline]
    pub unsafe fn store(self, value: Tagged_ExposedTrustedObject) { self.Release_Store(value); }

    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Object {
        let handle: u32 = (*this).Relaxed_LoadHandle();
        (*this).ResolveHandle_0(handle, isolate)
    }

    #[inline]
    pub unsafe fn Relaxed_Load_AllowUnpublished(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Object {
        let handle: u32 = (*this).Relaxed_LoadHandle();
        Self::ResolveHandle_1(this, handle, isolate)
    }

    #[inline]
    pub unsafe fn Release_Store(self, value: Tagged_ExposedTrustedObject) {
        let handle = HeapObject::ReadField_u32(
            &raw const (*value.op_arrow()).base.base,
            offset_of!(ExposedTrustedObject, self_trusted_pointer_),
        );
        self.Release_StoreHandle(handle);
    }

    #[inline]
    pub unsafe fn Relaxed_LoadHandle(self) -> u32 { AsAtomic32::Relaxed_Load_u32(self.base.location()) }

    #[inline]
    pub unsafe fn Relaxed_StoreHandle(self, handle: u32) {
        AsAtomic32::Relaxed_Store_u32(self.base.location(), handle);
    }

    #[inline]
    pub unsafe fn Release_StoreHandle(self, handle: u32) {
        AsAtomic32::Release_Store_u32(self.base.location(), handle);
    }

    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.Relaxed_LoadHandle() == kNullTrustedPointerHandle }

    #[inline]
    pub unsafe fn ResolveHandle_1(this: *const Self, handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
        // TODO(saelo) Maybe come up with a different entry encoding scheme that
        // returns Smi::zero for kNullCodePointerHandle?
        if handle == 0 {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
        Self::ResolveTrustedPointerHandle_1(this, handle, isolate)
    }

    #[inline]
    pub unsafe fn ResolveHandle_0(self, handle: u32, isolate: IsolateForSandbox) -> Tagged_Object {
        // TODO(saelo) Maybe come up with a different entry encoding scheme that
        // returns Smi::zero for kNullCodePointerHandle?
        if handle == 0 {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
        self.ResolveTrustedPointerHandle_0(handle, isolate)
    }

    #[inline]
    pub unsafe fn ResolveTrustedPointerHandle_1(
        this: *const Self,
        handle: u32,
        mut isolate: IsolateForSandbox,
    ) -> Tagged_Object {
        let table: *const TrustedPointerTable =
            IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, (*this).tag_range_);
        Tagged_Object::new_usize(TrustedPointerTable::GetMaybeUnpublished(table, handle, (*this).tag_range_))
    }

    #[inline]
    pub unsafe fn ResolveTrustedPointerHandle_0(self, handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
        let table: *const TrustedPointerTable =
            IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, self.tag_range_);
        Tagged_Object::new_usize(TrustedPointerTable::Get(table, handle, self.tag_range_))
    }
}

impl WriteProtectedSlot_CompressedObjectSlot {
    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_Object) {
        WritableJitAllocation::WriteHeaderSlot_Object(
            self.jit_allocation_,
            self.base.base.address(),
            value,
            kRelaxedStore,
        );
    }
}

impl WriteProtectedSlot_ProtectedPointerSlot {
    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_Object) {
        WritableJitAllocation::WriteHeaderSlot_Object(
            self.jit_allocation_,
            self.base.base.base.address(),
            value,
            kRelaxedStore,
        );
    }
}

#[inline]
pub unsafe fn MemsetTagged(start: *mut u32, value: Tagged_MaybeObject, count: usize) {
    // CompressAny since many callers pass values which are not valid objects.
    let raw_value = V8HeapCompressionScheme::CompressAny(value.base.ptr());
    fill_n_u32_ptr_usize_u32(start, count, &raw const raw_value);
}

#[inline]
pub unsafe fn Relaxed_MemsetTagged(start: *mut u32, value: Tagged_MaybeObject, count: usize) {
    // CompressAny since many callers pass values which are not valid objects.
    let raw_value = V8HeapCompressionScheme::CompressAny(value.base.ptr());
    Relaxed_Memset_u32(start, raw_value, count);
}

#[inline]
pub unsafe fn MemsetTagged_CompressedMaybeObjectSlot(
    start: SlotBase_CompressedMaybeObjectSlot_u32_4,
    value: Tagged_MaybeObject,
    count: usize,
) {
    MemsetTagged(start.location(), value, count);
}

#[inline]
pub unsafe fn MemsetTagged_CompressedObjectSlot(
    start: SlotBase_CompressedObjectSlot_u32_4,
    value: Tagged_MaybeObject,
    count: usize,
) {
    MemsetTagged(start.location(), value, count);
}

#[inline]
pub unsafe fn MemsetTagged_OffHeapObjectSlot(
    start: SlotBase_OffHeapObjectSlot_u32_4,
    value: Tagged_MaybeObject,
    count: usize,
) {
    MemsetTagged(start.location(), value, count);
}

#[inline]
pub unsafe fn Relaxed_MemsetTagged_CompressedObjectSlot(
    start: SlotBase_CompressedObjectSlot_u32_4,
    value: Tagged_MaybeObject,
    count: usize,
) {
    Relaxed_MemsetTagged(start.location(), value, count);
}

#[inline]
pub unsafe fn MemsetPointer(start: FullObjectSlot, value: Tagged_Object, count: usize) {
    fill_n_usize_ptr_usize_usize(start.base.location(), count, &value.base.ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_AtomicSlot_u32_4 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_CompressedHeapObjectSlot_u32_4 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_CompressedMaybeObjectSlot_u32_4 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_CompressedObjectSlot_u32_4 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_CppHeapPointerSlot_u32_4 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_EmbedderDataSlot_usize_4 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_ExternalPointerSlot_u32_4 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_FullHeapObjectSlot_usize_8 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_FullMaybeObjectSlot_usize_8 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_FullObjectSlot_usize_8 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_ProtectedMaybeObjectSlot_u32_4 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_InstructionStreamSlot_u32_4 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_OffHeapObjectSlot_u32_4 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_ProtectedPointerSlot_u32_4 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_TrustedPointerSlot_u32_4 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_UnalignedSlot_f64_f64_1 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_UnalignedSlot_f32_f32_1 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_UnalignedSlot_i32_i32_1 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_UnalignedSlot_isize_isize_1 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_UnalignedSlot_i16_i16_1 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_UnalignedSlot_i8_i8_1 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_UnalignedSlot_u8_u8_1 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_UnalignedSlot_u32_u32_1 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_UnalignedSlot_usize_usize_1 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase_UnalignedSlot_u16_u16_1 {
    // This field usually describes an on-heap address (a slot within an object),
    // so its type should not be a pointer to another C++ wrapper class.
    // Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
}

impl SlotBase_AtomicSlot_u32_4 {
    pub const kSlotDataSize: usize = size_of::<u32>();
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    pub const kSlotDataSize: usize = size_of::<u32>();
}

impl SlotBase_CompressedObjectSlot_u32_4 {
    pub const kSlotDataSize: usize = size_of::<u32>();
}

impl SlotBase_FullMaybeObjectSlot_usize_8 {
    pub const kSlotDataSize: usize = size_of::<usize>();
}

impl SlotBase_FullObjectSlot_usize_8 {
    pub const kSlotDataSize: usize = size_of::<usize>();
}

impl SlotBase_ProtectedMaybeObjectSlot_u32_4 {
    pub const kSlotDataSize: usize = size_of::<u32>();
}

impl SlotBase_InstructionStreamSlot_u32_4 {
    pub const kSlotDataSize: usize = size_of::<u32>();
}

impl SlotBase_OffHeapObjectSlot_u32_4 {
    pub const kSlotDataSize: usize = size_of::<u32>();
}

impl SlotBase_ProtectedPointerSlot_u32_4 {
    pub const kSlotDataSize: usize = size_of::<u32>();
}

impl SlotBase_TrustedPointerSlot_u32_4 {
    pub const kSlotDataSize: usize = size_of::<u32>();
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    pub const kSlotDataSize: usize = size_of::<f64>();
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    pub const kSlotDataSize: usize = size_of::<f32>();
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    pub const kSlotDataSize: usize = size_of::<i32>();
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    pub const kSlotDataSize: usize = size_of::<isize>();
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    pub const kSlotDataSize: usize = size_of::<i16>();
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    pub const kSlotDataSize: usize = size_of::<i8>();
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    pub const kSlotDataSize: usize = size_of::<u8>();
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    pub const kSlotDataSize: usize = size_of::<u32>();
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    pub const kSlotDataSize: usize = size_of::<usize>();
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    pub const kSlotDataSize: usize = size_of::<u16>();
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut AtomicSlot {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut AtomicSlot
    }
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut CompressedMaybeObjectSlot {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut CompressedMaybeObjectSlot
    }
}

impl SlotBase_CompressedObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut CompressedObjectSlot {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut CompressedObjectSlot
    }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut FullObjectSlot {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut FullObjectSlot
    }
}

impl SlotBase_ProtectedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut ProtectedMaybeObjectSlot {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut ProtectedMaybeObjectSlot
    }
}

impl SlotBase_OffHeapObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut OffHeapObjectSlot {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut OffHeapObjectSlot
    }
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut UnalignedSlot_f64 {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut UnalignedSlot_f64
    }
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut UnalignedSlot_f32 {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut UnalignedSlot_f32
    }
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut UnalignedSlot_i32 {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut UnalignedSlot_i32
    }
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut UnalignedSlot_isize {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut UnalignedSlot_isize
    }
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut UnalignedSlot_i16 {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut UnalignedSlot_i16
    }
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut UnalignedSlot_i8 {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut UnalignedSlot_i8
    }
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut UnalignedSlot_u8 {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut UnalignedSlot_u8
    }
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut UnalignedSlot_u32 {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut UnalignedSlot_u32
    }
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut UnalignedSlot_usize {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut UnalignedSlot_usize
    }
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut UnalignedSlot_u16 {
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        this as *mut UnalignedSlot_u16
    }
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> CompressedMaybeObjectSlot {
        let result = *(this as *mut CompressedMaybeObjectSlot);
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        result
    }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> FullObjectSlot {
        let result = *(this as *mut FullObjectSlot);
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        result
    }
}

impl SlotBase_OffHeapObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> OffHeapObjectSlot {
        let result = *(this as *mut OffHeapObjectSlot);
        (*this).ptr_ = (*this).ptr_.wrapping_add(Self::kSlotDataSize);
        result
    }
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut AtomicSlot {
        (*this).ptr_ = (*this).ptr_.wrapping_sub(Self::kSlotDataSize);
        this as *mut AtomicSlot
    }
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut UnalignedSlot_f64 {
        (*this).ptr_ = (*this).ptr_.wrapping_sub(Self::kSlotDataSize);
        this as *mut UnalignedSlot_f64
    }
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut UnalignedSlot_f32 {
        (*this).ptr_ = (*this).ptr_.wrapping_sub(Self::kSlotDataSize);
        this as *mut UnalignedSlot_f32
    }
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut UnalignedSlot_i32 {
        (*this).ptr_ = (*this).ptr_.wrapping_sub(Self::kSlotDataSize);
        this as *mut UnalignedSlot_i32
    }
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut UnalignedSlot_isize {
        (*this).ptr_ = (*this).ptr_.wrapping_sub(Self::kSlotDataSize);
        this as *mut UnalignedSlot_isize
    }
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut UnalignedSlot_i16 {
        (*this).ptr_ = (*this).ptr_.wrapping_sub(Self::kSlotDataSize);
        this as *mut UnalignedSlot_i16
    }
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut UnalignedSlot_i8 {
        (*this).ptr_ = (*this).ptr_.wrapping_sub(Self::kSlotDataSize);
        this as *mut UnalignedSlot_i8
    }
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut UnalignedSlot_u8 {
        (*this).ptr_ = (*this).ptr_.wrapping_sub(Self::kSlotDataSize);
        this as *mut UnalignedSlot_u8
    }
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut UnalignedSlot_u32 {
        (*this).ptr_ = (*this).ptr_.wrapping_sub(Self::kSlotDataSize);
        this as *mut UnalignedSlot_u32
    }
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut UnalignedSlot_usize {
        (*this).ptr_ = (*this).ptr_.wrapping_sub(Self::kSlotDataSize);
        this as *mut UnalignedSlot_usize
    }
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut UnalignedSlot_u16 {
        (*this).ptr_ = (*this).ptr_.wrapping_sub(Self::kSlotDataSize);
        this as *mut UnalignedSlot_u16
    }
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_CompressedObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_FullMaybeObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_ProtectedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_OffHeapObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_le(self, other: Self) -> bool { self.ptr_ <= other.ptr_ }
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_FullMaybeObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_sub_SlotBase_CompressedMaybeObjectSlot_u32_4_ref(self, other: Self) -> usize {
        self.ptr_.wrapping_sub(other.ptr_) / Self::kSlotDataSize
    }
}

impl SlotBase_CompressedObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_sub_SlotBase_CompressedObjectSlot_u32_4_ref(self, other: Self) -> usize {
        self.ptr_.wrapping_sub(other.ptr_) / Self::kSlotDataSize
    }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_sub_SlotBase_FullObjectSlot_usize_8_ref(self, other: Self) -> usize {
        self.ptr_.wrapping_sub(other.ptr_) / Self::kSlotDataSize
    }
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn op_sub_const(self, i: u32) -> AtomicSlot {
        AtomicSlot::new(self.ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    #[inline]
    pub unsafe fn op_sub_const(self, i: u32) -> UnalignedSlot_f64 {
        UnalignedSlot_f64::new(self.ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    #[inline]
    pub unsafe fn op_sub_const(self, i: u32) -> UnalignedSlot_f32 {
        UnalignedSlot_f32::new(self.ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    #[inline]
    pub unsafe fn op_sub_const(self, i: u32) -> UnalignedSlot_i32 {
        UnalignedSlot_i32::new(self.ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    #[inline]
    pub unsafe fn op_sub_const(self, i: u32) -> UnalignedSlot_isize {
        UnalignedSlot_isize::new(self.ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    #[inline]
    pub unsafe fn op_sub_const(self, i: u32) -> UnalignedSlot_i16 {
        UnalignedSlot_i16::new(self.ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    #[inline]
    pub unsafe fn op_sub_const(self, i: u32) -> UnalignedSlot_i8 {
        UnalignedSlot_i8::new(self.ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    #[inline]
    pub unsafe fn op_sub_const(self, i: u32) -> UnalignedSlot_u8 {
        UnalignedSlot_u8::new(self.ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    #[inline]
    pub unsafe fn op_sub_const(self, i: u32) -> UnalignedSlot_u32 {
        UnalignedSlot_u32::new(self.ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    #[inline]
    pub unsafe fn op_sub_const(self, i: u32) -> UnalignedSlot_usize {
        UnalignedSlot_usize::new(self.ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    #[inline]
    pub unsafe fn op_sub_const(self, i: u32) -> UnalignedSlot_u16 {
        UnalignedSlot_u16::new(self.ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> AtomicSlot {
        AtomicSlot::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_CompressedObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_FullMaybeObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> FullMaybeObjectSlot {
        FullMaybeObjectSlot::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> FullObjectSlot {
        FullObjectSlot::new_usize(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_ProtectedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> ProtectedMaybeObjectSlot {
        ProtectedMaybeObjectSlot::new_usize(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> UnalignedSlot_f64 {
        UnalignedSlot_f64::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> UnalignedSlot_f32 {
        UnalignedSlot_f32::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> UnalignedSlot_i32 {
        UnalignedSlot_i32::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> UnalignedSlot_isize {
        UnalignedSlot_isize::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> UnalignedSlot_i16 {
        UnalignedSlot_i16::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> UnalignedSlot_i8 {
        UnalignedSlot_i8::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> UnalignedSlot_u8 {
        UnalignedSlot_u8::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> UnalignedSlot_u32 {
        UnalignedSlot_u32::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> UnalignedSlot_usize {
        UnalignedSlot_usize::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    #[inline]
    pub unsafe fn op_add(self, i: u32) -> UnalignedSlot_u16 {
        UnalignedSlot_u16::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut AtomicSlot {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut AtomicSlot
    }
}

impl SlotBase_FullMaybeObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut FullMaybeObjectSlot {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut FullMaybeObjectSlot
    }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut FullObjectSlot {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut FullObjectSlot
    }
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut UnalignedSlot_f64 {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut UnalignedSlot_f64
    }
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut UnalignedSlot_f32 {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut UnalignedSlot_f32
    }
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut UnalignedSlot_i32 {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut UnalignedSlot_i32
    }
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut UnalignedSlot_isize {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut UnalignedSlot_isize
    }
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut UnalignedSlot_i16 {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut UnalignedSlot_i16
    }
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut UnalignedSlot_i8 {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut UnalignedSlot_i8
    }
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut UnalignedSlot_u8 {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut UnalignedSlot_u8
    }
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut UnalignedSlot_u32 {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut UnalignedSlot_u32
    }
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut UnalignedSlot_usize {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut UnalignedSlot_usize
    }
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, i: u32) -> *mut UnalignedSlot_u16 {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(Self::kSlotDataSize));
        this as *mut UnalignedSlot_u16
    }
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> AtomicSlot {
        AtomicSlot::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_CompressedObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_FullMaybeObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> FullMaybeObjectSlot {
        FullMaybeObjectSlot::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> FullObjectSlot {
        FullObjectSlot::new_usize((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> UnalignedSlot_f64 {
        UnalignedSlot_f64::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> UnalignedSlot_f32 {
        UnalignedSlot_f32::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> UnalignedSlot_i32 {
        UnalignedSlot_i32::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> UnalignedSlot_isize {
        UnalignedSlot_isize::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> UnalignedSlot_i16 {
        UnalignedSlot_i16::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> UnalignedSlot_i8 {
        UnalignedSlot_i8::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> UnalignedSlot_u8 {
        UnalignedSlot_u8::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> UnalignedSlot_u32 {
        UnalignedSlot_u32::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> UnalignedSlot_usize {
        UnalignedSlot_usize::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    #[inline]
    pub unsafe fn op_sub(this: *mut Self, i: u32) -> UnalignedSlot_u16 {
        UnalignedSlot_u16::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(Self::kSlotDataSize)))
    }
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn ToVoidPtr(self) -> *mut rt::c_void { self.address() as *mut rt::c_void }
}

impl SlotBase_CompressedObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn ToVoidPtr(self) -> *mut rt::c_void { self.address() as *mut rt::c_void }
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_CompressedHeapObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_CompressedObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_CppHeapPointerSlot_u32_4 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_EmbedderDataSlot_usize_4 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_ExternalPointerSlot_u32_4 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_FullMaybeObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_ProtectedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_InstructionStreamSlot_u32_4 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_ProtectedPointerSlot_u32_4 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_TrustedPointerSlot_u32_4 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }
}

impl SlotBase_CompressedHeapObjectSlot_u32_4 {
    // For symmetry with Handle.
    #[inline]
    pub unsafe fn location(self) -> *mut u32 { self.ptr_ as *mut u32 }
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn location(self) -> *mut u32 { self.ptr_ as *mut u32 }
}

impl SlotBase_CompressedObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn location(self) -> *mut u32 { self.ptr_ as *mut u32 }
}

impl SlotBase_CppHeapPointerSlot_u32_4 {
    #[inline]
    pub unsafe fn location(self) -> *mut u32 { self.ptr_ as *mut u32 }
}

impl SlotBase_FullHeapObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn location(self) -> *mut usize { self.ptr_ as *mut usize }
}

impl SlotBase_FullMaybeObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn location(self) -> *mut usize { self.ptr_ as *mut usize }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn location(self) -> *mut usize { self.ptr_ as *mut usize }
}

impl SlotBase_ProtectedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn location(self) -> *mut u32 { self.ptr_ as *mut u32 }
}

impl SlotBase_InstructionStreamSlot_u32_4 {
    #[inline]
    pub unsafe fn location(self) -> *mut u32 { self.ptr_ as *mut u32 }
}

impl SlotBase_OffHeapObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn location(self) -> *mut u32 { self.ptr_ as *mut u32 }
}

impl SlotBase_ProtectedPointerSlot_u32_4 {
    #[inline]
    pub unsafe fn location(self) -> *mut u32 { self.ptr_ as *mut u32 }
}

impl SlotBase_TrustedPointerSlot_u32_4 {
    #[inline]
    pub unsafe fn location(self) -> *mut u32 { self.ptr_ as *mut u32 }
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_CompressedHeapObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_CompressedObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_CppHeapPointerSlot_u32_4 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_EmbedderDataSlot_usize_4 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_ExternalPointerSlot_u32_4 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_FullHeapObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_FullMaybeObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_ProtectedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_InstructionStreamSlot_u32_4 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_OffHeapObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_ProtectedPointerSlot_u32_4 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_TrustedPointerSlot_u32_4 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_UnalignedSlot_f64_f64_1 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_UnalignedSlot_u32_u32_1 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_UnalignedSlot_usize_usize_1 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr } }
}

// An FullObjectSlot instance describes a kSystemPointerSize-sized field
// ("slot") holding a tagged pointer (smi or strong heap object).
// Its address() is the address of the slot.
// The slot's contents can be read and written using operator* and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullObjectSlot {
    pub base: SlotBase_FullObjectSlot_usize_8,
}

impl FullObjectSlot {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SlotBase_FullObjectSlot_usize_8::new(kNullAddress) } }

    #[inline]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: SlotBase_FullObjectSlot_usize_8::new(ptr) } }

    #[inline]
    pub unsafe fn new_usize_ptr(ptr: *const usize) -> Self {
        Self { base: SlotBase_FullObjectSlot_usize_8::new(ptr as usize) }
    }
}

// A FullMaybeObjectSlot instance describes a kSystemPointerSize-sized field
// ("slot") holding a possibly-weak tagged pointer (think: Tagged<MaybeObject>).
// Its address() is the address of the slot.
// The slot's contents can be read and written using operator* and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullMaybeObjectSlot {
    pub base: SlotBase_FullMaybeObjectSlot_usize_8,
}

impl FullMaybeObjectSlot {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase_FullMaybeObjectSlot_usize_8::new(ptr) } }

    #[inline]
    pub unsafe fn new_TaggedImpl_1_usize_ptr(ptr: *mut TaggedImpl_1_usize) -> Self {
        Self { base: SlotBase_FullMaybeObjectSlot_usize_8::new(ptr as usize) }
    }

    #[inline]
    pub unsafe fn new_FullObjectSlot(slot: SlotBase_FullObjectSlot_usize_8) -> Self {
        Self { base: SlotBase_FullMaybeObjectSlot_usize_8::new(slot.address()) }
    }
}

// A FullHeapObjectSlot instance describes a kSystemPointerSize-sized field
// ("slot") holding a weak or strong pointer to a heap object (think:
// Tagged<HeapObjectReference>).
// Its address() is the address of the slot.
// The slot's contents can be read and written using operator* and store().
// In case it is known that that slot contains a strong heap object pointer,
// ToHeapObject() can be used to retrieve that heap object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullHeapObjectSlot {
    pub base: SlotBase_FullHeapObjectSlot_usize_8,
}

impl FullHeapObjectSlot {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase_FullHeapObjectSlot_usize_8::new(ptr) } }

    #[inline]
    pub unsafe fn new_FullMaybeObjectSlot(slot: SlotBase_FullMaybeObjectSlot_usize_8) -> Self {
        Self { base: SlotBase_FullHeapObjectSlot_usize_8::new(slot.address()) }
    }

    #[inline]
    pub unsafe fn new_FullObjectSlot(slot: SlotBase_FullObjectSlot_usize_8) -> Self {
        Self { base: SlotBase_FullHeapObjectSlot_usize_8::new(slot.address()) }
    }
}

// TODO(ishell, v8:8875): When pointer compression is enabled the [u]intptr_t
// and double fields are only kTaggedSize aligned so in order to avoid undefined
// behavior in C++ code we use this iterator adaptor when using STL algorithms
// with unaligned pointers.
// It will be removed once all v8:8875 is fixed and all the full pointer and
// double values in compressed V8 heap are properly aligned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_f64 {
    pub base: SlotBase_UnalignedSlot_f64_f64_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_f32 {
    pub base: SlotBase_UnalignedSlot_f32_f32_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_i32 {
    pub base: SlotBase_UnalignedSlot_i32_i32_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_isize {
    pub base: SlotBase_UnalignedSlot_isize_isize_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_i16 {
    pub base: SlotBase_UnalignedSlot_i16_i16_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_i8 {
    pub base: SlotBase_UnalignedSlot_i8_i8_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_u8 {
    pub base: SlotBase_UnalignedSlot_u8_u8_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_u32 {
    pub base: SlotBase_UnalignedSlot_u32_u32_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_usize {
    pub base: SlotBase_UnalignedSlot_usize_usize_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_u16 {
    pub base: SlotBase_UnalignedSlot_u16_u16_1,
}

// This class is a stand-in for "T&" that uses custom read/write operations
// for the actual memory accesses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_f64_Reference {
    pub address_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_f32_Reference {
    pub address_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_i32_Reference {
    pub address_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_isize_Reference {
    pub address_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_i16_Reference {
    pub address_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_i8_Reference {
    pub address_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_u8_Reference {
    pub address_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_u32_Reference {
    pub address_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_usize_Reference {
    pub address_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_u16_Reference {
    pub address_: usize,
}

impl UnalignedSlot_f64_Reference {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address } }
}

impl UnalignedSlot_f32_Reference {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address } }
}

impl UnalignedSlot_i32_Reference {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address } }
}

impl UnalignedSlot_isize_Reference {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address } }
}

impl UnalignedSlot_i16_Reference {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address } }
}

impl UnalignedSlot_i8_Reference {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address } }
}

impl UnalignedSlot_u8_Reference {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address } }
}

impl UnalignedSlot_u32_Reference {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address } }
}

impl UnalignedSlot_usize_Reference {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address } }
}

impl UnalignedSlot_u16_Reference {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address } }
}

impl UnalignedSlot_f64_Reference {
    #[inline]
    pub unsafe fn op_assign_Reference_ref(this: *mut Self, other: Self) -> *mut Self {
        WriteUnalignedValue_f64((*this).address_, other.value());
        this
    }
}

impl UnalignedSlot_f32_Reference {
    #[inline]
    pub unsafe fn op_assign_Reference_ref(this: *mut Self, other: Self) -> *mut Self {
        WriteUnalignedValue_f32((*this).address_, other.value());
        this
    }
}

impl UnalignedSlot_i32_Reference {
    #[inline]
    pub unsafe fn op_assign_Reference_ref(this: *mut Self, other: Self) -> *mut Self {
        WriteUnalignedValue_i32((*this).address_, other.value());
        this
    }
}

impl UnalignedSlot_isize_Reference {
    #[inline]
    pub unsafe fn op_assign_Reference_ref(this: *mut Self, other: Self) -> *mut Self {
        WriteUnalignedValue_isize((*this).address_, other.value());
        this
    }
}

impl UnalignedSlot_i16_Reference {
    #[inline]
    pub unsafe fn op_assign_Reference_ref(this: *mut Self, other: Self) -> *mut Self {
        WriteUnalignedValue_i16((*this).address_, other.value());
        this
    }
}

impl UnalignedSlot_i8_Reference {
    #[inline]
    pub unsafe fn op_assign_Reference_ref(this: *mut Self, other: Self) -> *mut Self {
        WriteUnalignedValue_i8((*this).address_, other.value());
        this
    }
}

impl UnalignedSlot_u8_Reference {
    #[inline]
    pub unsafe fn op_assign_Reference_ref(this: *mut Self, other: Self) -> *mut Self {
        WriteUnalignedValue_u8((*this).address_, other.value());
        this
    }
}

impl UnalignedSlot_u32_Reference {
    #[inline]
    pub unsafe fn op_assign_Reference_ref(this: *mut Self, other: Self) -> *mut Self {
        WriteUnalignedValue_u32((*this).address_, other.value());
        this
    }
}

impl UnalignedSlot_usize_Reference {
    #[inline]
    pub unsafe fn op_assign_Reference_ref(this: *mut Self, other: Self) -> *mut Self {
        WriteUnalignedValue_usize((*this).address_, other.value());
        this
    }
}

impl UnalignedSlot_u16_Reference {
    #[inline]
    pub unsafe fn op_assign_Reference_ref(this: *mut Self, other: Self) -> *mut Self {
        WriteUnalignedValue_u16((*this).address_, other.value());
        this
    }
}

impl UnalignedSlot_f64_Reference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: f64) -> *mut Self {
        WriteUnalignedValue_f64((*this).address_, value);
        this
    }
}

impl UnalignedSlot_f32_Reference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: f32) -> *mut Self {
        WriteUnalignedValue_f32((*this).address_, value);
        this
    }
}

impl UnalignedSlot_i32_Reference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: i32) -> *mut Self {
        WriteUnalignedValue_i32((*this).address_, value);
        this
    }
}

impl UnalignedSlot_isize_Reference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: isize) -> *mut Self {
        WriteUnalignedValue_isize((*this).address_, value);
        this
    }
}

impl UnalignedSlot_i16_Reference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: i16) -> *mut Self {
        WriteUnalignedValue_i16((*this).address_, value);
        this
    }
}

impl UnalignedSlot_i8_Reference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: i8) -> *mut Self {
        WriteUnalignedValue_i8((*this).address_, value);
        this
    }
}

impl UnalignedSlot_u8_Reference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: u8) -> *mut Self {
        WriteUnalignedValue_u8((*this).address_, value);
        this
    }
}

impl UnalignedSlot_u32_Reference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: u32) -> *mut Self {
        WriteUnalignedValue_u32((*this).address_, value);
        this
    }
}

impl UnalignedSlot_usize_Reference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: usize) -> *mut Self {
        WriteUnalignedValue_usize((*this).address_, value);
        this
    }
}

impl UnalignedSlot_u16_Reference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: u16) -> *mut Self {
        WriteUnalignedValue_u16((*this).address_, value);
        this
    }
}

impl UnalignedSlot_f64_Reference {
    // Values of type UnalignedSlot::reference must be implicitly convertible
    // to UnalignedSlot::value_type.
    #[inline]
    pub unsafe fn to_f64(self) -> f64 { self.value() }
}

impl UnalignedSlot_f32_Reference {
    #[inline]
    pub unsafe fn to_f32(self) -> f32 { self.value() }
}

impl UnalignedSlot_i32_Reference {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.value() }
}

impl UnalignedSlot_isize_Reference {
    #[inline]
    pub unsafe fn to_isize(self) -> isize { self.value() }
}

impl UnalignedSlot_i16_Reference {
    #[inline]
    pub unsafe fn to_i16(self) -> i16 { self.value() }
}

impl UnalignedSlot_i8_Reference {
    #[inline]
    pub unsafe fn to_i8(self) -> i8 { self.value() }
}

impl UnalignedSlot_u8_Reference {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.value() }
}

impl UnalignedSlot_u32_Reference {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value() }
}

impl UnalignedSlot_usize_Reference {
    #[inline]
    pub unsafe fn to_usize(self) -> usize { self.value() }
}

impl UnalignedSlot_u16_Reference {
    #[inline]
    pub unsafe fn to_u16(self) -> u16 { self.value() }
}

impl UnalignedSlot_f64_Reference {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp: f64 = (*this).value();
        WriteUnalignedValue_f64((*this).address_, (*other).value());
        WriteUnalignedValue_f64((*other).address_, tmp);
    }
}

impl UnalignedSlot_f32_Reference {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp: f32 = (*this).value();
        WriteUnalignedValue_f32((*this).address_, (*other).value());
        WriteUnalignedValue_f32((*other).address_, tmp);
    }
}

impl UnalignedSlot_i32_Reference {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp: i32 = (*this).value();
        WriteUnalignedValue_i32((*this).address_, (*other).value());
        WriteUnalignedValue_i32((*other).address_, tmp);
    }
}

impl UnalignedSlot_isize_Reference {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp: isize = (*this).value();
        WriteUnalignedValue_isize((*this).address_, (*other).value());
        WriteUnalignedValue_isize((*other).address_, tmp);
    }
}

impl UnalignedSlot_i16_Reference {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp: i16 = (*this).value();
        WriteUnalignedValue_i16((*this).address_, (*other).value());
        WriteUnalignedValue_i16((*other).address_, tmp);
    }
}

impl UnalignedSlot_i8_Reference {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp: i8 = (*this).value();
        WriteUnalignedValue_i8((*this).address_, (*other).value());
        WriteUnalignedValue_i8((*other).address_, tmp);
    }
}

impl UnalignedSlot_u8_Reference {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp: u8 = (*this).value();
        WriteUnalignedValue_u8((*this).address_, (*other).value());
        WriteUnalignedValue_u8((*other).address_, tmp);
    }
}

impl UnalignedSlot_u32_Reference {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp: u32 = (*this).value();
        WriteUnalignedValue_u32((*this).address_, (*other).value());
        WriteUnalignedValue_u32((*other).address_, tmp);
    }
}

impl UnalignedSlot_usize_Reference {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp: usize = (*this).value();
        WriteUnalignedValue_usize((*this).address_, (*other).value());
        WriteUnalignedValue_usize((*other).address_, tmp);
    }
}

impl UnalignedSlot_u16_Reference {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp: u16 = (*this).value();
        WriteUnalignedValue_u16((*this).address_, (*other).value());
        WriteUnalignedValue_u16((*other).address_, tmp);
    }
}

impl UnalignedSlot_f64_Reference {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_f32_Reference {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_i32_Reference {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_isize_Reference {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_i16_Reference {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_i8_Reference {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_u8_Reference {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_u32_Reference {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_usize_Reference {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_u16_Reference {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_f64_Reference {
    #[inline]
    pub unsafe fn value(self) -> f64 { ReadUnalignedValue_f64(self.address_) }
}

impl UnalignedSlot_f32_Reference {
    #[inline]
    pub unsafe fn value(self) -> f32 { ReadUnalignedValue_f32(self.address_) }
}

impl UnalignedSlot_i32_Reference {
    #[inline]
    pub unsafe fn value(self) -> i32 { ReadUnalignedValue_i32(self.address_) }
}

impl UnalignedSlot_isize_Reference {
    #[inline]
    pub unsafe fn value(self) -> isize { ReadUnalignedValue_isize(self.address_) }
}

impl UnalignedSlot_i16_Reference {
    #[inline]
    pub unsafe fn value(self) -> i16 { ReadUnalignedValue_i16(self.address_) }
}

impl UnalignedSlot_i8_Reference {
    #[inline]
    pub unsafe fn value(self) -> i8 { ReadUnalignedValue_i8(self.address_) }
}

impl UnalignedSlot_u8_Reference {
    #[inline]
    pub unsafe fn value(self) -> u8 { ReadUnalignedValue_u8(self.address_) }
}

impl UnalignedSlot_u32_Reference {
    #[inline]
    pub unsafe fn value(self) -> u32 { ReadUnalignedValue_u32(self.address_) }
}

impl UnalignedSlot_usize_Reference {
    #[inline]
    pub unsafe fn value(self) -> usize { ReadUnalignedValue_usize(self.address_) }
}

impl UnalignedSlot_u16_Reference {
    #[inline]
    pub unsafe fn value(self) -> u16 { ReadUnalignedValue_u16(self.address_) }
}

impl UnalignedSlot_f64 {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { base: SlotBase_UnalignedSlot_f64_f64_1::new(address) } }
}

impl UnalignedSlot_f32 {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { base: SlotBase_UnalignedSlot_f32_f32_1::new(address) } }
}

impl UnalignedSlot_i32 {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { base: SlotBase_UnalignedSlot_i32_i32_1::new(address) } }
}

impl UnalignedSlot_isize {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { base: SlotBase_UnalignedSlot_isize_isize_1::new(address) } }
}

impl UnalignedSlot_i16 {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { base: SlotBase_UnalignedSlot_i16_i16_1::new(address) } }
}

impl UnalignedSlot_i8 {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { base: SlotBase_UnalignedSlot_i8_i8_1::new(address) } }
}

impl UnalignedSlot_u8 {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { base: SlotBase_UnalignedSlot_u8_u8_1::new(address) } }
}

impl UnalignedSlot_u32 {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { base: SlotBase_UnalignedSlot_u32_u32_1::new(address) } }
}

impl UnalignedSlot_usize {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { base: SlotBase_UnalignedSlot_usize_usize_1::new(address) } }
}

impl UnalignedSlot_u16 {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { base: SlotBase_UnalignedSlot_u16_u16_1::new(address) } }
}

impl UnalignedSlot_f64 {
    #[inline]
    pub unsafe fn new_f64_ptr(address: *mut f64) -> Self {
        Self { base: SlotBase_UnalignedSlot_f64_f64_1::new(address as usize) }
    }
}

impl UnalignedSlot_f32 {
    #[inline]
    pub unsafe fn new_f32_ptr(address: *mut f32) -> Self {
        Self { base: SlotBase_UnalignedSlot_f32_f32_1::new(address as usize) }
    }
}

impl UnalignedSlot_i32 {
    #[inline]
    pub unsafe fn new_i32_ptr(address: *mut i32) -> Self {
        Self { base: SlotBase_UnalignedSlot_i32_i32_1::new(address as usize) }
    }
}

impl UnalignedSlot_isize {
    #[inline]
    pub unsafe fn new_isize_ptr(address: *mut isize) -> Self {
        Self { base: SlotBase_UnalignedSlot_isize_isize_1::new(address as usize) }
    }
}

impl UnalignedSlot_i16 {
    #[inline]
    pub unsafe fn new_i16_ptr(address: *mut i16) -> Self {
        Self { base: SlotBase_UnalignedSlot_i16_i16_1::new(address as usize) }
    }
}

impl UnalignedSlot_i8 {
    #[inline]
    pub unsafe fn new_i8_ptr(address: *mut i8) -> Self {
        Self { base: SlotBase_UnalignedSlot_i8_i8_1::new(address as usize) }
    }
}

impl UnalignedSlot_u8 {
    #[inline]
    pub unsafe fn new_u8_ptr(address: *mut u8) -> Self {
        Self { base: SlotBase_UnalignedSlot_u8_u8_1::new(address as usize) }
    }
}

impl UnalignedSlot_u32 {
    #[inline]
    pub unsafe fn new_u32_ptr(address: *mut u32) -> Self {
        Self { base: SlotBase_UnalignedSlot_u32_u32_1::new(address as usize) }
    }
}

impl UnalignedSlot_usize {
    #[inline]
    pub unsafe fn new_usize_ptr(address: *mut usize) -> Self {
        Self { base: SlotBase_UnalignedSlot_usize_usize_1::new(address as usize) }
    }
}

impl UnalignedSlot_u16 {
    #[inline]
    pub unsafe fn new_u16_ptr(address: *mut u16) -> Self {
        Self { base: SlotBase_UnalignedSlot_u16_u16_1::new(address as usize) }
    }
}

impl UnalignedSlot_f64 {
    #[inline]
    pub unsafe fn op_deref(self) -> UnalignedSlot_f64_Reference {
        UnalignedSlot_f64_Reference::new(self.base.address())
    }
}

impl UnalignedSlot_f32 {
    #[inline]
    pub unsafe fn op_deref(self) -> UnalignedSlot_f32_Reference {
        UnalignedSlot_f32_Reference::new(self.base.address())
    }
}

impl UnalignedSlot_i32 {
    #[inline]
    pub unsafe fn op_deref(self) -> UnalignedSlot_i32_Reference {
        UnalignedSlot_i32_Reference::new(self.base.address())
    }
}

impl UnalignedSlot_isize {
    #[inline]
    pub unsafe fn op_deref(self) -> UnalignedSlot_isize_Reference {
        UnalignedSlot_isize_Reference::new(self.base.address())
    }
}

impl UnalignedSlot_i16 {
    #[inline]
    pub unsafe fn op_deref(self) -> UnalignedSlot_i16_Reference {
        UnalignedSlot_i16_Reference::new(self.base.address())
    }
}

impl UnalignedSlot_i8 {
    #[inline]
    pub unsafe fn op_deref(self) -> UnalignedSlot_i8_Reference { UnalignedSlot_i8_Reference::new(self.base.address()) }
}

impl UnalignedSlot_u8 {
    #[inline]
    pub unsafe fn op_deref(self) -> UnalignedSlot_u8_Reference { UnalignedSlot_u8_Reference::new(self.base.address()) }
}

impl UnalignedSlot_u32 {
    #[inline]
    pub unsafe fn op_deref(self) -> UnalignedSlot_u32_Reference {
        UnalignedSlot_u32_Reference::new(self.base.address())
    }
}

impl UnalignedSlot_usize {
    #[inline]
    pub unsafe fn op_deref(self) -> UnalignedSlot_usize_Reference {
        UnalignedSlot_usize_Reference::new(self.base.address())
    }
}

impl UnalignedSlot_u16 {
    #[inline]
    pub unsafe fn op_deref(self) -> UnalignedSlot_u16_Reference {
        UnalignedSlot_u16_Reference::new(self.base.address())
    }
}

impl UnalignedSlot_f64 {
    #[inline]
    pub unsafe fn op_index(self, i: i32) -> UnalignedSlot_f64_Reference {
        UnalignedSlot_f64_Reference::new(self.base.address().wrapping_add((i as usize).wrapping_mul(size_of::<f64>())))
    }
}

impl UnalignedSlot_f32 {
    #[inline]
    pub unsafe fn op_index(self, i: i32) -> UnalignedSlot_f32_Reference {
        UnalignedSlot_f32_Reference::new(self.base.address().wrapping_add((i as usize).wrapping_mul(size_of::<f32>())))
    }
}

impl UnalignedSlot_i32 {
    #[inline]
    pub unsafe fn op_index(self, i: i32) -> UnalignedSlot_i32_Reference {
        UnalignedSlot_i32_Reference::new(self.base.address().wrapping_add((i as usize).wrapping_mul(size_of::<i32>())))
    }
}

impl UnalignedSlot_isize {
    #[inline]
    pub unsafe fn op_index(self, i: i32) -> UnalignedSlot_isize_Reference {
        UnalignedSlot_isize_Reference::new(
            self.base.address().wrapping_add((i as usize).wrapping_mul(size_of::<isize>())),
        )
    }
}

impl UnalignedSlot_i16 {
    #[inline]
    pub unsafe fn op_index(self, i: i32) -> UnalignedSlot_i16_Reference {
        UnalignedSlot_i16_Reference::new(self.base.address().wrapping_add((i as usize).wrapping_mul(size_of::<i16>())))
    }
}

impl UnalignedSlot_i8 {
    #[inline]
    pub unsafe fn op_index(self, i: i32) -> UnalignedSlot_i8_Reference {
        UnalignedSlot_i8_Reference::new(self.base.address().wrapping_add((i as usize).wrapping_mul(size_of::<i8>())))
    }
}

impl UnalignedSlot_u8 {
    #[inline]
    pub unsafe fn op_index(self, i: i32) -> UnalignedSlot_u8_Reference {
        UnalignedSlot_u8_Reference::new(self.base.address().wrapping_add((i as usize).wrapping_mul(size_of::<u8>())))
    }
}

impl UnalignedSlot_u32 {
    #[inline]
    pub unsafe fn op_index(self, i: i32) -> UnalignedSlot_u32_Reference {
        UnalignedSlot_u32_Reference::new(self.base.address().wrapping_add((i as usize).wrapping_mul(size_of::<u32>())))
    }
}

impl UnalignedSlot_usize {
    #[inline]
    pub unsafe fn op_index(self, i: i32) -> UnalignedSlot_usize_Reference {
        UnalignedSlot_usize_Reference::new(
            self.base.address().wrapping_add((i as usize).wrapping_mul(size_of::<usize>())),
        )
    }
}

impl UnalignedSlot_u16 {
    #[inline]
    pub unsafe fn op_index(self, i: i32) -> UnalignedSlot_u16_Reference {
        UnalignedSlot_u16_Reference::new(self.base.address().wrapping_add((i as usize).wrapping_mul(size_of::<u16>())))
    }
}

#[inline]
pub unsafe fn internal_swap_Reference_Reference_d7852(
    mut lhs: UnalignedSlot_i16_Reference,
    mut rhs: UnalignedSlot_i16_Reference,
) {
    UnalignedSlot_i16_Reference::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn internal_swap_Reference_Reference_272d8(
    mut lhs: UnalignedSlot_i32_Reference,
    mut rhs: UnalignedSlot_i32_Reference,
) {
    UnalignedSlot_i32_Reference::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn internal_swap_Reference_Reference_b82af(
    mut lhs: UnalignedSlot_usize_Reference,
    mut rhs: UnalignedSlot_usize_Reference,
) {
    UnalignedSlot_usize_Reference::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn internal_swap_Reference_Reference_e67fb(
    mut lhs: UnalignedSlot_i8_Reference,
    mut rhs: UnalignedSlot_i8_Reference,
) {
    UnalignedSlot_i8_Reference::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn internal_swap_Reference_Reference_ec784(
    mut lhs: UnalignedSlot_u16_Reference,
    mut rhs: UnalignedSlot_u16_Reference,
) {
    UnalignedSlot_u16_Reference::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn internal_swap_Reference_Reference_96f03(
    mut lhs: UnalignedSlot_f64_Reference,
    mut rhs: UnalignedSlot_f64_Reference,
) {
    UnalignedSlot_f64_Reference::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn internal_swap_Reference_Reference_eefc4(
    mut lhs: UnalignedSlot_u8_Reference,
    mut rhs: UnalignedSlot_u8_Reference,
) {
    UnalignedSlot_u8_Reference::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn internal_swap_Reference_Reference_355cb(
    mut lhs: UnalignedSlot_isize_Reference,
    mut rhs: UnalignedSlot_isize_Reference,
) {
    UnalignedSlot_isize_Reference::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn internal_swap_Reference_Reference_439c5(
    mut lhs: UnalignedSlot_u32_Reference,
    mut rhs: UnalignedSlot_u32_Reference,
) {
    UnalignedSlot_u32_Reference::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn internal_swap_Reference_Reference_b717a(
    mut lhs: UnalignedSlot_f32_Reference,
    mut rhs: UnalignedSlot_f32_Reference,
) {
    UnalignedSlot_f32_Reference::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn op_sub_UnalignedSlot_f64(a: UnalignedSlot_f64, b: UnalignedSlot_f64) -> i32 {
    (a.base.address().wrapping_sub(b.base.address()) as i32 as usize / size_of::<f64>()) as i32
}

#[inline]
pub unsafe fn op_sub_UnalignedSlot_isize(a: UnalignedSlot_isize, b: UnalignedSlot_isize) -> i32 {
    (a.base.address().wrapping_sub(b.base.address()) as i32 as usize / size_of::<isize>()) as i32
}

#[inline]
pub unsafe fn op_sub_UnalignedSlot_i32(a: UnalignedSlot_i32, b: UnalignedSlot_i32) -> i32 {
    (a.base.address().wrapping_sub(b.base.address()) as i32 as usize / size_of::<i32>()) as i32
}

#[inline]
pub unsafe fn op_sub_UnalignedSlot_f32(a: UnalignedSlot_f32, b: UnalignedSlot_f32) -> i32 {
    (a.base.address().wrapping_sub(b.base.address()) as i32 as usize / size_of::<f32>()) as i32
}

#[inline]
pub unsafe fn op_sub_UnalignedSlot_usize(a: UnalignedSlot_usize, b: UnalignedSlot_usize) -> i32 {
    (a.base.address().wrapping_sub(b.base.address()) as i32 as usize / size_of::<usize>()) as i32
}

#[inline]
pub unsafe fn op_sub_UnalignedSlot_u8(a: UnalignedSlot_u8, b: UnalignedSlot_u8) -> i32 {
    a.base.address().wrapping_sub(b.base.address()) as i32
}

#[inline]
pub unsafe fn op_sub_UnalignedSlot_u16(a: UnalignedSlot_u16, b: UnalignedSlot_u16) -> i32 {
    (a.base.address().wrapping_sub(b.base.address()) as i32 as usize / size_of::<u16>()) as i32
}

#[inline]
pub unsafe fn op_sub_UnalignedSlot_u32(a: UnalignedSlot_u32, b: UnalignedSlot_u32) -> i32 {
    (a.base.address().wrapping_sub(b.base.address()) as i32 as usize / size_of::<u32>()) as i32
}

#[inline]
pub unsafe fn op_sub(a: UnalignedSlot_i8, b: UnalignedSlot_i8) -> i32 {
    a.base.address().wrapping_sub(b.base.address()) as i32
}

#[inline]
pub unsafe fn op_sub_UnalignedSlot_i16(a: UnalignedSlot_i16, b: UnalignedSlot_i16) -> i32 {
    (a.base.address().wrapping_sub(b.base.address()) as i32 as usize / size_of::<i16>()) as i32
}

// An ExternalPointerSlot instance describes a kExternalPointerSlotSize-sized
// field ("slot") holding a pointer to objects located outside the V8 heap and
// V8 sandbox (think: ExternalPointer_t).
// It's basically an ExternalPointer_t* whose address() is the address of the
// slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerSlot {
    pub base: SlotBase_ExternalPointerSlot_u32_4,
    // The tag range associated with this slot.
    pub tag_range_: ExternalPointerTagRange,
}

impl ExternalPointerSlot {
    #[inline]
    pub unsafe fn new(ptr: usize, tag_range: ExternalPointerTag) -> Self {
        Self { base: SlotBase_ExternalPointerSlot_u32_4::new(ptr), tag_range_: ExternalPointerTagRange::new(tag_range) }
    }

    #[inline]
    pub unsafe fn new_ExternalPointerTagRange(ptr: usize, tag_range: ExternalPointerTagRange) -> Self {
        Self { base: SlotBase_ExternalPointerSlot_u32_4::new(ptr), tag_range_: tag_range }
    }

    #[inline]
    pub unsafe fn new_1_1(member: *mut ExternalPointerMember_1_1) -> Self {
        Self {
            base: SlotBase_ExternalPointerSlot_u32_4::new(ExternalPointerMember_1_1::storage_address(member)),
            tag_range_: ExternalPointerTagRange { first: 1, last: 1 },
        }
    }

    #[inline]
    pub unsafe fn new_58_58(member: *mut ExternalPointerMember_58_58) -> Self {
        Self {
            base: SlotBase_ExternalPointerSlot_u32_4::new(ExternalPointerMember_58_58::storage_address(member)),
            tag_range_: ExternalPointerTagRange { first: 58, last: 58 },
        }
    }

    #[inline]
    pub unsafe fn new_18_57(member: *mut ExternalPointerMember_18_57, tag_range: ExternalPointerTagRange) -> Self {
        Self {
            base: SlotBase_ExternalPointerSlot_u32_4::new(ExternalPointerMember_18_57::storage_address(member)),
            tag_range_: tag_range,
        }
    }

    #[inline]
    pub unsafe fn new_77_95(member: *mut ExternalPointerMember_77_95, tag_range: ExternalPointerTagRange) -> Self {
        Self {
            base: SlotBase_ExternalPointerSlot_u32_4::new(ExternalPointerMember_77_95::storage_address(member)),
            tag_range_: tag_range,
        }
    }

    #[inline]
    pub unsafe fn exact_tag(self) -> ExternalPointerTag { self.tag_range_.first }

    #[inline]
    pub unsafe fn tag_range(self) -> ExternalPointerTagRange { self.tag_range_ }

    #[inline]
    pub unsafe fn handle_location(self) -> *mut u32 { self.base.address() as *mut u32 }
}

// Similar to ExternalPointerSlot with the difference that it refers to a
// `CppHeapPointer_t` in the CppHeapPointerTable instead of an
// `ExternalPointer_t` in the ExternalPointerTable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerSlot {
    pub base: SlotBase_CppHeapPointerSlot_u32_4,
}

impl CppHeapPointerSlot {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase_CppHeapPointerSlot_u32_4::new(ptr) } }

    #[inline]
    pub unsafe fn new_CppHeapPointerMember_ptr(member: *mut CppHeapPointerMember) -> Self {
        Self { base: SlotBase_CppHeapPointerSlot_u32_4::new(CppHeapPointerMember::storage_address(member)) }
    }
}

// An TrustedPointerSlot instance describes a 32-bit field ("slot") containing
// an TrustedPointerHandle, i.e. an index to an entry in a pointer table which
// contains the "real" pointer to the referenced HeapObject. These slots are
// used when the sandbox is enabled to securely reference HeapObjects outside
// of the sandbox.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerSlot {
    pub base: SlotBase_TrustedPointerSlot_u32_4,
    // The tag associated with this slot.
    pub tag_range_: TrustedPointerTagRange,
}

impl TrustedPointerSlot {
    #[inline]
    pub unsafe fn new(ptr: usize, tag_range: TrustedPointerTagRange) -> Self {
        Self { base: SlotBase_TrustedPointerSlot_u32_4::new(ptr), tag_range_: tag_range }
    }

    #[inline]
    pub unsafe fn new_BytecodeArray_12_12(member: *mut TrustedPointerMember_BytecodeArray_12_12) -> Self {
        Self {
            base: SlotBase_TrustedPointerSlot_u32_4::new(TrustedPointerMember_BytecodeArray_12_12::storage_address(
                member,
            )),
            tag_range_: TrustedPointerTagRange {
                first: kBytecodeArrayTrustedPointerTag,
                last: kBytecodeArrayTrustedPointerTag,
            },
        }
    }

    #[inline]
    pub unsafe fn new_Code_13_13(member: *mut CodePointerMember) -> Self {
        Self {
            base: SlotBase_TrustedPointerSlot_u32_4::new(CodePointerMember::storage_address(member)),
            tag_range_: TrustedPointerTagRange { first: 13, last: 13 },
        }
    }

    #[inline]
    pub unsafe fn new_RegExpData_7_7(member: *mut TrustedPointerMember_RegExpData_7_7) -> Self {
        Self {
            base: SlotBase_TrustedPointerSlot_u32_4::new(TrustedPointerMember_RegExpData_7_7::storage_address(member)),
            tag_range_: TrustedPointerTagRange {
                first: kRegExpDataTrustedPointerTag,
                last: kRegExpDataTrustedPointerTag,
            },
        }
    }

    #[inline]
    pub unsafe fn new_WasmDispatchTable_5_5(member: *mut TrustedPointerMember_WasmDispatchTable_5_5) -> Self {
        Self {
            base: SlotBase_TrustedPointerSlot_u32_4::new(TrustedPointerMember_WasmDispatchTable_5_5::storage_address(
                member,
            )),
            tag_range_: TrustedPointerTagRange {
                first: kWasmDispatchTableTrustedPointerTag,
                last: kWasmDispatchTableTrustedPointerTag,
            },
        }
    }

    #[inline]
    pub unsafe fn new_WasmInternalFunction_3_3(member: *mut TrustedPointerMember_WasmInternalFunction_3_3) -> Self {
        Self {
            base: SlotBase_TrustedPointerSlot_u32_4::new(
                TrustedPointerMember_WasmInternalFunction_3_3::storage_address(member),
            ),
            tag_range_: TrustedPointerTagRange { first: 3, last: 3 },
        }
    }

    #[inline]
    pub unsafe fn new_WasmSuspenderObject_6_6(member: *mut TrustedPointerMember_WasmSuspenderObject_6_6) -> Self {
        Self {
            base: SlotBase_TrustedPointerSlot_u32_4::new(
                TrustedPointerMember_WasmSuspenderObject_6_6::storage_address(member),
            ),
            tag_range_: TrustedPointerTagRange {
                first: kWasmSuspenderTrustedPointerTag,
                last: kWasmSuspenderTrustedPointerTag,
            },
        }
    }

    #[inline]
    pub unsafe fn new_WasmTrustedInstanceData_4_4(
        member: *mut TrustedPointerMember_WasmTrustedInstanceData_4_4,
    ) -> Self {
        Self {
            base: SlotBase_TrustedPointerSlot_u32_4::new(
                TrustedPointerMember_WasmTrustedInstanceData_4_4::storage_address(member),
            ),
            tag_range_: TrustedPointerTagRange {
                first: kWasmTrustedInstanceDataTrustedPointerTag,
                last: kWasmTrustedInstanceDataTrustedPointerTag,
            },
        }
    }

    #[inline]
    pub unsafe fn tag_range(self) -> TrustedPointerTagRange { self.tag_range_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteProtectedSlot_CompressedObjectSlot {
    pub base: CompressedObjectSlot,
    pub jit_allocation_: *mut WritableJitAllocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteProtectedSlot_ProtectedPointerSlot {
    pub base: ProtectedPointerSlot,
    pub jit_allocation_: *mut WritableJitAllocation,
}

impl WriteProtectedSlot_CompressedObjectSlot {
    #[inline]
    pub unsafe fn new(jit_allocation: *mut WritableJitAllocation, ptr: usize) -> Self {
        Self { base: CompressedObjectSlot::new(ptr), jit_allocation_: jit_allocation }
    }
}

impl WriteProtectedSlot_ProtectedPointerSlot {
    #[inline]
    pub unsafe fn new(jit_allocation: *mut WritableJitAllocation, ptr: usize) -> Self {
        Self { base: ProtectedPointerSlot::new(ptr), jit_allocation_: jit_allocation }
    }
}

impl WriteProtectedSlot_CompressedObjectSlot {
    #[inline]
    pub unsafe fn Relaxed_Load(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        self.base.Relaxed_Load_PtrComprCageBase(cage_base)
    }
}

impl WriteProtectedSlot_ProtectedPointerSlot {
    #[inline]
    pub unsafe fn Relaxed_Load(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        self.base.base.Relaxed_Load_PtrComprCageBase(cage_base)
    }
}
