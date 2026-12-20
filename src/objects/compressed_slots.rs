// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/compressed-slots-inl.h, src/objects/compressed-slots.h

use crate::include::v8_internal::kNullAddress;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::common::globals::PtrComprCageBase;
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_e3679};
use crate::src::objects::map::Map;
use crate::src::objects::slots::{
    SlotBase, SlotBase_CompressedHeapObjectSlot_u32_4, SlotBase_CompressedMaybeObjectSlot_u32_4,
    SlotBase_CompressedObjectSlot_u32_4,
};
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_HeapObjectReference, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{HeapObjectReference, MaybeObject};

impl CompressedObjectSlot {
    /// Compares memory representation of a value stored in the slot with given
    /// raw value without decompression.
    #[inline]
    pub unsafe fn contains_map_value(self, raw_value: usize) -> bool {
        let value = *self.base.location();
        value == raw_value as u32
    }

    /// TODO(leszeks): Consider deprecating the operator* load, and always pass the
    /// Isolate.
    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_Object {
        let value = *self.base.location();
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(value))
    }

    /// TODO(saelo): it would be nice if we could have two load variants: one that
    /// takes no arguments (which should normally be used), and one that takes an
    /// Isolate* or an IsolateForSandbox to be compatible with the
    /// TrustedPointerSlot. Then, all slots that contain HeapObject references
    /// would have at least a `load(isolate)` variant, and so could that could be
    /// used in cases where only the slots content matters.
    #[inline]
    pub unsafe fn load(self) -> Tagged_Object {
        let value = *self.base.location() as i32;
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
            value as u32,
        ))
    }

    #[inline]
    pub unsafe fn load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = *self.base.location();
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(value))
    }

    #[inline]
    pub unsafe fn store(self, value: Tagged_Object) {
        *self.base.location() = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(value.base.ptr());
    }

    #[inline]
    pub unsafe fn store_map(self, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        // Simply forward to store because map packing is not supported with pointer
        // compression.
        self.store(Tagged_Object::new_TaggedImpl_1_usize(map.base.base));
    }

    #[inline]
    pub unsafe fn Acquire_Load(self) -> Tagged_Object {
        let value = AsAtomicImpl::<i32>::Acquire_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
            value as u32,
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_Load(self) -> Tagged_Object {
        let value = AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
            value as u32,
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
            value as u32,
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_Raw(self) -> u32 { AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) }

    #[inline]
    pub unsafe fn RawToTagged(cage_base: PtrComprCageBase, raw: u32) -> Tagged_Object {
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(raw))
    }

    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_Object) {
        let ptr = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(value.base.ptr());
        AsAtomicImpl::<i32>::Relaxed_Store_u32(self.base.location(), ptr);
    }
}

impl CompressedMaybeObjectSlot {
    //
    // CompressedMaybeObjectSlot implementation.
    //

    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_MaybeObject {
        let value = *self.base.location();
        Tagged_MaybeObject::internal_new_usize_ac83d(
            V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(value),
        )
    }

    #[inline]
    pub unsafe fn load(self) -> Tagged_MaybeObject {
        let value = *self.base.location();
        Tagged_MaybeObject::internal_new_usize_ac83d(
            V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(value),
        )
    }

    #[inline]
    pub unsafe fn load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_MaybeObject {
        let value = *self.base.location();
        Tagged_MaybeObject::internal_new_usize_ac83d(
            V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(value),
        )
    }

    #[inline]
    pub unsafe fn store(self, value: Tagged_MaybeObject) {
        *self.base.location() = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(value.base.ptr());
    }

    #[inline]
    pub unsafe fn Relaxed_Load(self, cage_base: PtrComprCageBase) -> Tagged_MaybeObject {
        let value = AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_MaybeObject::internal_new_usize_ac83d(
            V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(value as u32),
        )
    }

    #[inline]
    pub unsafe fn Relaxed_Load_Raw(self) -> u32 { AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) }

    #[inline]
    pub unsafe fn RawToTagged(cage_base: PtrComprCageBase, raw: u32) -> Tagged_Object {
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(raw))
    }

    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_MaybeObject) {
        let ptr = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(value.base.ptr());
        AsAtomicImpl::<i32>::Relaxed_Store_u32(self.base.location(), ptr);
    }
}

impl CompressedHeapObjectSlot {
    //
    // CompressedHeapObjectSlot implementation.
    //

    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_HeapObjectReference {
        let value = *self.base.location();
        internal_Cast_T_SourceLocation_520_e3679::<MaybeObject, HeapObjectReference>(
            Tagged_MaybeObject::internal_new_usize_ac83d(
                V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(value),
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn store(self, value: Tagged_HeapObjectReference) {
        *self.base.location() = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(value.base.ptr());
    }

    #[inline]
    pub unsafe fn ToHeapObject(self) -> Tagged_HeapObject {
        let value = *self.base.location();
        Cast_HeapObject_Object_Tagged(
            Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
                value,
            )),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn StoreHeapObject(self, value: Tagged_HeapObject) {
        *self.base.location() = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(value.base.ptr());
    }
}

impl OffHeapCompressedObjectSlotBase_5ebb {
    //
    // OffHeapCompressedObjectSlot/OffHeapCompressedMaybeObjectSlot implementation.
    //

    #[inline]
    pub unsafe fn internal_load_const_7596f(self) -> Tagged_Object {
        let value = *self.base.location();
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<TrustedCage>::internal_DecompressTagged_u32_72e3b(value))
    }

    #[inline]
    pub unsafe fn internal_load_PtrComprCageBase_const_fc9b1(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = *self.base.location();
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<TrustedCage>::internal_DecompressTagged_u32_72e3b(value))
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_f2243(self) -> Tagged_Object {
        let value = AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<TrustedCage>::internal_DecompressTagged_u32_72e3b(
            value as u32,
        ))
    }

    /// TODO(saelo): same as in CompressedObjectSlot, consider removing the load
    /// variant with a PtrComprCageBase but instead adding one with an isolate
    /// parameter that simply forwards the parameterless variant.
    #[inline]
    pub unsafe fn internal_Relaxed_Load_PtrComprCageBase_const_19f4e(
        self,
        cage_base: PtrComprCageBase,
    ) -> Tagged_Object {
        let value = AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<TrustedCage>::internal_DecompressTagged_u32_72e3b(
            value as u32,
        ))
    }

    #[inline]
    pub unsafe fn Acquire_Load(self) -> Tagged_Object {
        let value = AsAtomicImpl::<i32>::Acquire_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<TrustedCage>::internal_DecompressTagged_u32_72e3b(
            value as u32,
        ))
    }
}

impl OffHeapCompressedObjectSlotBase_9aca {
    #[inline]
    pub unsafe fn internal_load_const_fedb2(self) -> Tagged_MaybeObject {
        let value = *self.base.location();
        Tagged_MaybeObject::internal_new_usize_ac83d(
            V8HeapCompressionSchemeImpl::<TrustedCage>::internal_DecompressTagged_u32_72e3b(value),
        )
    }

    #[inline]
    pub unsafe fn internal_load_PtrComprCageBase_const_5d5b3(self, cage_base: PtrComprCageBase) -> Tagged_MaybeObject {
        let value = *self.base.location();
        Tagged_MaybeObject::internal_new_usize_ac83d(
            V8HeapCompressionSchemeImpl::<TrustedCage>::internal_DecompressTagged_u32_72e3b(value),
        )
    }

    #[inline]
    pub unsafe fn store_Tagged_MaybeObject(self, value: Tagged_MaybeObject) {
        *self.base.location() = V8HeapCompressionSchemeImpl::<TrustedCage>::CompressObject(value.base.ptr());
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_c706d(self) -> Tagged_MaybeObject {
        let value = AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_MaybeObject::internal_new_usize_ac83d(
            V8HeapCompressionSchemeImpl::<TrustedCage>::internal_DecompressTagged_u32_72e3b(value as u32),
        )
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_PtrComprCageBase_const_8c6eb(
        self,
        cage_base: PtrComprCageBase,
    ) -> Tagged_MaybeObject {
        let value = AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_MaybeObject::internal_new_usize_ac83d(
            V8HeapCompressionSchemeImpl::<TrustedCage>::internal_DecompressTagged_u32_72e3b(value as u32),
        )
    }

    #[inline]
    pub unsafe fn Relaxed_Store_Tagged_MaybeObject(self, value: Tagged_MaybeObject) {
        let ptr = V8HeapCompressionSchemeImpl::<TrustedCage>::CompressObject(value.base.ptr());
        AsAtomicImpl::<i32>::Relaxed_Store_u32(self.base.location(), ptr);
    }
}

impl OffHeapCompressedObjectSlotBase_0ecf {
    #[inline]
    pub unsafe fn internal_load_PtrComprCageBase_const_d5823(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = *self.base.location();
        Tagged_Object::new_usize(ExternalCodeCompressionScheme::DecompressTagged(value))
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_const_5318d(self) -> Tagged_Object {
        let value = AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(ExternalCodeCompressionScheme::DecompressTagged(value as u32))
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_PtrComprCageBase_const_33f78(
        self,
        cage_base: PtrComprCageBase,
    ) -> Tagged_Object {
        let value = AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(ExternalCodeCompressionScheme::DecompressTagged(value as u32))
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Store_Tagged_Object_const_2755c(self, value: Tagged_Object) {
        let ptr = ExternalCodeCompressionScheme::CompressObject(value.base.ptr());
        AsAtomicImpl::<i32>::Relaxed_Store_u32(self.base.location(), ptr);
    }
}

impl OffHeapCompressedObjectSlotBase_1e94 {
    #[inline]
    pub unsafe fn internal_load_PtrComprCageBase_const_df077(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = *self.base.location();
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(value))
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_PtrComprCageBase_const_90543(
        self,
        cage_base: PtrComprCageBase,
    ) -> Tagged_Object {
        let value = AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
            value as u32,
        ))
    }

    #[inline]
    pub unsafe fn Acquire_Load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        let value = AsAtomicImpl::<i32>::Acquire_Load_u32(self.base.location()) as i32;
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
            value as u32,
        ))
    }

    #[inline]
    pub unsafe fn Release_Store(self, value: Tagged_Object) {
        let ptr = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(value.base.ptr());
        AsAtomicImpl::<i32>::Release_Store_u32(self.base.location(), ptr);
    }
}

impl<T: Copy>
    OffHeapCompressedObjectSlotBase<
        V8HeapCompressionSchemeImpl<T>,
        Tagged_Object,
        OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<T>>,
    >
{
    #[inline]
    pub unsafe fn store(self, value: Tagged_Object) {
        *self.base.location() = V8HeapCompressionSchemeImpl::<T>::CompressObject(value.base.ptr());
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Store_Tagged_Object_const_7abbf(self, value: Tagged_Object) {
        let ptr = V8HeapCompressionSchemeImpl::<T>::CompressObject(value.base.ptr());
        AsAtomicImpl::<i32>::Relaxed_Store_u32(self.base.location(), ptr);
    }
}

/// A CompressedObjectSlot instance describes a kTaggedSize-sized field ("slot")
/// holding a compressed tagged pointer (smi or heap object).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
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
    pub unsafe fn new_TaggedImpl_0_u32_ptr(member: *const TaggedImpl<0, u32>) -> Self {
        Self {
            base: SlotBase_CompressedObjectSlot_u32_4::new(TaggedImpl::<0, u32>::ptr_location_const(member) as usize),
        }
    }

    #[inline]
    pub unsafe fn new_T<T: Copy>(slot: SlotBase<T, u32, 4>) -> Self {
        Self { base: SlotBase_CompressedObjectSlot_u32_4::new(slot.address()) }
    }
}

/// A CompressedMaybeObjectSlot instance describes a kTaggedSize-sized field
/// ("slot") holding a possibly-weak compressed tagged pointer
/// (think: Tagged<MaybeObject>).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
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
    pub unsafe fn new_TaggedImpl_0_u32_ptr(member: *const TaggedImpl<0, u32>) -> Self {
        Self {
            base: SlotBase_CompressedMaybeObjectSlot_u32_4::new(
                TaggedImpl::<0, u32>::ptr_location_const(member) as usize
            ),
        }
    }

    #[inline]
    pub unsafe fn new_T<T: Copy>(slot: SlotBase<T, u32, 4>) -> Self {
        Self { base: SlotBase_CompressedMaybeObjectSlot_u32_4::new(slot.address()) }
    }
}

/// A CompressedHeapObjectSlot instance describes a kTaggedSize-sized field
/// ("slot") holding a weak or strong compressed pointer to a heap object (think:
/// Tagged<HeapObjectReference>).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
/// In case it is known that that slot contains a strong heap object pointer,
/// ToHeapObject() can be used to retrieve that heap object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedHeapObjectSlot {
    pub base: SlotBase_CompressedHeapObjectSlot_u32_4,
}

impl CompressedHeapObjectSlot {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SlotBase_CompressedHeapObjectSlot_u32_4::new(kNullAddress) } }

    #[inline]
    pub unsafe fn new_T<T: Copy>(slot: SlotBase<T, u32, 4>) -> Self {
        Self { base: SlotBase_CompressedHeapObjectSlot_u32_4::new(slot.address()) }
    }
}

/// An OffHeapCompressedObjectSlot instance describes a kTaggedSize-sized field
/// ("slot") holding a compressed tagged pointer (smi or heap object).
/// Unlike CompressedObjectSlot, it does not assume that the slot is on the heap,
/// and so does not provide an operator* with implicit Isolate* calculation.
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using load() and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapCompressedObjectSlotBase<CompressionScheme, TObject, Subclass> {
    pub base: SlotBase<Subclass, u32, 4>,
    pub _of: std::marker::PhantomData<(CompressionScheme, TObject, Subclass)>,
}

pub type OffHeapCompressedObjectSlotBase_0ecf = OffHeapCompressedObjectSlotBase<
    ExternalCodeCompressionScheme,
    Tagged_Object,
    OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
>;

pub type OffHeapCompressedObjectSlotBase_1e94 = OffHeapCompressedObjectSlotBase<
    V8HeapCompressionSchemeImpl<MainCage>,
    Tagged_Object,
    OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
>;

pub type OffHeapCompressedObjectSlotBase_5ebb = OffHeapCompressedObjectSlotBase<
    V8HeapCompressionSchemeImpl<TrustedCage>,
    Tagged_Object,
    OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
>;

pub type OffHeapCompressedObjectSlotBase_9aca = OffHeapCompressedObjectSlotBase<
    V8HeapCompressionSchemeImpl<TrustedCage>,
    Tagged_MaybeObject,
    ProtectedMaybeObjectSlot,
>;

impl<CompressionScheme: Copy, TObject: Copy, Subclass: Copy>
    OffHeapCompressedObjectSlotBase<CompressionScheme, TObject, Subclass>
{
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self {
        Self { base: SlotBase::<Subclass, u32, 4>::new(ptr), _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapCompressedObjectSlot<CompressionScheme> {
    pub base: OffHeapCompressedObjectSlotBase<
        CompressionScheme,
        Tagged_Object,
        OffHeapCompressedObjectSlot<CompressionScheme>,
    >,
    pub _of: std::marker::PhantomData<CompressionScheme>,
}

impl<CompressionScheme: Copy> OffHeapCompressedObjectSlot<CompressionScheme> {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self {
        Self {
            base: OffHeapCompressedObjectSlotBase::<
                CompressionScheme,
                Tagged_Object,
                OffHeapCompressedObjectSlot<CompressionScheme>,
            >::new(ptr),
            _of: std::marker::PhantomData,
        }
    }
}

impl OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>> {
    #[inline]
    pub unsafe fn new_u32_ptr(ptr: *const u32) -> Self {
        Self { base: OffHeapCompressedObjectSlotBase_1e94::new(ptr as usize), _of: std::marker::PhantomData }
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
