// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/slots-inl.h, src/objects/slots.h

use crate::include::v8_internal::{
    ExternalPointerTag, NULL_ADDRESS, NULL_CPP_HEAP_POINTER_HANDLE, NULL_EXTERNAL_POINTER_HANDLE,
    NULL_TRUSTED_POINTER_HANDLE, TagRange,
};
use crate::lib::algorithm::fill_n;
use crate::src::base::atomic_utils::{AsAtomicImpl, AsAtomicImplCastHelper};
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{HeapObjectReferenceType, PtrComprCageBase, RELAXED_STORE};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, New, OffHeapCompressedMaybeObjectSlot,
    OffHeapCompressedObjectSlot,
};
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedHeapObjectReference, TaggedMaybeObject, TaggedObject};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{UnionHeapObject, UnionHeapObjectWeakHeapObject};
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::external_pointer::{ExternalPointerMember, ExternalPointerMember_2};
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::utils::memcopy::relaxed_memset;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotBase<Subclass, Data, const SLOT_DATA_ALIGNMENT: usize> {
    /// This field usually describes an on-heap address (a slot within an object),
    /// so its type should not be a pointer to another C++ wrapper class.
    /// Type safety is provided by well-defined conversion operations.
    pub ptr: usize,
    pub _of: std::marker::PhantomData<(Subclass, Data)>,
}

pub type SlotBaseAtomicSlot = SlotBase<AtomicSlot, u32, 4>;

pub type SlotBaseCompressedHeapObjectSlot = SlotBase<CompressedHeapObjectSlot, u32, 4>;

pub type SlotBaseCompressedMaybeObjectSlot = SlotBase<CompressedMaybeObjectSlot, u32, 4>;

pub type SlotBaseCompressedObjectSlot = SlotBase<CompressedObjectSlot, u32, 4>;

pub type SlotBaseCppHeapPointerSlot = SlotBase<CppHeapPointerSlot, u32, 4>;

pub type SlotBaseEmbedderDataSlot = SlotBase<EmbedderDataSlot, usize, 4>;

pub type SlotBaseExternalPointerSlot = SlotBase<ExternalPointerSlot, u32, 4>;

pub type SlotBaseFullHeapObjectSlot = SlotBase<FullHeapObjectSlot, usize, 8>;

pub type SlotBaseFullMaybeObjectSlot = SlotBase<FullMaybeObjectSlot, usize, 8>;

pub type SlotBaseFullObjectSlot = SlotBase<FullObjectSlot, usize, 8>;

pub type SlotBaseProtectedMaybeObjectSlot = SlotBase<OffHeapCompressedMaybeObjectSlot, u32, 4>;

pub type SlotBaseInstructionStreamSlot = SlotBase<OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>, u32, 4>;

pub type SlotBaseOffHeapObjectSlot =
    SlotBase<OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>, u32, 4>;

pub type SlotBaseProtectedPointerSlot =
    SlotBase<OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>, u32, 4>;

pub type SlotBaseTrustedPointerSlot = SlotBase<TrustedPointerSlot, u32, 4>;

pub type SlotBaseF64 = SlotBase<UnalignedSlot<f64>, f64, 1>;

pub type SlotBaseF32 = SlotBase<UnalignedSlot<f32>, f32, 1>;

pub type SlotBaseI32 = SlotBase<UnalignedSlot<i32>, i32, 1>;

pub type SlotBaseIsize = SlotBase<UnalignedSlot<isize>, isize, 1>;

pub type SlotBaseI16 = SlotBase<UnalignedSlot<i16>, i16, 1>;

pub type SlotBaseI8 = SlotBase<UnalignedSlot<i8>, i8, 1>;

pub type SlotBaseU8 = SlotBase<UnalignedSlot<u8>, u8, 1>;

pub type SlotBaseU32 = SlotBase<UnalignedSlot<u32>, u32, 1>;

pub type SlotBaseUsize = SlotBase<UnalignedSlot<usize>, usize, 1>;

pub type SlotBaseU16 = SlotBase<UnalignedSlot<u16>, u16, 1>;

pub const SLOT_DATA_SIZE_U32: usize = size_of::<u32>();

pub const SLOT_DATA_SIZE_USIZE: usize = size_of::<usize>();

impl SlotBaseF64 {
    pub const SLOT_DATA_SIZE: usize = size_of::<f64>();

    #[inline]
    pub unsafe fn inc_f64(this: *mut Self) -> *mut UnalignedSlot<f64> {
        // Prefix increment.
        (*this).ptr = (*this).ptr.wrapping_add(Self::SLOT_DATA_SIZE);
        this as *mut UnalignedSlot<f64>
    }

    #[inline]
    pub unsafe fn add_f64(self, i: u32) -> UnalignedSlot<f64> {
        UnalignedSlot::<f64>::new(self.ptr.wrapping_add(i as usize * Self::SLOT_DATA_SIZE))
    }
}

impl SlotBaseF32 {
    pub const SLOT_DATA_SIZE: usize = size_of::<f32>();

    #[inline]
    pub unsafe fn inc_f32(this: *mut Self) -> *mut UnalignedSlot<f32> {
        // Prefix increment.
        (*this).ptr = (*this).ptr.wrapping_add(Self::SLOT_DATA_SIZE);
        this as *mut UnalignedSlot<f32>
    }

    #[inline]
    pub unsafe fn add_f32(self, i: u32) -> UnalignedSlot<f32> {
        UnalignedSlot::<f32>::new(self.ptr.wrapping_add(i as usize * Self::SLOT_DATA_SIZE))
    }
}

impl SlotBaseI32 {
    pub const SLOT_DATA_SIZE: usize = size_of::<i32>();

    #[inline]
    pub unsafe fn inc_i32(this: *mut Self) -> *mut UnalignedSlot<i32> {
        // Prefix increment.
        (*this).ptr = (*this).ptr.wrapping_add(Self::SLOT_DATA_SIZE);
        this as *mut UnalignedSlot<i32>
    }

    #[inline]
    pub unsafe fn add_i32(self, i: u32) -> UnalignedSlot<i32> {
        UnalignedSlot::<i32>::new(self.ptr.wrapping_add(i as usize * Self::SLOT_DATA_SIZE))
    }
}

impl SlotBaseIsize {
    pub const SLOT_DATA_SIZE: usize = size_of::<isize>();

    #[inline]
    pub unsafe fn inc_isize(this: *mut Self) -> *mut UnalignedSlot<isize> {
        // Prefix increment.
        (*this).ptr = (*this).ptr.wrapping_add(Self::SLOT_DATA_SIZE);
        this as *mut UnalignedSlot<isize>
    }

    #[inline]
    pub unsafe fn add_isize(self, i: u32) -> UnalignedSlot<isize> {
        UnalignedSlot::<isize>::new(self.ptr.wrapping_add(i as usize * Self::SLOT_DATA_SIZE))
    }
}

impl SlotBaseI16 {
    pub const SLOT_DATA_SIZE: usize = size_of::<i16>();

    #[inline]
    pub unsafe fn inc_i16(this: *mut Self) -> *mut UnalignedSlot<i16> {
        // Prefix increment.
        (*this).ptr = (*this).ptr.wrapping_add(Self::SLOT_DATA_SIZE);
        this as *mut UnalignedSlot<i16>
    }

    #[inline]
    pub unsafe fn add_i16(self, i: u32) -> UnalignedSlot<i16> {
        UnalignedSlot::<i16>::new(self.ptr.wrapping_add(i as usize * Self::SLOT_DATA_SIZE))
    }
}

impl SlotBaseI8 {
    pub const SLOT_DATA_SIZE: usize = size_of::<i8>();

    #[inline]
    pub unsafe fn inc_i8(this: *mut Self) -> *mut UnalignedSlot<i8> {
        // Prefix increment.
        (*this).ptr = (*this).ptr.wrapping_add(Self::SLOT_DATA_SIZE);
        this as *mut UnalignedSlot<i8>
    }

    #[inline]
    pub unsafe fn add_i8(self, i: u32) -> UnalignedSlot<i8> {
        UnalignedSlot::<i8>::new(self.ptr.wrapping_add(i as usize * Self::SLOT_DATA_SIZE))
    }
}

impl SlotBaseU8 {
    pub const SLOT_DATA_SIZE: usize = size_of::<u8>();

    #[inline]
    pub unsafe fn inc_u8(this: *mut Self) -> *mut UnalignedSlot<u8> {
        // Prefix increment.
        (*this).ptr = (*this).ptr.wrapping_add(Self::SLOT_DATA_SIZE);
        this as *mut UnalignedSlot<u8>
    }

    #[inline]
    pub unsafe fn add_u8(self, i: u32) -> UnalignedSlot<u8> {
        UnalignedSlot::<u8>::new(self.ptr.wrapping_add(i as usize * Self::SLOT_DATA_SIZE))
    }
}

impl SlotBaseU16 {
    pub const SLOT_DATA_SIZE: usize = size_of::<u16>();

    #[inline]
    pub unsafe fn inc_u16(this: *mut Self) -> *mut UnalignedSlot<u16> {
        // Prefix increment.
        (*this).ptr = (*this).ptr.wrapping_add(Self::SLOT_DATA_SIZE);
        this as *mut UnalignedSlot<u16>
    }

    #[inline]
    pub unsafe fn add_u16(self, i: u32) -> UnalignedSlot<u16> {
        UnalignedSlot::<u16>::new(self.ptr.wrapping_add(i as usize * Self::SLOT_DATA_SIZE))
    }
}

impl<Subclass: Copy, const SLOT_DATA_ALIGNMENT: usize> SlotBase<Subclass, u32, SLOT_DATA_ALIGNMENT> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Subclass {
        // Prefix increment.
        (*this).ptr = (*this).ptr.wrapping_add(SLOT_DATA_SIZE_U32);
        this as *mut Subclass
    }

    #[inline]
    pub unsafe fn add(self, i: u32) -> Subclass
    where
        Subclass: New,
    {
        <Subclass as New>::new(self.ptr.wrapping_add(i as usize * SLOT_DATA_SIZE_U32))
    }
}

impl<Subclass: Copy, const SLOT_DATA_ALIGNMENT: usize> SlotBase<Subclass, usize, SLOT_DATA_ALIGNMENT> {
    #[inline]
    pub unsafe fn inc_2(this: *mut Self) -> *mut Subclass {
        // Prefix increment.
        (*this).ptr = (*this).ptr.wrapping_add(SLOT_DATA_SIZE_USIZE);
        this as *mut Subclass
    }

    #[inline]
    pub unsafe fn add_u32(self, i: u32) -> Subclass
    where
        Subclass: New,
    {
        <Subclass as New>::new(self.ptr.wrapping_add(i as usize * SLOT_DATA_SIZE_USIZE))
    }
}

impl<Subclass: Copy, Data: Copy, const SLOT_DATA_ALIGNMENT: usize> SlotBase<Subclass, Data, SLOT_DATA_ALIGNMENT> {
    #[inline]
    pub unsafe fn post_inc<const N: usize>(this: *mut Self, p1: i32) -> Subclass {
        // Postfix increment.
        let result = *(this as *mut Subclass);
        (*this).ptr = (*this).ptr.wrapping_add(N);
        result
    }

    #[inline]
    pub unsafe fn dec<const N: usize>(this: *mut Self) -> *mut Subclass {
        // Prefix decrement.
        (*this).ptr = (*this).ptr.wrapping_sub(N);
        this as *mut Subclass
    }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.ptr < other.ptr }

    #[inline]
    pub unsafe fn ge(self, other: Self) -> bool { self.ptr >= other.ptr }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.ptr == other.ptr }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.ptr != other.ptr }

    #[inline]
    pub unsafe fn sub<const N: usize>(self, other: Self) -> usize { self.ptr.wrapping_sub(other.ptr) / N }

    #[inline]
    pub unsafe fn sub_u32<const N: usize>(self, i: u32) -> Subclass
    where
        Subclass: New,
    {
        <Subclass as New>::new(self.ptr.wrapping_sub(i as usize * N))
    }

    #[inline]
    pub unsafe fn add_assign<const N: usize>(this: *mut Self, i: u32) -> *mut Subclass {
        (*this).ptr = (*this).ptr.wrapping_add(i as usize * N);
        this as *mut Subclass
    }

    #[inline]
    pub unsafe fn sub_u32_mut<const N: usize>(this: *mut Self, i: u32) -> Subclass
    where
        Subclass: New,
    {
        <Subclass as New>::new((*this).ptr.wrapping_sub(i as usize * N))
    }

    #[inline]
    pub unsafe fn address(self) -> usize { self.ptr }

    /// For symmetry with Handle.
    #[inline]
    pub unsafe fn location(self) -> *mut Data { self.ptr as *mut Data }

    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { ptr, _of: std::marker::PhantomData } }
}

impl SlotBaseCompressedMaybeObjectSlot {
    #[inline]
    pub unsafe fn le(self, other: Self) -> bool { self.ptr <= other.ptr }
}

impl<Subclass: Copy> SlotBase<Subclass, u32, 4> {
    #[inline]
    pub unsafe fn to_void_ptr(self) -> *mut rt::c_void { self.address() as *mut rt::c_void }
}

pub trait Inc<Subclass>: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Subclass;
}

impl<Subclass: Copy, const SLOT_DATA_ALIGNMENT: usize> Inc<Subclass> for SlotBase<Subclass, u32, SLOT_DATA_ALIGNMENT> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Subclass { SlotBase::<Subclass, u32, SLOT_DATA_ALIGNMENT>::inc(this) }
}

impl<Subclass: Copy, const SLOT_DATA_ALIGNMENT: usize> Inc<Subclass>
    for SlotBase<Subclass, usize, SLOT_DATA_ALIGNMENT>
{
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Subclass { SlotBase::<Subclass, usize, SLOT_DATA_ALIGNMENT>::inc_2(this) }
}

impl Inc<UnalignedSlot<f64>> for SlotBaseF64 {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut UnalignedSlot<f64> { SlotBaseF64::inc_f64(this) }
}

impl Inc<UnalignedSlot<f32>> for SlotBaseF32 {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut UnalignedSlot<f32> { SlotBaseF32::inc_f32(this) }
}

impl Inc<UnalignedSlot<i32>> for SlotBaseI32 {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut UnalignedSlot<i32> { SlotBaseI32::inc_i32(this) }
}

impl Inc<UnalignedSlot<isize>> for SlotBaseIsize {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut UnalignedSlot<isize> { SlotBaseIsize::inc_isize(this) }
}

impl Inc<UnalignedSlot<i16>> for SlotBaseI16 {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut UnalignedSlot<i16> { SlotBaseI16::inc_i16(this) }
}

impl Inc<UnalignedSlot<i8>> for SlotBaseI8 {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut UnalignedSlot<i8> { SlotBaseI8::inc_i8(this) }
}

impl Inc<UnalignedSlot<u8>> for SlotBaseU8 {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut UnalignedSlot<u8> { SlotBaseU8::inc_u8(this) }
}

impl Inc<UnalignedSlot<u16>> for SlotBaseU16 {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut UnalignedSlot<u16> { SlotBaseU16::inc_u16(this) }
}

/// An FullObjectSlot instance describes a kSystemPointerSize-sized field
/// ("slot") holding a tagged pointer (smi or strong heap object).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullObjectSlot {
    pub base: SlotBaseFullObjectSlot,
}

impl FullObjectSlot {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SlotBaseFullObjectSlot::new(NULL_ADDRESS) } }

    #[inline]
    pub unsafe fn with_ptr(ptr: usize) -> Self { Self { base: SlotBaseFullObjectSlot::new(ptr) } }

    #[inline]
    pub unsafe fn with_ptr_ptr(ptr: *const usize) -> Self { Self { base: SlotBaseFullObjectSlot::new(ptr as usize) } }
}

impl New for FullObjectSlot {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { FullObjectSlot::with_ptr(ptr) }
}

/// A FullMaybeObjectSlot instance describes a kSystemPointerSize-sized field
/// ("slot") holding a possibly-weak tagged pointer (think: Tagged<MaybeObject>).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullMaybeObjectSlot {
    pub base: SlotBaseFullMaybeObjectSlot,
}

impl FullMaybeObjectSlot {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBaseFullMaybeObjectSlot::new(ptr) } }

    #[inline]
    pub unsafe fn from_tagged_impl(ptr: *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>) -> Self {
        Self { base: SlotBaseFullMaybeObjectSlot::new(ptr as usize) }
    }

    #[inline]
    pub unsafe fn from_full_object_slot(slot: SlotBaseFullObjectSlot) -> Self {
        Self { base: SlotBaseFullMaybeObjectSlot::new(slot.address()) }
    }
}

impl New for FullMaybeObjectSlot {
    #[inline(always)]
    unsafe fn new(ptr: usize) -> Self { FullMaybeObjectSlot::new(ptr) }
}

/// A FullHeapObjectSlot instance describes a kSystemPointerSize-sized field
/// ("slot") holding a weak or strong pointer to a heap object (think:
/// Tagged<HeapObjectReference>).
/// Its address() is the address of the slot.
/// The slot's contents can be read and written using operator* and store().
/// In case it is known that that slot contains a strong heap object pointer,
/// to_heap_object() can be used to retrieve that heap object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullHeapObjectSlot {
    pub base: SlotBaseFullHeapObjectSlot,
}

impl FullHeapObjectSlot {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBaseFullHeapObjectSlot::new(ptr) } }

    #[inline]
    pub unsafe fn from_slot_base<T: Copy>(slot: SlotBase<T, usize, 8>) -> Self {
        Self { base: SlotBaseFullHeapObjectSlot::new(slot.address()) }
    }
}

/// TODO(ishell, v8:8875): When pointer compression is enabled the [u]intptr_t
/// and double fields are only TAGGED_SIZE aligned so in order to avoid undefined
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
pub struct UnalignedSlotReference<T> {
    pub address: usize,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> UnalignedSlotReference<T> {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: Self) -> *mut Self {
        write_unaligned_value::<T>((*this).address, other.value());
        this
    }

    #[inline]
    pub unsafe fn assign_value(this: *mut Self, value: T) -> *mut Self {
        write_unaligned_value::<T>((*this).address, value);
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp = (*this).value();
        write_unaligned_value::<T>((*this).address, (*other).value());
        write_unaligned_value::<T>((*other).address, tmp);
    }

    #[inline]
    pub unsafe fn value(self) -> T { read_unaligned_value::<T>(self.address) }
}

impl UnalignedSlotReference<f64> {
    /// Values of type UnalignedSlot::reference must be implicitly convertible
    /// to UnalignedSlot::value_type.
    #[inline]
    pub unsafe fn to_f64(self) -> f64 { self.value() }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlotReference<f32> {
    #[inline]
    pub unsafe fn to_f32(self) -> f32 { self.value() }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlotReference<i32> {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.value() }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlotReference<isize> {
    #[inline]
    pub unsafe fn to_isize(self) -> isize { self.value() }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlotReference<i16> {
    #[inline]
    pub unsafe fn to_i16(self) -> i16 { self.value() }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlotReference<i8> {
    #[inline]
    pub unsafe fn to_i8(self) -> i8 { self.value() }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlotReference<u8> {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.value() }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlotReference<u32> {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value() }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlotReference<usize> {
    #[inline]
    pub unsafe fn to_usize(self) -> usize { self.value() }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl UnalignedSlotReference<u16> {
    #[inline]
    pub unsafe fn to_u16(self) -> u16 { self.value() }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.value() < other.value() }
}

impl<T: Copy> UnalignedSlot<T> {
    #[inline]
    pub unsafe fn new(address: usize) -> Self {
        Self { base: SlotBase::<UnalignedSlot<T>, T, 1>::new(address), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_ptr(address: *mut T) -> Self {
        Self { base: SlotBase::<UnalignedSlot<T>, T, 1>::new(address as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn deref(self) -> UnalignedSlotReference<T> { UnalignedSlotReference::<T>::new(self.base.address()) }

    #[inline]
    pub unsafe fn index(self, i: i32) -> UnalignedSlotReference<T> {
        UnalignedSlotReference::<T>::new(self.base.address().wrapping_add((i as usize).wrapping_mul(size_of::<T>())))
    }

    #[inline]
    pub unsafe fn index_2(self, i: i32) -> UnalignedSlotReference<T> {
        UnalignedSlotReference::<T>::new(self.base.address().wrapping_add(i as usize * size_of::<T>()))
    }
}

#[inline]
pub unsafe fn swap<T: Copy>(mut lhs: UnalignedSlotReference<T>, mut rhs: UnalignedSlotReference<T>) {
    UnalignedSlotReference::<T>::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn sub<T: Copy>(a: UnalignedSlot<T>, b: UnalignedSlot<T>) -> i32 {
    (a.base.address().wrapping_sub(b.base.address()) as i32 as usize / size_of::<T>()) as i32
}

#[inline]
pub unsafe fn sub_2<T: Copy>(a: UnalignedSlot<T>, b: UnalignedSlot<T>) -> i32 {
    a.base.address().wrapping_sub(b.base.address()) as i32
}

impl<T: Copy> New for UnalignedSlot<T> {
    #[inline(always)]
    unsafe fn new(address: usize) -> Self { UnalignedSlot::<T>::new(address) }
}

pub trait Sub: Sized {
    unsafe fn sub(a: Self, b: Self) -> i32;
}

impl Sub for UnalignedSlot<f64> {
    #[inline(always)]
    unsafe fn sub(a: Self, b: Self) -> i32 { sub::<f64>(a, b) }
}

impl Sub for UnalignedSlot<isize> {
    #[inline(always)]
    unsafe fn sub(a: Self, b: Self) -> i32 { sub::<isize>(a, b) }
}

impl Sub for UnalignedSlot<i32> {
    #[inline(always)]
    unsafe fn sub(a: Self, b: Self) -> i32 { sub::<i32>(a, b) }
}

impl Sub for UnalignedSlot<f32> {
    #[inline(always)]
    unsafe fn sub(a: Self, b: Self) -> i32 { sub::<f32>(a, b) }
}

impl Sub for UnalignedSlot<usize> {
    #[inline(always)]
    unsafe fn sub(a: Self, b: Self) -> i32 { sub::<usize>(a, b) }
}

impl Sub for UnalignedSlot<u16> {
    #[inline(always)]
    unsafe fn sub(a: Self, b: Self) -> i32 { sub::<u16>(a, b) }
}

impl Sub for UnalignedSlot<u32> {
    #[inline(always)]
    unsafe fn sub(a: Self, b: Self) -> i32 { sub::<u32>(a, b) }
}

impl Sub for UnalignedSlot<i16> {
    #[inline(always)]
    unsafe fn sub(a: Self, b: Self) -> i32 { sub::<i16>(a, b) }
}

impl Sub for UnalignedSlot<u8> {
    #[inline(always)]
    unsafe fn sub(a: Self, b: Self) -> i32 { sub_2::<u8>(a, b) }
}

impl Sub for UnalignedSlot<i8> {
    #[inline(always)]
    unsafe fn sub(a: Self, b: Self) -> i32 { sub_2::<i8>(a, b) }
}

/// An ExternalPointerSlot instance describes a kExternalPointerSlotSize-sized
/// field ("slot") holding a pointer to objects located outside the V8 heap and
/// V8 sandbox (think: ExternalPointer_t).
/// It's basically an ExternalPointer_t* whose address() is the address of the
/// slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerSlot {
    pub base: SlotBaseExternalPointerSlot,
    /// The tag range associated with this slot.
    pub tag_range: TagRange,
}

impl ExternalPointerSlot {
    #[inline]
    pub unsafe fn with_ptr(ptr: usize, tag_range: ExternalPointerTag) -> Self {
        Self { base: SlotBaseExternalPointerSlot::new(ptr), tag_range: TagRange::new(tag_range) }
    }

    #[inline]
    pub unsafe fn with_ptr_external_pointer_tag_range(ptr: usize, tag_range: TagRange) -> Self {
        Self { base: SlotBaseExternalPointerSlot::new(ptr), tag_range }
    }

    #[inline]
    pub unsafe fn from_1_1(member: *mut ExternalPointerMember) -> Self {
        Self {
            base: SlotBaseExternalPointerSlot::new(ExternalPointerMember::storage_address(member)),
            tag_range: TagRange { first: 1, last: 1 },
        }
    }

    #[inline]
    pub unsafe fn from_58_58(member: *mut ExternalPointerMember_2) -> Self {
        Self {
            base: SlotBaseExternalPointerSlot::new(ExternalPointerMember_2::storage_address(member)),
            tag_range: TagRange { first: 58, last: 58 },
        }
    }

    #[inline]
    pub unsafe fn with_tag_range(member: *mut ExternalPointerMember, tag_range: TagRange) -> Self {
        Self { base: SlotBaseExternalPointerSlot::new(ExternalPointerMember::storage_address(member)), tag_range }
    }

    #[inline]
    pub unsafe fn exact_tag(self) -> ExternalPointerTag { self.tag_range.first }

    #[inline]
    pub unsafe fn tag_range(self) -> TagRange { self.tag_range }

    #[inline]
    pub unsafe fn handle_location(self) -> *mut u32 { self.base.address() as *mut u32 }
}

/// Similar to ExternalPointerSlot with the difference that it refers to a
/// `CppHeapPointer_t` in the CppHeapPointerTable instead of an
/// `ExternalPointer_t` in the ExternalPointerTable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerSlot {
    pub base: SlotBaseCppHeapPointerSlot,
}

impl CppHeapPointerSlot {
    #[inline]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: SlotBaseCppHeapPointerSlot::new(ptr) } }

    #[inline]
    pub unsafe fn from_cpp_heap_pointer_member(member: *mut CppHeapPointerMember) -> Self {
        Self { base: SlotBaseCppHeapPointerSlot::new(CppHeapPointerMember::storage_address(member)) }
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
    pub base: SlotBaseTrustedPointerSlot,
    /// The tag associated with this slot.
    pub tag_range: TagRange,
}

impl TrustedPointerSlot {
    #[inline]
    pub unsafe fn with_ptr(ptr: usize, tag_range: TagRange) -> Self {
        Self { base: SlotBaseTrustedPointerSlot::new(ptr), tag_range }
    }

    #[inline]
    pub unsafe fn new<T: Copy, const N: u16>(member: *mut TrustedPointerMember<T>) -> Self {
        Self {
            base: SlotBaseTrustedPointerSlot::new(TrustedPointerMember::<T>::storage_address(member)),
            tag_range: TagRange { first: N, last: N },
        }
    }

    #[inline]
    pub unsafe fn from_ptr<T: Copy, const N: u16>(member: *mut TrustedPointerMember<T>) -> Self {
        Self {
            base: SlotBaseTrustedPointerSlot::new(TrustedPointerMember::<T>::storage_address(member)),
            tag_range: TagRange { first: N, last: N },
        }
    }

    #[inline]
    pub unsafe fn tag_range(self) -> TagRange { self.tag_range }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteProtectedSlot<SlotT> {
    pub base: SlotT,
    pub jit_allocation: *mut WritableJitAllocation,
}

pub type WriteProtectedSlotProtectedPointerSlot =
    WriteProtectedSlot<OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>>;

impl<SlotT: Copy> WriteProtectedSlot<SlotT> {
    #[inline]
    pub unsafe fn new(jit_allocation: *mut WritableJitAllocation, ptr: usize) -> Self
    where
        SlotT: New,
    {
        Self { base: <SlotT as New>::new(ptr), jit_allocation }
    }
}

impl WriteProtectedSlot<CompressedObjectSlot> {
    #[inline]
    pub unsafe fn relaxed_load(self, cage_base: PtrComprCageBase) -> TaggedObject {
        self.base.relaxed_load_with_cage_base(cage_base)
    }

    #[inline]
    pub unsafe fn relaxed_store(self, value: TaggedObject) {
        WritableJitAllocation::write_header_slot_usize(
            self.jit_allocation,
            self.base.base.address(),
            value,
            RELAXED_STORE,
        );
    }
}

impl WriteProtectedSlotProtectedPointerSlot {
    #[inline]
    pub unsafe fn relaxed_load(self, cage_base: PtrComprCageBase) -> TaggedObject {
        self.base.base.relaxed_load_with_cage_base(cage_base)
    }

    #[inline]
    pub unsafe fn relaxed_store(self, value: TaggedObject) {
        WritableJitAllocation::write_header_slot_usize(
            self.jit_allocation,
            self.base.base.base.address(),
            value,
            RELAXED_STORE,
        );
    }
}

impl FullObjectSlot {
    // Include the non-inl header before the rest of the headers.

    //
    // FullObjectSlot implementation.
    //

    #[inline]
    pub unsafe fn with_object(object: *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>) -> Self {
        Self { base: SlotBaseFullObjectSlot::new(&raw mut (*object).ptr as usize) }
    }

    #[inline]
    pub unsafe fn deref(self) -> TaggedObject { TaggedObject::with_o(*self.base.location()) }

    #[inline]
    pub unsafe fn load(self) -> TaggedObject { self.deref() }

    #[inline]
    pub unsafe fn load_with_cage_base(self, cage_base: PtrComprCageBase) -> TaggedObject { self.load() }

    #[inline]
    pub unsafe fn store(self, value: TaggedObject) { *self.base.location() = value.base.ptr(); }

    #[inline]
    pub unsafe fn relaxed_load(self) -> TaggedObject {
        TaggedObject::with_o(AsAtomicImpl::<isize>::relaxed_load_usize(self.base.location()))
    }

    #[inline]
    pub unsafe fn relaxed_load_with_cage_base(self, cage_base: PtrComprCageBase) -> TaggedObject { self.relaxed_load() }

    #[inline]
    pub unsafe fn relaxed_load_raw(self) -> usize { AsAtomicImpl::<isize>::relaxed_load_usize(self.base.location()) }

    #[inline]
    pub unsafe fn raw_to_tagged(cage_base: PtrComprCageBase, raw: usize) -> TaggedObject { TaggedObject::with_o(raw) }

    #[inline]
    pub unsafe fn relaxed_store(self, value: TaggedObject) {
        AsAtomicImpl::<isize>::relaxed_store::<usize, AsAtomicImplCastHelper<isize, usize>>(
            self.base.location(),
            value.base.ptr(),
        );
    }

    #[inline]
    pub unsafe fn relaxed_compare_and_swap(self, old: TaggedObject, target: TaggedObject) -> TaggedObject {
        let result = AsAtomicImpl::<isize>::relaxed_compare_and_swap::<usize>(
            self.base.location(),
            old.base.ptr(),
            target.base.ptr(),
        );
        TaggedObject::with_o(result)
    }
}

impl FullMaybeObjectSlot {
    //
    // FullMaybeObjectSlot implementation.
    //

    #[inline]
    pub unsafe fn deref(self) -> TaggedMaybeObject { TaggedMaybeObject::with_ptr(*self.base.location()) }

    #[inline]
    pub unsafe fn store(self, value: TaggedMaybeObject) { *self.base.location() = value.base.ptr(); }

    #[inline]
    pub unsafe fn relaxed_load(self) -> TaggedMaybeObject {
        TaggedMaybeObject::with_ptr(AsAtomicImpl::<isize>::relaxed_load_usize(self.base.location()))
    }

    #[inline]
    pub unsafe fn relaxed_load_with_cage_base(self, cage_base: PtrComprCageBase) -> TaggedMaybeObject {
        self.relaxed_load()
    }

    #[inline]
    pub unsafe fn relaxed_load_raw(self) -> usize { AsAtomicImpl::<isize>::relaxed_load_usize(self.base.location()) }

    #[inline]
    pub unsafe fn raw_to_tagged(cage_base: PtrComprCageBase, raw: usize) -> TaggedObject { TaggedObject::with_o(raw) }

    #[inline]
    pub unsafe fn relaxed_store(self, value: TaggedMaybeObject) {
        AsAtomicImpl::<isize>::relaxed_store::<usize, AsAtomicImplCastHelper<isize, usize>>(
            self.base.location(),
            value.base.ptr(),
        );
    }
}

impl FullHeapObjectSlot {
    //
    // FullHeapObjectSlot implementation.
    //

    #[inline]
    pub unsafe fn deref(self) -> TaggedHeapObjectReference {
        cast::<TaggedMaybeObject, TaggedHeapObjectReference, UnionHeapObjectWeakHeapObject, UnionHeapObject>(
            TaggedMaybeObject::with_ptr(*self.base.location()),
        )
    }

    #[inline]
    pub unsafe fn store(self, value: TaggedHeapObjectReference) { *self.base.location() = value.base.ptr(); }

    #[inline]
    pub unsafe fn to_heap_object(self) -> TaggedHeapObject {
        let value = *self.base.location();
        cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(value))
    }
}

impl ExternalPointerSlot {
    #[inline]
    pub unsafe fn init_lazily_initialized(this: *mut Self) {
        (*this).relaxed_store_handle(NULL_EXTERNAL_POINTER_HANDLE);
    }

    #[inline]
    pub unsafe fn init(
        this: *mut Self,
        mut isolate: IsolateForSandbox,
        host: TaggedHeapObject,
        value: usize,
        tag: ExternalPointerTag,
    ) {
        let table = IsolateForSandbox::get_external_pointer_table_for(&raw mut isolate, TagRange::new(tag));
        let handle = ExternalPointerTable::allocate_and_initialize_entry(
            table,
            IsolateForSandbox::get_external_pointer_table_space_for(
                &raw mut isolate,
                TagRange::new(tag),
                host.address(),
            ),
            value,
            tag,
        );
        // Use a release_store to ensure that the store of the pointer into the
        // table is not reordered after the store of the handle. Otherwise, other
        // threads may access an uninitialized table entry and crash.
        (*this).release_store_handle(handle);
    }

    /// When pointer compression is enabled, the slot stores a handle to an entry
    /// in an ExternalPointerTable. These methods allow access to the underlying
    /// handle while the load/store methods below resolve the handle to the real
    /// pointer. Handles should generally be accessed atomically as they may be
    /// accessed from other threads, for example GC marking threads.
    #[inline]
    pub unsafe fn relaxed_load_handle(self) -> u32 { AsAtomicImpl::<i32>::relaxed_load_u32(self.handle_location()) }

    #[inline]
    pub unsafe fn relaxed_store_handle(self, handle: u32) {
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(self.handle_location(), handle);
    }

    #[inline]
    pub unsafe fn release_store_handle(self, handle: u32) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(self.handle_location(), handle);
    }

    #[inline]
    pub unsafe fn load(this: *mut Self, mut isolate: IsolateForSandbox) -> usize {
        let table = IsolateForSandbox::get_external_pointer_table_for(&raw mut isolate, (*this).tag_range)
            as *const ExternalPointerTable;
        let handle = (*this).relaxed_load_handle();
        ExternalPointerTable::get(table, handle, (*this).tag_range)
    }

    /// Loads tag value from the external pointer table.
    #[inline]
    pub unsafe fn load_tag(this: *mut Self, mut isolate: IsolateForSandbox) -> ExternalPointerTag {
        let table = IsolateForSandbox::get_external_pointer_table_for(&raw mut isolate, (*this).tag_range)
            as *const ExternalPointerTable;
        let handle = (*this).relaxed_load_handle();
        ExternalPointerTable::get_tag(table, handle)
    }

    /// The ReadOnlySerializer replaces the RawContent in-place.
    #[inline]
    pub unsafe fn replace_content_with_index_for_serialization(
        this: *mut Self,
        no_gc: PerThreadAssertScopeEmpty<false>,
        index: u32,
    ) {
        (*this).relaxed_store_handle(index);
    }

    #[inline]
    pub unsafe fn get_content_as_index_after_deserialization(
        this: *mut Self,
        no_gc: PerThreadAssertScopeEmpty<false>,
    ) -> u32 {
        (*this).relaxed_load_handle()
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
    pub unsafe fn relaxed_load_handle(self) -> u32 { AsAtomicImpl::<i32>::relaxed_load_u32(self.base.location()) }

    #[inline]
    pub unsafe fn release_store_handle(self, handle: u32) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(self.base.location(), handle);
    }

    #[inline]
    pub unsafe fn relaxed_store_handle(self, handle: u32) {
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(self.base.location(), handle);
    }

    #[inline]
    pub unsafe fn init(self) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            self.base.location(),
            NULL_CPP_HEAP_POINTER_HANDLE,
        );
    }
}

impl TrustedPointerSlot {
    /// Even though only HeapObjects can be stored into an TrustedPointerSlot,
    /// these slots can be empty (containing NULL_TRUSTED_POINTER_HANDLE), in which
    /// case load() will return Smi::zero().
    #[inline]
    pub unsafe fn load(this: *const Self, isolate: IsolateForSandbox) -> TaggedObject {
        Self::relaxed_load(this, isolate)
    }

    #[inline]
    pub unsafe fn store(self, value: Tagged<ExposedTrustedObject>) { self.release_store(value); }

    /// Load the value of this slot.
    /// The isolate parameter is required unless using the kCodeTag tag, as these
    /// object use a different pointer table.
    #[inline]
    pub unsafe fn relaxed_load(this: *const Self, isolate: IsolateForSandbox) -> TaggedObject {
        let handle = (*this).relaxed_load_handle();
        (*this).resolve_handle_require_exact_match(handle, isolate)
    }

    #[inline]
    pub unsafe fn relaxed_load_allow_unpublished(this: *const Self, isolate: IsolateForSandbox) -> TaggedObject {
        let handle = (*this).relaxed_load_handle();
        Self::resolve_handle_allow_unpublished_entries(this, handle, isolate)
    }

    #[inline]
    pub unsafe fn release_store(self, value: Tagged<ExposedTrustedObject>) {
        let handle = HeapObject::read_field::<u32>(
            value.arrow() as *const HeapObject,
            offset_of!(ExposedTrustedObject, self_trusted_pointer),
        );
        self.release_store_handle(handle);
    }

    #[inline]
    pub unsafe fn relaxed_load_handle(self) -> u32 { AsAtomicImpl::<i32>::relaxed_load_u32(self.base.location()) }

    #[inline]
    pub unsafe fn relaxed_store_handle(self, handle: u32) {
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(self.base.location(), handle);
    }

    #[inline]
    pub unsafe fn release_store_handle(self, handle: u32) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(self.base.location(), handle);
    }

    /// Whether this slot is empty, i.e. contains a null handle.
    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.relaxed_load_handle() == NULL_TRUSTED_POINTER_HANDLE }

    #[inline]
    pub unsafe fn resolve_handle_allow_unpublished_entries(
        this: *const Self,
        handle: u32,
        isolate: IsolateForSandbox,
    ) -> TaggedObject {
        // TODO(saelo) Maybe come up with a different entry encoding scheme that
        // returns Smi::zero for kNullCodePointerHandle?
        if handle == 0 {
            return TaggedObject::from_tagged_impl(Smi::zero().base);
        }
        Self::resolve_trusted_pointer_handle_allow_unpublished_entries(this, handle, isolate)
    }

    #[inline]
    pub unsafe fn resolve_handle_require_exact_match(self, handle: u32, isolate: IsolateForSandbox) -> TaggedObject {
        // TODO(saelo) Maybe come up with a different entry encoding scheme that
        // returns Smi::zero for kNullCodePointerHandle?
        if handle == 0 {
            return TaggedObject::from_tagged_impl(Smi::zero().base);
        }
        self.resolve_trusted_pointer_handle_require_exact_match(handle, isolate)
    }

    /// Retrieve the object referenced through the given trusted pointer handle
    /// from the trusted pointer table.
    #[inline]
    pub unsafe fn resolve_trusted_pointer_handle_allow_unpublished_entries(
        this: *const Self,
        handle: u32,
        mut isolate: IsolateForSandbox,
    ) -> TaggedObject {
        let table = IsolateForSandbox::get_trusted_pointer_table_for(&raw mut isolate, (*this).tag_range)
            as *const TrustedPointerTable;
        TaggedObject::with_o(TrustedPointerTable::get_maybe_unpublished(table, handle, (*this).tag_range))
    }

    #[inline]
    pub unsafe fn resolve_trusted_pointer_handle_require_exact_match(
        self,
        handle: u32,
        mut isolate: IsolateForSandbox,
    ) -> TaggedObject {
        let table = IsolateForSandbox::get_trusted_pointer_table_for(&raw mut isolate, self.tag_range)
            as *const TrustedPointerTable;
        TaggedObject::with_o(TrustedPointerTable::get(table, handle, self.tag_range))
    }
}

/// Fills `start` with `count` `value`s.
#[inline]
pub unsafe fn memset_tagged(start: *mut u32, value: TaggedMaybeObject, count: usize) {
    // compress_any since many callers pass values which are not valid objects.
    let raw_value = V8HeapCompressionSchemeImpl::<MainCage>::compress_any(value.base.ptr());
    fill_n::<*mut u32, usize, u32>(start, count, &raw const raw_value);
}

/// Fills `start` with `count` `value`s using relaxed atomic stores.
#[inline]
pub unsafe fn relaxed_memset_tagged(start: *mut u32, value: TaggedMaybeObject, count: usize) {
    // compress_any since many callers pass values which are not valid objects.
    let raw_value = V8HeapCompressionSchemeImpl::<MainCage>::compress_any(value.base.ptr());
    relaxed_memset(start, raw_value, count);
}

/// Fills `start` with `count` `value`s.
#[inline]
pub unsafe fn memset_tagged_slot_base<T: Copy>(start: SlotBase<T, u32, 4>, value: TaggedMaybeObject, count: usize) {
    memset_tagged(start.location(), value, count);
}

/// Fills `start` with `count` `value`s using relaxed atomic stores.
#[inline]
pub unsafe fn relaxed_memset_tagged_compressed_object_slot(
    start: SlotBaseCompressedObjectSlot,
    value: TaggedMaybeObject,
    count: usize,
) {
    relaxed_memset_tagged(start.location(), value, count);
}

/// Fills `start` with `count` `value`s.
#[inline]
pub unsafe fn memset_pointer(start: FullObjectSlot, value: TaggedObject, count: usize) {
    fill_n::<*mut usize, usize, usize>(start.base.location(), count, &value.base.ptr());
}
