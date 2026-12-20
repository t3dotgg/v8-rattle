// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/compressed-slots-inl.h, src/objects/compressed-slots.h

use crate::include::v8_internal::kNullAddress;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::common::globals::PtrComprCageBase;
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, TrustedSpaceCompressionScheme, V8HeapCompressionScheme};
use crate::src::objects::casting::{Cast_925b, Cast_HeapObject_Object_Tagged};
use crate::src::objects::slots::{
    SlotBase_AtomicSlot_u32_4, SlotBase_CompressedHeapObjectSlot_u32_4, SlotBase_CompressedMaybeObjectSlot_u32_4,
    SlotBase_CompressedObjectSlot_u32_4, SlotBase_InstructionStreamSlot_u32_4, SlotBase_OffHeapObjectSlot_u32_4,
    SlotBase_ProtectedMaybeObjectSlot_u32_4, SlotBase_ProtectedPointerSlot_u32_4,
};
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_HeapObjectReference, Tagged_Map, Tagged_MaybeObject, Tagged_Object,
};
use crate::src::objects::tagged_impl::TaggedImpl_0_u32;

impl CompressedObjectSlot {
    #[inline]
    pub unsafe fn contains_map_value(self, raw_value: usize) -> bool {
        let value = *self.base.location();
        value == raw_value as u32
    }

    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_Object {
        let value = *self.base.location();
        Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(value))
    }

    #[inline]
    pub unsafe fn load(self) -> Tagged_Object {
        let value = *self.base.location() as i32;
        Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(value as u32))
    }

    #[inline]
    pub unsafe fn load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = *self.base.location();
        Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(value))
    }

    #[inline]
    pub unsafe fn store(self, value: Tagged_Object) {
        *self.base.location() = V8HeapCompressionScheme::CompressObject(value.base.ptr());
    }

    #[inline]
    pub unsafe fn store_map(self, map: Tagged_Map) { self.store(Tagged_Object::new_TaggedImpl_1_usize(map.base.base)); }

    #[inline]
    pub unsafe fn Acquire_Load(self) -> Tagged_Object {
        let value = AsAtomic32::Acquire_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(value as u32))
    }

    #[inline]
    pub unsafe fn Relaxed_Load(self) -> Tagged_Object {
        let value = AsAtomic32::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(value as u32))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = AsAtomic32::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(value as u32))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_Raw(self) -> u32 { AsAtomic32::Relaxed_Load_u32(self.base.location()) }

    // static
    #[inline]
    pub unsafe fn RawToTagged(cage_base: PtrComprCageBase, raw: u32) -> Tagged_Object {
        Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(raw))
    }

    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_Object) {
        let ptr = V8HeapCompressionScheme::CompressObject(value.base.ptr());
        AsAtomic32::Relaxed_Store_u32(self.base.location(), ptr);
    }
}

impl CompressedMaybeObjectSlot {
    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_MaybeObject {
        let value = *self.base.location();
        Tagged_MaybeObject::new_usize(V8HeapCompressionScheme::DecompressTagged(value))
    }

    #[inline]
    pub unsafe fn load(self) -> Tagged_MaybeObject {
        let value = *self.base.location();
        Tagged_MaybeObject::new_usize(V8HeapCompressionScheme::DecompressTagged(value))
    }

    #[inline]
    pub unsafe fn load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_MaybeObject {
        let value = *self.base.location();
        Tagged_MaybeObject::new_usize(V8HeapCompressionScheme::DecompressTagged(value))
    }

    #[inline]
    pub unsafe fn store(self, value: Tagged_MaybeObject) {
        *self.base.location() = V8HeapCompressionScheme::CompressObject(value.base.ptr());
    }

    #[inline]
    pub unsafe fn Relaxed_Load(self, cage_base: PtrComprCageBase) -> Tagged_MaybeObject {
        let value = AsAtomic32::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_MaybeObject::new_usize(V8HeapCompressionScheme::DecompressTagged(value as u32))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_Raw(self) -> u32 { AsAtomic32::Relaxed_Load_u32(self.base.location()) }

    // static
    #[inline]
    pub unsafe fn RawToTagged(cage_base: PtrComprCageBase, raw: u32) -> Tagged_Object {
        Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(raw))
    }

    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_MaybeObject) {
        let ptr = V8HeapCompressionScheme::CompressObject(value.base.ptr());
        AsAtomic32::Relaxed_Store_u32(self.base.location(), ptr);
    }
}

impl CompressedHeapObjectSlot {
    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_HeapObjectReference {
        let value = *self.base.location();
        Cast_925b(
            Tagged_MaybeObject::new_usize(V8HeapCompressionScheme::DecompressTagged(value)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn store(self, value: Tagged_HeapObjectReference) {
        *self.base.location() = V8HeapCompressionScheme::CompressObject(value.base.ptr());
    }

    #[inline]
    pub unsafe fn ToHeapObject(self) -> Tagged_HeapObject {
        let value = *self.base.location();
        Cast_HeapObject_Object_Tagged(
            Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(value)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn StoreHeapObject(self, value: Tagged_HeapObject) {
        *self.base.location() = V8HeapCompressionScheme::CompressObject(value.base.ptr());
    }
}

impl OffHeapCompressedObjectSlotBase_5ebb {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Object {
        let value = *self.base.location();
        Tagged_Object::new_usize(TrustedSpaceCompressionScheme::DecompressTagged(value))
    }
}

impl OffHeapCompressedObjectSlotBase_9aca {
    #[inline]
    pub unsafe fn load(self) -> Tagged_MaybeObject {
        let value = *self.base.location();
        Tagged_MaybeObject::new_usize(TrustedSpaceCompressionScheme::DecompressTagged(value))
    }
}

impl OffHeapCompressedObjectSlotBase_0ecf {
    #[inline]
    pub unsafe fn load(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = *self.base.location();
        Tagged_Object::new_usize(ExternalCodeCompressionScheme::DecompressTagged(value))
    }
}

impl OffHeapCompressedObjectSlotBase_1e94 {
    #[inline]
    pub unsafe fn load(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = *self.base.location();
        Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(value))
    }
}

impl OffHeapCompressedObjectSlotBase_5ebb {
    #[inline]
    pub unsafe fn load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = *self.base.location();
        Tagged_Object::new_usize(TrustedSpaceCompressionScheme::DecompressTagged(value))
    }
}

impl OffHeapCompressedObjectSlotBase_9aca {
    #[inline]
    pub unsafe fn load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_MaybeObject {
        let value = *self.base.location();
        Tagged_MaybeObject::new_usize(TrustedSpaceCompressionScheme::DecompressTagged(value))
    }
}

impl OffHeapCompressedObjectSlotBase_1e94 {
    #[inline]
    pub unsafe fn store(self, value: Tagged_Object) {
        *self.base.location() = V8HeapCompressionScheme::CompressObject(value.base.ptr());
    }
}

impl OffHeapCompressedObjectSlotBase_5ebb {
    #[inline]
    pub unsafe fn store(self, value: Tagged_Object) {
        *self.base.location() = TrustedSpaceCompressionScheme::CompressObject(value.base.ptr());
    }
}

impl OffHeapCompressedObjectSlotBase_9aca {
    #[inline]
    pub unsafe fn store(self, value: Tagged_MaybeObject) {
        *self.base.location() = TrustedSpaceCompressionScheme::CompressObject(value.base.ptr());
    }
}

impl OffHeapCompressedObjectSlotBase_0ecf {
    #[inline]
    pub unsafe fn Relaxed_Load(self) -> Tagged_Object {
        let value = AsAtomic32::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(ExternalCodeCompressionScheme::DecompressTagged(value as u32))
    }
}

impl OffHeapCompressedObjectSlotBase_5ebb {
    #[inline]
    pub unsafe fn Relaxed_Load(self) -> Tagged_Object {
        let value = AsAtomic32::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(TrustedSpaceCompressionScheme::DecompressTagged(value as u32))
    }
}

impl OffHeapCompressedObjectSlotBase_9aca {
    #[inline]
    pub unsafe fn Relaxed_Load(self) -> Tagged_MaybeObject {
        let value = AsAtomic32::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_MaybeObject::new_usize(TrustedSpaceCompressionScheme::DecompressTagged(value as u32))
    }
}

impl OffHeapCompressedObjectSlotBase_0ecf {
    #[inline]
    pub unsafe fn Relaxed_Load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = AsAtomic32::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(ExternalCodeCompressionScheme::DecompressTagged(value as u32))
    }
}

impl OffHeapCompressedObjectSlotBase_1e94 {
    #[inline]
    pub unsafe fn Relaxed_Load(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = AsAtomic32::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(value as u32))
    }
}

impl OffHeapCompressedObjectSlotBase_5ebb {
    #[inline]
    pub unsafe fn Relaxed_Load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = AsAtomic32::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(TrustedSpaceCompressionScheme::DecompressTagged(value as u32))
    }
}

impl OffHeapCompressedObjectSlotBase_9aca {
    #[inline]
    pub unsafe fn Relaxed_Load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_MaybeObject {
        let value = AsAtomic32::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_MaybeObject::new_usize(TrustedSpaceCompressionScheme::DecompressTagged(value as u32))
    }
}

impl OffHeapCompressedObjectSlotBase_5ebb {
    #[inline]
    pub unsafe fn Acquire_Load(self) -> Tagged_Object {
        let value = AsAtomic32::Acquire_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(TrustedSpaceCompressionScheme::DecompressTagged(value as u32))
    }
}

impl OffHeapCompressedObjectSlotBase_1e94 {
    #[inline]
    pub unsafe fn Acquire_Load(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = AsAtomic32::Acquire_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(value as u32))
    }
}

impl OffHeapCompressedObjectSlotBase_0ecf {
    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_Object) {
        let ptr = ExternalCodeCompressionScheme::CompressObject(value.base.ptr());
        AsAtomic32::Relaxed_Store_u32(self.base.location(), ptr);
    }
}

impl OffHeapCompressedObjectSlotBase_1e94 {
    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_Object) {
        let ptr = V8HeapCompressionScheme::CompressObject(value.base.ptr());
        AsAtomic32::Relaxed_Store_u32(self.base.location(), ptr);
    }
}

impl OffHeapCompressedObjectSlotBase_5ebb {
    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_Object) {
        let ptr = TrustedSpaceCompressionScheme::CompressObject(value.base.ptr());
        AsAtomic32::Relaxed_Store_u32(self.base.location(), ptr);
    }
}

impl OffHeapCompressedObjectSlotBase_9aca {
    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_MaybeObject) {
        let ptr = TrustedSpaceCompressionScheme::CompressObject(value.base.ptr());
        AsAtomic32::Relaxed_Store_u32(self.base.location(), ptr);
    }
}

impl OffHeapCompressedObjectSlotBase_1e94 {
    #[inline]
    pub unsafe fn Release_Store(self, value: Tagged_Object) {
        let ptr = V8HeapCompressionScheme::CompressObject(value.base.ptr());
        AsAtomic32::Release_Store_u32(self.base.location(), ptr);
    }
}

// A CompressedObjectSlot instance describes a kTaggedSize-sized field ("slot")
// holding a compressed tagged pointer (smi or heap object).
// Its address() is the address of the slot.
// The slot's contents can be read and written using operator* and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedObjectSlot {
    pub base: SlotBase_CompressedObjectSlot_u32_4,
}

impl CompressedObjectSlot {
    pub const kCanBeWeak: bool = false;

    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase_CompressedObjectSlot_u32_4::new(ptr) } }

    #[inline]
    pub unsafe fn new_TaggedImpl_0_u32_ptr(member: *const TaggedImpl_0_u32) -> Self {
        Self { base: SlotBase_CompressedObjectSlot_u32_4::new(TaggedImpl_0_u32::ptr_location_const(member) as usize) }
    }

    #[inline]
    pub unsafe fn new_AtomicSlot(slot: SlotBase_AtomicSlot_u32_4) -> Self {
        Self { base: SlotBase_CompressedObjectSlot_u32_4::new(slot.address()) }
    }

    #[inline]
    pub unsafe fn new_CompressedMaybeObjectSlot(slot: SlotBase_CompressedMaybeObjectSlot_u32_4) -> Self {
        Self { base: SlotBase_CompressedObjectSlot_u32_4::new(slot.address()) }
    }
}

// A CompressedMaybeObjectSlot instance describes a kTaggedSize-sized field
// ("slot") holding a possibly-weak compressed tagged pointer
// (think: Tagged<MaybeObject>).
// Its address() is the address of the slot.
// The slot's contents can be read and written using operator* and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedMaybeObjectSlot {
    pub base: SlotBase_CompressedMaybeObjectSlot_u32_4,
}

impl CompressedMaybeObjectSlot {
    pub const kCanBeWeak: bool = true;

    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase_CompressedMaybeObjectSlot_u32_4::new(ptr) } }

    #[inline]
    pub unsafe fn new_TaggedImpl_0_u32_ptr(member: *const TaggedImpl_0_u32) -> Self {
        Self {
            base: SlotBase_CompressedMaybeObjectSlot_u32_4::new(TaggedImpl_0_u32::ptr_location_const(member) as usize),
        }
    }

    #[inline]
    pub unsafe fn new_CompressedHeapObjectSlot(slot: SlotBase_CompressedHeapObjectSlot_u32_4) -> Self {
        Self { base: SlotBase_CompressedMaybeObjectSlot_u32_4::new(slot.address()) }
    }

    #[inline]
    pub unsafe fn new_CompressedObjectSlot(slot: SlotBase_CompressedObjectSlot_u32_4) -> Self {
        Self { base: SlotBase_CompressedMaybeObjectSlot_u32_4::new(slot.address()) }
    }
}

// A CompressedHeapObjectSlot instance describes a kTaggedSize-sized field
// ("slot") holding a weak or strong compressed pointer to a heap object (think:
// Tagged<HeapObjectReference>).
// Its address() is the address of the slot.
// The slot's contents can be read and written using operator* and store().
// In case it is known that that slot contains a strong heap object pointer,
// ToHeapObject() can be used to retrieve that heap object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedHeapObjectSlot {
    pub base: SlotBase_CompressedHeapObjectSlot_u32_4,
}

impl CompressedHeapObjectSlot {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SlotBase_CompressedHeapObjectSlot_u32_4::new(kNullAddress) } }

    #[inline]
    pub unsafe fn new_CompressedMaybeObjectSlot(slot: SlotBase_CompressedMaybeObjectSlot_u32_4) -> Self {
        Self { base: SlotBase_CompressedHeapObjectSlot_u32_4::new(slot.address()) }
    }

    #[inline]
    pub unsafe fn new_CompressedObjectSlot(slot: SlotBase_CompressedObjectSlot_u32_4) -> Self {
        Self { base: SlotBase_CompressedHeapObjectSlot_u32_4::new(slot.address()) }
    }
}

// An OffHeapCompressedObjectSlot instance describes a kTaggedSize-sized field
// ("slot") holding a compressed tagged pointer (smi or heap object).
// Unlike CompressedObjectSlot, it does not assume that the slot is on the heap,
// and so does not provide an operator* with implicit Isolate* calculation.
// Its address() is the address of the slot.
// The slot's contents can be read and written using load() and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapCompressedObjectSlotBase_0ecf {
    pub base: SlotBase_InstructionStreamSlot_u32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapCompressedObjectSlotBase_1e94 {
    pub base: SlotBase_OffHeapObjectSlot_u32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapCompressedObjectSlotBase_5ebb {
    pub base: SlotBase_ProtectedPointerSlot_u32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapCompressedObjectSlotBase_9aca {
    pub base: SlotBase_ProtectedMaybeObjectSlot_u32_4,
}

impl OffHeapCompressedObjectSlotBase_0ecf {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase_InstructionStreamSlot_u32_4::new(ptr) } }
}

impl OffHeapCompressedObjectSlotBase_1e94 {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase_OffHeapObjectSlot_u32_4::new(ptr) } }
}

impl OffHeapCompressedObjectSlotBase_5ebb {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase_ProtectedPointerSlot_u32_4::new(ptr) } }
}

impl OffHeapCompressedObjectSlotBase_9aca {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase_ProtectedMaybeObjectSlot_u32_4::new(ptr) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStreamSlot {
    pub base: OffHeapCompressedObjectSlotBase_0ecf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapObjectSlot {
    pub base: OffHeapCompressedObjectSlotBase_1e94,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedPointerSlot {
    pub base: OffHeapCompressedObjectSlotBase_5ebb,
}

impl InstructionStreamSlot {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: OffHeapCompressedObjectSlotBase_0ecf::new(ptr) } }
}

impl ProtectedPointerSlot {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: OffHeapCompressedObjectSlotBase_5ebb::new(ptr) } }
}

impl OffHeapObjectSlot {
    #[inline]
    pub unsafe fn new(ptr: *const u32) -> Self {
        Self { base: OffHeapCompressedObjectSlotBase_1e94::new(ptr as usize) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedMaybeObjectSlot {
    pub base: OffHeapCompressedObjectSlotBase_9aca,
}

impl ProtectedMaybeObjectSlot {
    pub const kCanBeWeak: bool = true;

    #[inline]
    pub unsafe fn new() -> Self { Self { base: OffHeapCompressedObjectSlotBase_9aca::new(kNullAddress) } }

    #[inline]
    pub unsafe fn new_usize(ptr: usize) -> Self { Self { base: OffHeapCompressedObjectSlotBase_9aca::new(ptr) } }
}
