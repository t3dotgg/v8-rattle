// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/slots-inl.h, src/objects/slots.h

use crate::include::v8_internal::{
    ExternalPointerTag, TagRange, kNullAddress, kNullCppHeapPointerHandle, kNullExternalPointerHandle,
    kNullTrustedPointerHandle,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::fill_n::fill_n_T_usize_T_67;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::memory::{base_ReadUnalignedValue_usize_28_77a81, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{PtrComprCageBase, kRelaxedStore};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_e3679};
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot,
    ProtectedMaybeObjectSlot,
};
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_HeapObjectReference, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{HeapObjectReference, MaybeObject};
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::external_pointer::{internal_ExternalPointerMember_231d9, internal_ExternalPointerMember_b9afb};
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::utils::memcopy::Relaxed_Memset_u32;
use rt::offset_of;

impl FullObjectSlot {
    // Include the non-inl header before the rest of the headers.

    //
    // FullObjectSlot implementation.
    //

    #[inline]
    pub unsafe fn new_TaggedImpl_1_usize_ptr(object: *mut TaggedImpl<1, usize>) -> Self {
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
        Tagged_Object::new_usize(AsAtomicImpl::<isize>::Relaxed_Load_usize(self.base.location()))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_Object {
        self.Relaxed_Load()
    }

    #[inline]
    pub unsafe fn Relaxed_Load_Raw(self) -> usize { AsAtomicImpl::<isize>::Relaxed_Load_usize(self.base.location()) }

    #[inline]
    pub unsafe fn RawToTagged(cage_base: PtrComprCageBase, raw: usize) -> Tagged_Object {
        Tagged_Object::new_usize(raw)
    }

    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_Object) {
        AsAtomicImpl::<isize>::Relaxed_Store_usize(self.base.location(), value.base.ptr());
    }

    #[inline]
    pub unsafe fn Relaxed_CompareAndSwap(self, old: Tagged_Object, target: Tagged_Object) -> Tagged_Object {
        let result = AsAtomicImpl::<isize>::Relaxed_CompareAndSwap_usize(
            self.base.location(),
            old.base.ptr(),
            target.base.ptr(),
        );
        Tagged_Object::new_usize(result)
    }
}

impl FullMaybeObjectSlot {
    //
    // FullMaybeObjectSlot implementation.
    //

    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::internal_new_usize_ac83d(*self.base.location())
    }

    #[inline]
    pub unsafe fn store(self, value: Tagged_MaybeObject) { *self.base.location() = value.base.ptr(); }

    #[inline]
    pub unsafe fn Relaxed_Load(self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::internal_new_usize_ac83d(AsAtomicImpl::<isize>::Relaxed_Load_usize(self.base.location()))
    }

    #[inline]
    pub unsafe fn Relaxed_Load_PtrComprCageBase(self, cage_base: PtrComprCageBase) -> Tagged_MaybeObject {
        self.Relaxed_Load()
    }

    #[inline]
    pub unsafe fn Relaxed_Load_Raw(self) -> usize { AsAtomicImpl::<isize>::Relaxed_Load_usize(self.base.location()) }

    #[inline]
    pub unsafe fn RawToTagged(cage_base: PtrComprCageBase, raw: usize) -> Tagged_Object {
        Tagged_Object::new_usize(raw)
    }

    #[inline]
    pub unsafe fn Relaxed_Store(self, value: Tagged_MaybeObject) {
        AsAtomicImpl::<isize>::Relaxed_Store_usize(self.base.location(), value.base.ptr());
    }
}

impl FullHeapObjectSlot {
    //
    // FullHeapObjectSlot implementation.
    //

    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_HeapObjectReference {
        internal_Cast_T_SourceLocation_520_e3679::<MaybeObject, HeapObjectReference>(
            Tagged_MaybeObject::internal_new_usize_ac83d(*self.base.location()),
            SourceLocation::CurrentIfDebug(),
        )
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
        let table = IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, TagRange::new(tag));
        let handle = ExternalPointerTable::AllocateAndInitializeEntry(
            table,
            IsolateForSandbox::GetExternalPointerTableSpaceFor(&raw mut isolate, TagRange::new(tag), host.address()),
            value,
            tag,
        );
        // Use a Release_Store to ensure that the store of the pointer into the
        // table is not reordered after the store of the handle. Otherwise, other
        // threads may access an uninitialized table entry and crash.
        (*this).Release_StoreHandle(handle);
    }

    /// When pointer compression is enabled, the slot stores a handle to an entry
    /// in an ExternalPointerTable. These methods allow access to the underlying
    /// handle while the load/store methods below resolve the handle to the real
    /// pointer. Handles should generally be accessed atomically as they may be
    /// accessed from other threads, for example GC marking threads.
    #[inline]
    pub unsafe fn Relaxed_LoadHandle(self) -> u32 { AsAtomicImpl::<i32>::Relaxed_Load_u32(self.handle_location()) }

    #[inline]
    pub unsafe fn Relaxed_StoreHandle(self, handle: u32) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(self.handle_location(), handle);
    }

    #[inline]
    pub unsafe fn Release_StoreHandle(self, handle: u32) {
        AsAtomicImpl::<i32>::Release_Store_u32(self.handle_location(), handle);
    }

    #[inline]
    pub unsafe fn load(this: *mut Self, mut isolate: IsolateForSandbox) -> usize {
        let table = IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, (*this).tag_range_)
            as *const ExternalPointerTable;
        let handle = (*this).Relaxed_LoadHandle();
        ExternalPointerTable::Get(table, handle, (*this).tag_range_)
    }

    /// Loads tag value from the external pointer table.
    #[inline]
    pub unsafe fn load_tag(this: *mut Self, mut isolate: IsolateForSandbox) -> ExternalPointerTag {
        let table = IsolateForSandbox::GetExternalPointerTableFor(&raw mut isolate, (*this).tag_range_)
            as *const ExternalPointerTable;
        let handle = (*this).Relaxed_LoadHandle();
        ExternalPointerTable::GetTag(table, handle)
    }

    /// The ReadOnlySerializer replaces the RawContent in-place.
    #[inline]
    pub unsafe fn ReplaceContentWithIndexForSerialization(
        this: *mut Self,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        index: u32,
    ) {
        (*this).Relaxed_StoreHandle(index);
    }

    #[inline]
    pub unsafe fn GetContentAsIndexAfterDeserialization(
        this: *mut Self,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> u32 {
        (*this).Relaxed_LoadHandle()
    }
}

impl CppHeapPointerSlot {
    /// When V8 runs with pointer compression, the slots here store a handle to an
    /// entry in a dedicated CppHeapPointerTable that is only used for CppHeap
    /// references. These methods allow access to the underlying handle while the
    /// load/store methods below resolve the handle to the real pointer. Handles
    /// should generally be accessed atomically as they may be accessed from other
    /// threads, for example GC marking threads.
    #[inline]
    pub unsafe fn Relaxed_LoadHandle(self) -> u32 { AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) }

    #[inline]
    pub unsafe fn Release_StoreHandle(self, handle: u32) {
        AsAtomicImpl::<i32>::Release_Store_u32(self.base.location(), handle);
    }

    #[inline]
    pub unsafe fn Relaxed_StoreHandle(self, handle: u32) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(self.base.location(), handle);
    }

    #[inline]
    pub unsafe fn init(self) {
        AsAtomicImpl::<i32>::Release_Store_u32(self.base.location(), kNullCppHeapPointerHandle);
    }
}

impl TrustedPointerSlot {
    /// Even though only HeapObjects can be stored into an TrustedPointerSlot,
    /// these slots can be empty (containing kNullTrustedPointerHandle), in which
    /// case load() will return Smi::zero().
    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Object {
        Self::Relaxed_Load(this, isolate)
    }

    #[inline]
    pub unsafe fn store(self, value: internal_Tagged_c3d49<ExposedTrustedObject, Tagged_HeapObject>) {
        self.Release_Store(value);
    }

    /// Load the value of this slot.
    /// The isolate parameter is required unless using the kCodeTag tag, as these
    /// object use a different pointer table.
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Object {
        let handle = (*this).Relaxed_LoadHandle();
        (*this).ResolveHandle_0(handle, isolate)
    }

    #[inline]
    pub unsafe fn Relaxed_Load_AllowUnpublished(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Object {
        let handle = (*this).Relaxed_LoadHandle();
        Self::ResolveHandle_1(this, handle, isolate)
    }

    #[inline]
    pub unsafe fn Release_Store(self, value: internal_Tagged_c3d49<ExposedTrustedObject, Tagged_HeapObject>) {
        let handle = HeapObject::ReadField::<u32>(
            value.op_arrow() as *const HeapObject,
            offset_of!(ExposedTrustedObject, self_trusted_pointer_),
        );
        self.Release_StoreHandle(handle);
    }

    #[inline]
    pub unsafe fn Relaxed_LoadHandle(self) -> u32 { AsAtomicImpl::<i32>::Relaxed_Load_u32(self.base.location()) }

    #[inline]
    pub unsafe fn Relaxed_StoreHandle(self, handle: u32) {
        AsAtomicImpl::<i32>::Relaxed_Store_u32(self.base.location(), handle);
    }

    #[inline]
    pub unsafe fn Release_StoreHandle(self, handle: u32) {
        AsAtomicImpl::<i32>::Release_Store_u32(self.base.location(), handle);
    }

    /// Whether this slot is empty, i.e. contains a null handle.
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

    /// Retrieve the object referenced through the given trusted pointer handle
    /// from the trusted pointer table.
    #[inline]
    pub unsafe fn ResolveTrustedPointerHandle_1(
        this: *const Self,
        handle: u32,
        mut isolate: IsolateForSandbox,
    ) -> Tagged_Object {
        let table = IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, (*this).tag_range_)
            as *const TrustedPointerTable;
        Tagged_Object::new_usize(TrustedPointerTable::GetMaybeUnpublished(table, handle, (*this).tag_range_))
    }

    #[inline]
    pub unsafe fn ResolveTrustedPointerHandle_0(self, handle: u32, mut isolate: IsolateForSandbox) -> Tagged_Object {
        let table = IsolateForSandbox::GetTrustedPointerTableFor(&raw mut isolate, self.tag_range_)
            as *const TrustedPointerTable;
        Tagged_Object::new_usize(TrustedPointerTable::Get(table, handle, self.tag_range_))
    }
}

impl WriteProtectedSlot<CompressedObjectSlot> {
    #[inline]
    pub unsafe fn internal_Relaxed_Store_Tagged_Object_const_14fc8(self, value: Tagged_Object) {
        WritableJitAllocation::WriteHeaderSlot_Object(
            self.jit_allocation_,
            self.base.base.address(),
            value,
            kRelaxedStore,
        );
    }

    #[inline]
    pub unsafe fn internal_new_WritableJitAllocation_ref_usize_fefad(
        jit_allocation: *mut WritableJitAllocation,
        ptr: usize,
    ) -> Self {
        Self { base: CompressedObjectSlot::new(ptr), jit_allocation_: jit_allocation }
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_PtrComprCageBase_const_15fa0(
        self,
        cage_base: PtrComprCageBase,
    ) -> Tagged_Object {
        self.base.Relaxed_Load_PtrComprCageBase(cage_base)
    }
}

impl WriteProtectedSlot_ProtectedPointerSlot {
    #[inline]
    pub unsafe fn internal_Relaxed_Store_Tagged_Object_const_1700b(self, value: Tagged_Object) {
        WritableJitAllocation::WriteHeaderSlot_Object(
            self.jit_allocation_,
            self.base.base.base.address(),
            value,
            kRelaxedStore,
        );
    }

    #[inline]
    pub unsafe fn internal_new_WritableJitAllocation_ref_usize_1e451(
        jit_allocation: *mut WritableJitAllocation,
        ptr: usize,
    ) -> Self {
        Self {
            base: OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<TrustedCage>>::new(ptr),
            jit_allocation_: jit_allocation,
        }
    }

    #[inline]
    pub unsafe fn internal_Relaxed_Load_PtrComprCageBase_const_821d5(
        self,
        cage_base: PtrComprCageBase,
    ) -> Tagged_Object {
        self.base.base.internal_Relaxed_Load_PtrComprCageBase_const_19f4e(cage_base)
    }
}

/// Fills `start` with `count` `value`s.
#[inline]
pub unsafe fn MemsetTagged(start: *mut u32, value: Tagged_MaybeObject, count: usize) {
    // CompressAny since many callers pass values which are not valid objects.
    let raw_value = V8HeapCompressionSchemeImpl::<MainCage>::CompressAny(value.base.ptr());
    fill_n_T_usize_T_67::<u32>(start, count, &raw const raw_value);
}

/// Fills `start` with `count` `value`s using relaxed atomic stores.
#[inline]
pub unsafe fn Relaxed_MemsetTagged(start: *mut u32, value: Tagged_MaybeObject, count: usize) {
    // CompressAny since many callers pass values which are not valid objects.
    let raw_value = V8HeapCompressionSchemeImpl::<MainCage>::CompressAny(value.base.ptr());
    Relaxed_Memset_u32(start, raw_value, count);
}

/// Fills `start` with `count` `value`s.
#[inline]
pub unsafe fn MemsetTagged_T<T: Copy>(start: SlotBase<T, u32, 4>, value: Tagged_MaybeObject, count: usize) {
    MemsetTagged(start.location(), value, count);
}

/// Fills `start` with `count` `value`s using relaxed atomic stores.
#[inline]
pub unsafe fn Relaxed_MemsetTagged_CompressedObjectSlot(
    start: SlotBase_CompressedObjectSlot_u32_4,
    value: Tagged_MaybeObject,
    count: usize,
) {
    Relaxed_MemsetTagged(start.location(), value, count);
}

/// Fills `start` with `count` `value`s.
#[inline]
pub unsafe fn MemsetPointer(start: FullObjectSlot, value: Tagged_Object, count: usize) {
    fill_n_T_usize_T_67::<usize>(start.base.location(), count, &value.base.ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase<Subclass, Data, const SlotDataAlignment: usize> {
    /// This field usually describes an on-heap address (a slot within an object),
    /// so its type should not be a pointer to another C++ wrapper class.
    /// Type safety is provided by well-defined conversion operations.
    pub ptr_: usize,
    pub _of: std::marker::PhantomData<(Subclass, Data)>,
}

pub type SlotBase_AtomicSlot_u32_4 = SlotBase<AtomicSlot, u32, 4>;

pub type SlotBase_CompressedHeapObjectSlot_u32_4 = SlotBase<CompressedHeapObjectSlot, u32, 4>;

pub type SlotBase_CompressedMaybeObjectSlot_u32_4 = SlotBase<CompressedMaybeObjectSlot, u32, 4>;

pub type SlotBase_CompressedObjectSlot_u32_4 = SlotBase<CompressedObjectSlot, u32, 4>;

pub type SlotBase_CppHeapPointerSlot_u32_4 = SlotBase<CppHeapPointerSlot, u32, 4>;

pub type SlotBase_EmbedderDataSlot_usize_4 = SlotBase<EmbedderDataSlot, usize, 4>;

pub type SlotBase_ExternalPointerSlot_u32_4 = SlotBase<ExternalPointerSlot, u32, 4>;

pub type SlotBase_FullHeapObjectSlot_usize_8 = SlotBase<FullHeapObjectSlot, usize, 8>;

pub type SlotBase_FullMaybeObjectSlot_usize_8 = SlotBase<FullMaybeObjectSlot, usize, 8>;

pub type SlotBase_FullObjectSlot_usize_8 = SlotBase<FullObjectSlot, usize, 8>;

pub type SlotBase_ProtectedMaybeObjectSlot_u32_4 = SlotBase<ProtectedMaybeObjectSlot, u32, 4>;

pub type SlotBase_InstructionStreamSlot_u32_4 =
    SlotBase<OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>, u32, 4>;

pub type SlotBase_OffHeapObjectSlot_u32_4 =
    SlotBase<OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>, u32, 4>;

pub type SlotBase_ProtectedPointerSlot_u32_4 =
    SlotBase<OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>, u32, 4>;

pub type SlotBase_TrustedPointerSlot_u32_4 = SlotBase<TrustedPointerSlot, u32, 4>;

pub type SlotBase_UnalignedSlot_f64_f64_1 = SlotBase<UnalignedSlot<f64>, f64, 1>;

pub type SlotBase_UnalignedSlot_f32_f32_1 = SlotBase<UnalignedSlot<f32>, f32, 1>;

pub type SlotBase_UnalignedSlot_i32_i32_1 = SlotBase<UnalignedSlot<i32>, i32, 1>;

pub type SlotBase_UnalignedSlot_isize_isize_1 = SlotBase<UnalignedSlot<isize>, isize, 1>;

pub type SlotBase_UnalignedSlot_i16_i16_1 = SlotBase<UnalignedSlot<i16>, i16, 1>;

pub type SlotBase_UnalignedSlot_i8_i8_1 = SlotBase<UnalignedSlot<i8>, i8, 1>;

pub type SlotBase_UnalignedSlot_u8_u8_1 = SlotBase<UnalignedSlot<u8>, u8, 1>;

pub type SlotBase_UnalignedSlot_u32_u32_1 = SlotBase<UnalignedSlot<u32>, u32, 1>;

pub type SlotBase_UnalignedSlot_usize_usize_1 = SlotBase<UnalignedSlot<usize>, usize, 1>;

pub type SlotBase_UnalignedSlot_u16_u16_1 = SlotBase<UnalignedSlot<u16>, u16, 1>;

pub const internal_kSlotDataSize_4d82c: usize = size_of::<u32>();

pub const internal_kSlotDataSize_e5c4a: usize = size_of::<usize>();

impl SlotBase_UnalignedSlot_f64_f64_1 {
    pub const internal_kSlotDataSize_ae627: usize = size_of::<f64>();
}

impl SlotBase_UnalignedSlot_f32_f32_1 {
    pub const internal_kSlotDataSize_f0f00: usize = size_of::<f32>();
}

impl SlotBase_UnalignedSlot_i32_i32_1 {
    pub const internal_kSlotDataSize_7e47e: usize = size_of::<i32>();
}

impl SlotBase_UnalignedSlot_isize_isize_1 {
    pub const internal_kSlotDataSize_5a2a7: usize = size_of::<isize>();
}

impl SlotBase_UnalignedSlot_i16_i16_1 {
    pub const internal_kSlotDataSize_76c95: usize = size_of::<i16>();
}

impl SlotBase_UnalignedSlot_i8_i8_1 {
    pub const internal_kSlotDataSize_3de14: usize = size_of::<i8>();
}

impl SlotBase_UnalignedSlot_u8_u8_1 {
    pub const internal_kSlotDataSize_c4851: usize = size_of::<u8>();
}

impl SlotBase_UnalignedSlot_u16_u16_1 {
    pub const internal_kSlotDataSize_3cf2c: usize = size_of::<u16>();
}

impl<Subclass: Copy, Data: Copy, const SlotDataAlignment: usize> SlotBase<Subclass, Data, SlotDataAlignment> {
    #[inline]
    pub unsafe fn op_inc<const N: usize>(this: *mut Self) -> *mut Subclass {
        // Prefix increment.
        (*this).ptr_ = (*this).ptr_.wrapping_add(N);
        this as *mut Subclass
    }

    #[inline]
    pub unsafe fn op_post_inc<const N: usize>(this: *mut Self, p1: i32) -> Subclass {
        // Postfix increment.
        let result = *(this as *mut Subclass);
        (*this).ptr_ = (*this).ptr_.wrapping_add(N);
        result
    }

    #[inline]
    pub unsafe fn op_dec<const N: usize>(this: *mut Self) -> *mut Subclass {
        // Prefix decrement.
        (*this).ptr_ = (*this).ptr_.wrapping_sub(N);
        this as *mut Subclass
    }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.ptr_ < other.ptr_ }

    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.ptr_ >= other.ptr_ }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr_ == other.ptr_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }

    #[inline]
    pub unsafe fn op_sub_T<const N: usize>(self, other: Self) -> usize { self.ptr_.wrapping_sub(other.ptr_) / N }

    #[inline]
    pub unsafe fn op_add_assign<const N: usize>(this: *mut Self, i: u32) -> *mut Subclass {
        (*this).ptr_ = (*this).ptr_.wrapping_add((i as usize).wrapping_mul(N));
        this as *mut Subclass
    }

    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr_ }

    /// For symmetry with Handle.
    #[inline]
    pub unsafe fn location(self) -> *mut Data { self.ptr_ as *mut Data }

    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr_: ptr, _of: std::marker::PhantomData } }
}

impl SlotBase_CompressedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn op_le(self, other: Self) -> bool { self.ptr_ <= other.ptr_ }

    #[inline]
    pub unsafe fn internal_op_add_u32_const_28566(self, i: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(internal_kSlotDataSize_4d82c)))
    }

    #[inline]
    pub unsafe fn internal_op_sub_u32_408ca(this: *mut Self, i: u32) -> CompressedMaybeObjectSlot {
        CompressedMaybeObjectSlot::new(
            (*this).ptr_.wrapping_sub((i as usize).wrapping_mul(internal_kSlotDataSize_4d82c)),
        )
    }
}

impl SlotBase_AtomicSlot_u32_4 {
    #[inline]
    pub unsafe fn internal_op_sub_u32_const_40568(self, i: u32) -> AtomicSlot {
        AtomicSlot::new(self.ptr_.wrapping_sub((i as usize).wrapping_mul(internal_kSlotDataSize_4d82c)))
    }

    #[inline]
    pub unsafe fn internal_op_add_u32_const_32ef9(self, i: u32) -> AtomicSlot {
        AtomicSlot::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(internal_kSlotDataSize_4d82c)))
    }

    #[inline]
    pub unsafe fn internal_op_sub_u32_9d0a4(this: *mut Self, i: u32) -> AtomicSlot {
        AtomicSlot::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(internal_kSlotDataSize_4d82c)))
    }
}

impl<Data: Copy> SlotBase<UnalignedSlot<Data>, Data, 1> {
    #[inline]
    pub unsafe fn internal_op_sub_u32_const_453a7<const N: usize>(self, i: u32) -> UnalignedSlot<Data> {
        UnalignedSlot::<Data>::new_usize(self.ptr_.wrapping_sub((i as usize).wrapping_mul(N)))
    }

    #[inline]
    pub unsafe fn internal_op_add_u32_const_e0e13<const N: usize>(self, i: u32) -> UnalignedSlot<Data> {
        UnalignedSlot::<Data>::new_usize(self.ptr_.wrapping_add((i as usize).wrapping_mul(N)))
    }

    #[inline]
    pub unsafe fn internal_op_sub_u32_61a9d<const N: usize>(this: *mut Self, i: u32) -> UnalignedSlot<Data> {
        UnalignedSlot::<Data>::new_usize((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(N)))
    }
}

impl SlotBase_CompressedObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn internal_op_add_u32_const_c2153(self, i: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(internal_kSlotDataSize_4d82c)))
    }

    #[inline]
    pub unsafe fn internal_op_sub_u32_aabba(this: *mut Self, i: u32) -> CompressedObjectSlot {
        CompressedObjectSlot::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(internal_kSlotDataSize_4d82c)))
    }
}

impl SlotBase_FullMaybeObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn internal_op_add_u32_const_ef7a4(self, i: u32) -> FullMaybeObjectSlot {
        FullMaybeObjectSlot::new(self.ptr_.wrapping_add((i as usize).wrapping_mul(internal_kSlotDataSize_e5c4a)))
    }

    #[inline]
    pub unsafe fn internal_op_sub_u32_7b2c2(this: *mut Self, i: u32) -> FullMaybeObjectSlot {
        FullMaybeObjectSlot::new((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(internal_kSlotDataSize_e5c4a)))
    }
}

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn internal_op_add_u32_const_8235e(self, i: u32) -> FullObjectSlot {
        FullObjectSlot::new_usize(self.ptr_.wrapping_add((i as usize).wrapping_mul(internal_kSlotDataSize_e5c4a)))
    }

    #[inline]
    pub unsafe fn internal_op_sub_u32_1a78f(this: *mut Self, i: u32) -> FullObjectSlot {
        FullObjectSlot::new_usize((*this).ptr_.wrapping_sub((i as usize).wrapping_mul(internal_kSlotDataSize_e5c4a)))
    }
}

impl SlotBase_ProtectedMaybeObjectSlot_u32_4 {
    #[inline]
    pub unsafe fn internal_op_add_u32_const_25ea4(self, i: u32) -> ProtectedMaybeObjectSlot {
        ProtectedMaybeObjectSlot::new_usize(
            self.ptr_.wrapping_add((i as usize).wrapping_mul(internal_kSlotDataSize_4d82c)),
        )
    }
}

impl<Subclass: Copy> SlotBase<Subclass, u32, 4> {
    #[inline]
    pub unsafe fn ToVoidPtr(self) -> *mut rt::c_void { self.address() as *mut rt::c_void }
}

/// An FullObjectSlot instance describes a kSystemPointerSize-sized field
/// ("slot") holding a tagged pointer (smi or strong heap object).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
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

/// A FullMaybeObjectSlot instance describes a kSystemPointerSize-sized field
/// ("slot") holding a possibly-weak tagged pointer (think: Tagged<MaybeObject>).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullMaybeObjectSlot {
    pub base: SlotBase_FullMaybeObjectSlot_usize_8,
}

impl FullMaybeObjectSlot {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase_FullMaybeObjectSlot_usize_8::new(ptr) } }

    #[inline]
    pub unsafe fn new_TaggedImpl_1_usize_ptr(ptr: *mut TaggedImpl<1, usize>) -> Self {
        Self { base: SlotBase_FullMaybeObjectSlot_usize_8::new(ptr as usize) }
    }

    #[inline]
    pub unsafe fn new_FullObjectSlot(slot: SlotBase_FullObjectSlot_usize_8) -> Self {
        Self { base: SlotBase_FullMaybeObjectSlot_usize_8::new(slot.address()) }
    }
}

/// A FullHeapObjectSlot instance describes a kSystemPointerSize-sized field
/// ("slot") holding a weak or strong pointer to a heap object (think:
/// Tagged<HeapObjectReference>).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
/// In case it is known that that slot contains a strong heap object pointer,
/// ToHeapObject() can be used to retrieve that heap object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullHeapObjectSlot {
    pub base: SlotBase_FullHeapObjectSlot_usize_8,
}

impl FullHeapObjectSlot {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBase_FullHeapObjectSlot_usize_8::new(ptr) } }

    #[inline]
    pub unsafe fn new_T<T: Copy>(slot: SlotBase<T, usize, 8>) -> Self {
        Self { base: SlotBase_FullHeapObjectSlot_usize_8::new(slot.address()) }
    }
}

/// TODO(ishell, v8:8875): When pointer compression is enabled the [u]intptr_t
/// and double fields are only kTaggedSize aligned so in order to avoid undefined
/// behavior in C++ code we use this iterator adaptor when using STL algorithms
/// with unaligned pointers.
/// It will be removed once all v8:8875 is fixed and all the full pointer and
/// double values in compressed V8 heap are properly aligned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot<T> {
    pub base: SlotBase<UnalignedSlot<T>, T, 1>,
    pub _of: std::marker::PhantomData<T>,
}

/// This class is a stand-in for "T&" that uses custom read/write operations
/// for the actual memory accesses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedSlot_Reference<T> {
    pub address_: usize,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> UnalignedSlot_Reference<T> {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn op_assign_Reference_ref(this: *mut Self, other: Self) -> *mut Self {
        base_WriteUnalignedValue_usize_T_53_e5471::<T>((*this).address_, other.value());
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: T) -> *mut Self {
        base_WriteUnalignedValue_usize_T_53_e5471::<T>((*this).address_, value);
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp = (*this).value();
        base_WriteUnalignedValue_usize_T_53_e5471::<T>((*this).address_, (*other).value());
        base_WriteUnalignedValue_usize_T_53_e5471::<T>((*other).address_, tmp);
    }

    #[inline]
    pub unsafe fn value(self) -> T { base_ReadUnalignedValue_usize_28_77a81::<T>(self.address_) }
}

impl UnalignedSlot_Reference<f64> {
    /// Values of type UnalignedSlot::reference must be implicitly convertible
    /// to UnalignedSlot::value_type.
    #[inline]
    pub unsafe fn to_f64(self) -> f64 { self.value() }

    #[inline]
    pub unsafe fn internal_op_lt_Reference_ref_const_6eaa7(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_Reference<f32> {
    #[inline]
    pub unsafe fn to_f32(self) -> f32 { self.value() }

    #[inline]
    pub unsafe fn internal_op_lt_Reference_ref_const_08018(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_Reference<i32> {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.value() }

    #[inline]
    pub unsafe fn internal_op_lt_Reference_ref_const_e43c0(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_Reference<isize> {
    #[inline]
    pub unsafe fn to_isize(self) -> isize { self.value() }

    #[inline]
    pub unsafe fn internal_op_lt_Reference_ref_const_dc923(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_Reference<i16> {
    #[inline]
    pub unsafe fn to_i16(self) -> i16 { self.value() }

    #[inline]
    pub unsafe fn internal_op_lt_Reference_ref_const_2b9a9(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_Reference<i8> {
    #[inline]
    pub unsafe fn to_i8(self) -> i8 { self.value() }

    #[inline]
    pub unsafe fn internal_op_lt_Reference_ref_const_af2e5(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_Reference<u8> {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.value() }

    #[inline]
    pub unsafe fn internal_op_lt_Reference_ref_const_8535a(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_Reference<u32> {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value() }

    #[inline]
    pub unsafe fn internal_op_lt_Reference_ref_const_15811(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_Reference<usize> {
    #[inline]
    pub unsafe fn to_usize(self) -> usize { self.value() }

    #[inline]
    pub unsafe fn internal_op_lt_Reference_ref_const_0b782(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlot_Reference<u16> {
    #[inline]
    pub unsafe fn to_u16(self) -> u16 { self.value() }

    #[inline]
    pub unsafe fn internal_op_lt_Reference_ref_const_8ff1f(self, other: Self) -> bool { self.value() < other.value() }
}

impl<T: Copy> UnalignedSlot<T> {
    #[inline]
    pub unsafe fn new_usize(address: usize) -> Self {
        Self { base: SlotBase::<UnalignedSlot<T>, T, 1>::new(address), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new(address: *mut T) -> Self {
        Self { base: SlotBase::<UnalignedSlot<T>, T, 1>::new(address as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn op_deref(self) -> UnalignedSlot_Reference<T> {
        UnalignedSlot_Reference::<T>::new(self.base.address())
    }

    #[inline]
    pub unsafe fn op_index(self, i: i32) -> UnalignedSlot_Reference<T> {
        UnalignedSlot_Reference::<T>::new(self.base.address().wrapping_add((i as usize).wrapping_mul(size_of::<T>())))
    }
}

#[inline]
pub unsafe fn swap<T: Copy>(mut lhs: UnalignedSlot_Reference<T>, mut rhs: UnalignedSlot_Reference<T>) {
    UnalignedSlot_Reference::<T>::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn internal_op_sub_T_T_db621<T: Copy>(a: UnalignedSlot<T>, b: UnalignedSlot<T>) -> i32 {
    (a.base.address().wrapping_sub(b.base.address()) as i32 as usize / size_of::<T>()) as i32
}

#[inline]
pub unsafe fn internal_op_sub_T_T_030b3<T: Copy>(a: UnalignedSlot<T>, b: UnalignedSlot<T>) -> i32 {
    a.base.address().wrapping_sub(b.base.address()) as i32
}

/// An ExternalPointerSlot instance describes a kExternalPointerSlotSize-sized
/// field ("slot") holding a pointer to objects located outside the V8 heap and
/// V8 sandbox (think: ExternalPointer_t).
/// It's basically an ExternalPointer_t* whose address() is the address of the
/// slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerSlot {
    pub base: SlotBase_ExternalPointerSlot_u32_4,
    /// The tag range associated with this slot.
    pub tag_range_: TagRange,
}

impl ExternalPointerSlot {
    #[inline]
    pub unsafe fn new(ptr: usize, tag_range: ExternalPointerTag) -> Self {
        Self { base: SlotBase_ExternalPointerSlot_u32_4::new(ptr), tag_range_: TagRange::new(tag_range) }
    }

    #[inline]
    pub unsafe fn new_ExternalPointerTagRange(ptr: usize, tag_range: TagRange) -> Self {
        Self { base: SlotBase_ExternalPointerSlot_u32_4::new(ptr), tag_range_: tag_range }
    }

    #[inline]
    pub unsafe fn new_1_1(member: *mut internal_ExternalPointerMember_b9afb) -> Self {
        Self {
            base: SlotBase_ExternalPointerSlot_u32_4::new(internal_ExternalPointerMember_b9afb::storage_address(
                member,
            )),
            tag_range_: TagRange { first: 1, last: 1 },
        }
    }

    #[inline]
    pub unsafe fn new_58_58(member: *mut internal_ExternalPointerMember_231d9) -> Self {
        Self {
            base: SlotBase_ExternalPointerSlot_u32_4::new(internal_ExternalPointerMember_231d9::storage_address(
                member,
            )),
            tag_range_: TagRange { first: 58, last: 58 },
        }
    }

    #[inline]
    pub unsafe fn new_T(member: *mut internal_ExternalPointerMember_b9afb, tag_range: TagRange) -> Self {
        Self {
            base: SlotBase_ExternalPointerSlot_u32_4::new(internal_ExternalPointerMember_b9afb::storage_address(
                member,
            )),
            tag_range_: tag_range,
        }
    }

    #[inline]
    pub unsafe fn exact_tag(self) -> ExternalPointerTag { self.tag_range_.first }

    #[inline]
    pub unsafe fn tag_range(self) -> TagRange { self.tag_range_ }

    #[inline]
    pub unsafe fn handle_location(self) -> *mut u32 { self.base.address() as *mut u32 }
}

/// Similar to ExternalPointerSlot with the difference that it refers to a
/// `CppHeapPointer_t` in the CppHeapPointerTable instead of an
/// `ExternalPointer_t` in the ExternalPointerTable.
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

/// An TrustedPointerSlot instance describes a 32-bit field ("slot") containing
/// an TrustedPointerHandle, i.e. an index to an entry in a pointer table which
/// contains the "real" pointer to the referenced HeapObject. These slots are
/// used when the sandbox is enabled to securely reference HeapObjects outside
/// of the sandbox.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerSlot {
    pub base: SlotBase_TrustedPointerSlot_u32_4,
    /// The tag associated with this slot.
    pub tag_range_: TagRange,
}

impl TrustedPointerSlot {
    #[inline]
    pub unsafe fn new_usize(ptr: usize, tag_range: TagRange) -> Self {
        Self { base: SlotBase_TrustedPointerSlot_u32_4::new(ptr), tag_range_: tag_range }
    }

    #[inline]
    pub unsafe fn internal_new_T_464_b9111<T: Copy, const N: u16>(member: *mut TrustedPointerMember<T>) -> Self {
        Self {
            base: SlotBase_TrustedPointerSlot_u32_4::new(TrustedPointerMember::<T>::storage_address(member)),
            tag_range_: TagRange { first: N, last: N },
        }
    }

    #[inline]
    pub unsafe fn internal_new_T_464_5ede1<T: Copy, const N: u16>(member: *mut TrustedPointerMember<T>) -> Self {
        Self {
            base: SlotBase_TrustedPointerSlot_u32_4::new(TrustedPointerMember::<T>::storage_address(member)),
            tag_range_: TagRange { first: N, last: N },
        }
    }

    #[inline]
    pub unsafe fn tag_range(self) -> TagRange { self.tag_range_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteProtectedSlot<SlotT> {
    pub base: SlotT,
    pub jit_allocation_: *mut WritableJitAllocation,
}

pub type WriteProtectedSlot_ProtectedPointerSlot =
    WriteProtectedSlot<OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>>;
