// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-primitive-array-inl.h, src/objects/fixed-primitive-array.h

use crate::lib::math::isnan_f64;
use crate::lib::optional::optional;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{check, fatal_no_security_impact};
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::base::numerics::checked_math::CheckedNumeric;
use crate::src::base::numerics::safe_conversions_impl::IntegerRepresentation;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationAlignment, AllocationHint, AllocationType, HOLE_NAN_INT64, ReleaseStoreTag,
    UNDEFINED_NAN_INT64, object_pointer_align,
};
use crate::src::execution::isolate;
use crate::src::execution::isolate::{Isolate, RootsTable};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleByteArrayFixedUInt16Array, HandleTrustedByteArray, handle, handle_local_isolate,
};
use crate::src::heap::factory_base;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{EmptyFixedArray, FactoryBase};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::json::json_parser::JsonParserBuildJsonArrayClosure;
use crate::src::objects::casting::{cast, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::fixed_array::{
    Capacity, FillWithHoles, FixedArray, IsTheHole, MoveElements, SetCapacity, SetTheHole, SizeFor,
};
use crate::src::objects::fixed_array_base::{
    FixedArrayBase, Length, Length_2, MAX_FIXED_ARRAY_CAPACITY, SetLength, TrustedFixedArrayBase, Ulength,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_field::UnalignedDoubleMember;
use crate::src::objects::union::Union;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::memcopy::mem_move;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveArrayBase<Derived, ElementT_, Super = FixedArrayBase> {
    pub base: Super,
    pub _of: std::marker::PhantomData<(Derived, ElementT_)>,
}

pub type PrimitiveArrayBaseTrustedByteArray = PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>;

impl<Derived: Copy, ElementT_: Copy, Super: Copy> PrimitiveArrayBase<Derived, ElementT_, Super> {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut Derived { this as *mut Derived }

    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const Derived { this as *const Derived }

    /// TODO(375937549): Convert to use uint32_t.
    #[inline]
    pub unsafe fn size_for(length: i32) -> i32
    where
        Self: OffsetOfElementAt,
    {
        object_pointer_align!(<Self as OffsetOfElementAt>::offset_of_element_at(length))
    }

    /// Due to right-trimming (which creates a filler object before publishing the
    /// length through a release-store, see Heap::right_trim_array), concurrent
    /// visitors need to read the length with acquire semantics.
    #[inline]
    pub unsafe fn allocated_size(this: *const Self) -> i32
    where
        Self: OffsetOfElementAt,
        Super: Length_2,
    {
        Self::size_for(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut <Super as Length_2>::length(
            this as *const Super,
            ACQUIRE_LOAD,
        )) as i32)
    }

    pub unsafe fn allocate<const N: u16>(
        isolate: *mut Isolate,
        length: u32,
        no_gc_out: *mut optional<PerThreadAssertScopeEmpty<false>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<Derived>
    where
        Self: OffsetOfElementAt,
        Super: SetLength,
    {
        // Note 0-length is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-length instances.
        let xs = unchecked_cast_heap_object::<Tagged<Derived>>(FactoryBase::<Factory>::allocate_raw_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Self::size_for(length as i32),
            allocation,
            AllocationHint::new(),
            alignment,
        ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let map = cast::<TaggedObject, Tagged<Map>, Map, Object>(roots.object_at(RootIndex::root_index(N)));
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.arrow() as *mut HeapObject,
            isolate,
            map,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        <Super as SetLength>::set_length(xs.arrow() as *mut Super, length);
        handle::<Tagged<Derived>, Derived>(xs, isolate)
    }

    pub unsafe fn allocate_local_isolate<const N: u16>(
        isolate: *mut LocalIsolate,
        length: u32,
        no_gc_out: *mut optional<PerThreadAssertScopeEmpty<false>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<Derived>
    where
        Self: OffsetOfElementAt,
        Super: SetLength,
    {
        // Note 0-length is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-length instances.
        let xs = unchecked_cast_heap_object::<Tagged<Derived>>(FactoryBase::<LocalFactory>::allocate_raw_array(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            Self::size_for(length as i32),
            allocation,
            AllocationHint::new(),
            alignment,
        ));
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        let map = cast::<TaggedObject, Tagged<Map>, Map, Object>(roots.object_at(RootIndex::root_index(N)));
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.arrow() as *mut HeapObject,
            isolate,
            map,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        <Super as SetLength>::set_length(xs.arrow() as *mut Super, length);
        handle_local_isolate::<Tagged<Derived>, Derived>(xs, isolate)
    }
}

impl PrimitiveArrayBase<FixedDoubleArray, f64> {
    #[inline]
    pub unsafe fn length_field(this: *const Self) -> *const u32 {
        &raw const (*(Self::derived_const(this) as *const FixedArrayBase)).length
    }

    pub const ELEMENT_SIZE: i32 = size_of::<UnalignedDoubleMember>() as i32;

    /// length() / set_length() are inherited from (Trusted)FixedArrayBase. For
    /// primitive arrays capacity() is an alias for length().
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::new(*Self::length_field(this))
    }

    #[inline]
    pub unsafe fn offset_of_element_at_fixed_double_array(index: i32) -> i32 {
        FixedDoubleArray::offset_of_data_start().wrapping_add(index.wrapping_mul(Self::ELEMENT_SIZE))
    }

    /// Gives access to raw memory which stores the array's data.
    /// Note that on 32-bit archs and on 64-bit platforms with pointer compression
    /// the pointers to 8-byte size elements are not guaranteed to be aligned.
    #[inline]
    pub unsafe fn begin_fixed_double_array(this: *mut Self) -> *mut UnalignedDoubleMember {
        (FixedDoubleArray::values(Self::derived(this)) as *mut UnalignedDoubleMember).add(0)
    }
}

pub const ELEMENT_SIZE: i32 = size_of::<u8>() as i32;

impl<Derived: Copy, ElementT_: Copy> PrimitiveArrayBase<Derived, ElementT_> {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32, tag: ReleaseStoreTag) {
        FixedArrayBase::set_length_with_tag(this as *mut FixedArrayBase, value, tag);
    }
}

/// Maximal allowed length, in number of elements. Chosen s.t. the byte size
/// fits into a Smi which is necessary for being able to create a free space
/// filler.
pub const MAX_LENGTH: u32 = MAX_FIXED_ARRAY_CAPACITY;

impl Capacity for PrimitiveArrayBase<FixedDoubleArray, f64> {
    #[inline(always)]
    unsafe fn capacity(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        <PrimitiveArrayBase<FixedDoubleArray, f64>>::capacity(this)
    }
}

impl<Derived: Copy, ElementT_: Copy> SetCapacity for PrimitiveArrayBase<Derived, ElementT_> {
    #[inline(always)]
    unsafe fn set_capacity(this: *mut Self, value: u32, tag: ReleaseStoreTag) {
        <PrimitiveArrayBase<Derived, ElementT_>>::set_capacity(this, value, tag)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDoubleArray {
    pub base: PrimitiveArrayBase<FixedDoubleArray, f64>,
    pub flexible_array_member_data: [UnalignedDoubleMember; 0],
}

impl FixedDoubleArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::FixedDoubleArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn values(this: *mut Self) -> *mut [UnalignedDoubleMember; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteArray {
    pub base: PrimitiveArrayBase<ByteArray, u8>,
    pub flexible_array_member_data: [u8; 0],
}

impl ByteArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::ByteArrayMap;

    /// Given the full object size in bytes, return the length that should be
    /// passed to New s.t. an object of the same size is created.
    #[inline]
    pub unsafe fn length_for(size_in_bytes: i32) -> u32 {
        size_in_bytes.wrapping_sub(Self::offset_of_data_start()) as u32
    }

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn values_const(this: *const Self) -> *const [u8; 0] { &raw const (*this).flexible_array_member_data }

    #[inline]
    pub unsafe fn values(this: *mut Self) -> *mut [u8; 0] { &raw mut (*this).flexible_array_member_data }
}

pub trait OffsetOfDataStart: Sized {
    unsafe fn offset_of_data_start() -> i32;
}

pub trait Values_2: Sized {
    unsafe fn values(this: *const Self) -> *const [u8; 0];
}

pub trait Values: Sized {
    unsafe fn values(this: *mut Self) -> *mut [u8; 0];
}

impl OffsetOfDataStart for ByteArray {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { ByteArray::offset_of_data_start() }
}

impl Values_2 for ByteArray {
    #[inline(always)]
    unsafe fn values(this: *const Self) -> *const [u8; 0] { ByteArray::values_const(this) }
}

impl Values for ByteArray {
    #[inline(always)]
    unsafe fn values(this: *mut Self) -> *mut [u8; 0] { ByteArray::values(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedByteArray {
    pub base: PrimitiveArrayBaseTrustedByteArray,
    pub flexible_array_member_data: [u8; 0],
}

impl TrustedByteArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::TrustedByteArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start_trusted_byte_array() -> i32 {
        offset_of!(Self, flexible_array_member_data) as i32
    }

    #[inline]
    pub unsafe fn offset_of_data_start_trusted_fixed_address_array() -> i32 {
        offset_of!(TrustedFixedAddressArray, base.base.flexible_array_member_data) as i32
    }

    #[inline]
    pub unsafe fn values_const(this: *const Self) -> *const [u8; 0] { &raw const (*this).flexible_array_member_data }

    #[inline]
    pub unsafe fn values(this: *mut Self) -> *mut [u8; 0] { &raw mut (*this).flexible_array_member_data }
}

impl OffsetOfDataStart for TrustedByteArray {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { TrustedByteArray::offset_of_data_start_trusted_byte_array() }
}

impl Values_2 for TrustedByteArray {
    #[inline(always)]
    unsafe fn values(this: *const Self) -> *const [u8; 0] { TrustedByteArray::values_const(this) }
}

impl Values for TrustedByteArray {
    #[inline(always)]
    unsafe fn values(this: *mut Self) -> *mut [u8; 0] { TrustedByteArray::values(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedIntegerArrayBase<T, Base> {
    pub base: Base,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, Base: Copy> FixedIntegerArrayBase<T, Base> {
    /// Code Generation support.
    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32
    where
        Base: OffsetOfDataStart,
    {
        <Base as OffsetOfDataStart>::offset_of_data_start().wrapping_add(index.wrapping_mul(size_of::<T>() as i32))
    }

    pub unsafe fn get_element_address(this: *const Self, index: u32) -> usize
    where
        Base: Values_2,
    {
        (<Base as Values_2>::values(this as *const Base) as *const u8).add(index as usize * size_of::<T>()) as usize
    }

    /// Get/set the contents of this array.
    pub unsafe fn get(this: *const Self, index: u32) -> T
    where
        Base: Values_2,
    {
        read_unaligned_value::<T>(Self::get_element_address(this, index))
    }

    pub unsafe fn set(this: *mut Self, index: u32, value: T)
    where
        Base: Values_2,
    {
        write_unaligned_value::<T>(Self::get_element_address(this, index), value);
    }

    #[inline]
    pub unsafe fn length<U: Copy>(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32>
    where
        U: Length,
    {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut <U as Length>::length(this as *const U));
        StrongAlias::from_move((len as usize / size_of::<T>()) as u32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedAddressArray {
    pub base: FixedIntegerArrayBase<usize, TrustedByteArray>,
}

impl<Derived: Copy, ElementT_: Copy, Super: Copy> SizeFor for PrimitiveArrayBase<Derived, ElementT_, Super>
where
    Self: OffsetOfElementAt,
{
    #[inline(always)]
    unsafe fn size_for(length: i32) -> i32 { PrimitiveArrayBase::<Derived, ElementT_, Super>::size_for(length) }
}

impl<Derived: Copy, Super: Copy> PrimitiveArrayBase<Derived, u8, Super> {
    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32
    where
        Derived: OffsetOfDataStart,
    {
        <Derived as OffsetOfDataStart>::offset_of_data_start().wrapping_add(index * ELEMENT_SIZE)
    }

    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> u8
    where
        Derived: Values_2,
    {
        *(<Derived as Values_2>::values(Self::derived_const(this)) as *const u8).offset(index as isize)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut u8
    where
        Derived: Values,
    {
        (<Derived as Values>::values(Self::derived(this)) as *mut u8).add(0)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u8
    where
        Derived: Values,
        Super: Ulength,
    {
        (<Derived as Values>::values(Self::derived(this)) as *mut u8)
            .offset(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut <Super as Ulength>::ulength(
                this as *const Super,
            )) as isize)
    }
}

pub trait OffsetOfElementAt: Sized {
    unsafe fn offset_of_element_at(index: i32) -> i32;
}

impl<Derived: Copy, Super: Copy> OffsetOfElementAt for PrimitiveArrayBase<Derived, u8, Super>
where
    Derived: OffsetOfDataStart,
{
    #[inline(always)]
    unsafe fn offset_of_element_at(index: i32) -> i32 {
        PrimitiveArrayBase::<Derived, u8, Super>::offset_of_element_at(index)
    }
}

impl OffsetOfElementAt for PrimitiveArrayBase<FixedDoubleArray, f64> {
    #[inline(always)]
    unsafe fn offset_of_element_at(index: i32) -> i32 {
        <PrimitiveArrayBase<FixedDoubleArray, f64>>::offset_of_element_at_fixed_double_array(index)
    }
}

impl PrimitiveArrayBase<ByteArray, u8> {
    #[inline]
    pub unsafe fn set(this: *mut Self, index: i32, value: u8) {
        *(ByteArray::values(Self::derived(this)) as *mut u8).offset(index as isize) = value;
    }
}

impl PrimitiveArrayBaseTrustedByteArray {
    #[inline]
    pub unsafe fn data_size(this: *const Self) -> i32 {
        let data_size = Self::size_for(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(
            &mut TrustedFixedArrayBase::ulength(this as *const TrustedFixedArrayBase),
        ) as i32)
        .wrapping_sub(TrustedByteArray::offset_of_data_start_trusted_byte_array());
        data_size
    }
}

pub trait Allocate<IsolateT, Derived, const N: u16>: Sized {
    unsafe fn allocate(
        isolate: *mut IsolateT,
        length: u32,
        no_gc_out: *mut optional<PerThreadAssertScopeEmpty<false>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<Derived>;
}

impl<Derived: Copy, ElementT_: Copy, Super: Copy, const N: u16> Allocate<Isolate, Derived, N>
    for PrimitiveArrayBase<Derived, ElementT_, Super>
where
    Self: OffsetOfElementAt,
    Super: SetLength,
{
    #[inline(always)]
    unsafe fn allocate(
        isolate: *mut Isolate,
        length: u32,
        no_gc_out: *mut optional<PerThreadAssertScopeEmpty<false>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<Derived> {
        PrimitiveArrayBase::<Derived, ElementT_, Super>::allocate::<N>(
            isolate, length, no_gc_out, allocation, alignment,
        )
    }
}

impl<Derived: Copy, ElementT_: Copy, Super: Copy, const N: u16> Allocate<LocalIsolate, Derived, N>
    for PrimitiveArrayBase<Derived, ElementT_, Super>
where
    Self: OffsetOfElementAt,
    Super: SetLength,
{
    #[inline(always)]
    unsafe fn allocate(
        isolate: *mut LocalIsolate,
        length: u32,
        no_gc_out: *mut optional<PerThreadAssertScopeEmpty<false>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<Derived> {
        PrimitiveArrayBase::<Derived, ElementT_, Super>::allocate_local_isolate::<N>(
            isolate, length, no_gc_out, allocation, alignment,
        )
    }
}

impl FixedDoubleArray {
    /// Note this returns FixedArrayBase due to canonicalization to
    /// empty_fixed_array.
    #[inline]
    pub unsafe fn make<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArrayBase>
    where
        FactoryBase<T>: EmptyFixedArray,
        IsolateT: isolate::Factory<T>,
        PrimitiveArrayBase<Self, f64>: Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>,
    {
        if length > MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle::from_handle::<FixedArray>(<FactoryBase<T> as EmptyFixedArray>::empty_fixed_array(
                <IsolateT as isolate::Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            ));
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        Handle::from_handle::<Self>(cast::<Handle<Self>, Handle<Self>, Self, Self>(
            <PrimitiveArrayBase<Self, f64> as Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>>::allocate(
                isolate,
                length,
                &raw mut no_gc,
                allocation,
                AllocationAlignment::TaggedAligned,
            ),
        ))
    }

    #[inline]
    pub unsafe fn make_isolate<T: Copy>(
        isolate: *mut Isolate,
        length: u32,
        elements_callback: JsonParserBuildJsonArrayClosure<T>,
        allocation: AllocationType,
    ) -> Handle<FixedArrayBase> {
        if length > MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle::from_handle::<FixedArray>(FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let array = cast::<Handle<Self>, Handle<Self>, Self, Self>(<PrimitiveArrayBase<Self, f64>>::allocate::<
            { Self::MAP_ROOT_INDEX as u16 },
        >(
            isolate,
            length,
            &raw mut no_gc,
            allocation,
            AllocationAlignment::TaggedAligned,
        ));
        for i in 0..length {
            Self::set(
                array.arrow().arrow(),
                i,
                JsonParserBuildJsonArrayClosure::<T>::call(&raw const elements_callback, i),
            );
        }
        Handle::from_handle::<Self>(array)
    }

    /// Setter and getter for elements.
    #[inline]
    pub unsafe fn get_scalar(this: *mut Self, index: u32) -> f64 {
        UnalignedDoubleMember::value((Self::values(this) as *mut UnalignedDoubleMember).offset(index as isize))
    }

    #[inline]
    pub unsafe fn get_representation(this: *mut Self, index: u32) -> usize {
        UnalignedDoubleMember::value_as_bits((Self::values(this) as *mut UnalignedDoubleMember).offset(index as isize))
    }

    #[inline]
    pub unsafe fn get(array: Tagged<Self>, index: u32, isolate: *mut Isolate) -> Handle<Object> {
        if Self::is_the_hole(array.arrow(), index) {
            Handle::<Object>::from_handle::<TheHole>(FactoryBase::<Factory>::the_hole_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        } else if Self::is_undefined(array.arrow(), index) {
            Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        } else {
            Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::get_scalar(array.arrow(), index),
            ))
        }
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, mut value: f64) {
        if isnan_f64(value) {
            value = f64::NAN;
        }
        UnalignedDoubleMember::set_value(
            (Self::values(this) as *mut UnalignedDoubleMember).offset(index as isize),
            value,
        );
    }

    #[inline]
    pub unsafe fn set_raw(this: *mut Self, index: u32, value: Float64) {
        UnalignedDoubleMember::set_value_as_bits(
            (Self::values(this) as *mut UnalignedDoubleMember).offset(index as isize),
            value.get_bits(),
        );
    }

    #[inline]
    pub unsafe fn set_undefined(this: *mut Self, index: u32) {
        UnalignedDoubleMember::set_value_as_bits(
            (Self::values(this) as *mut UnalignedDoubleMember).offset(index as isize),
            UNDEFINED_NAN_INT64,
        );
    }

    #[inline]
    pub unsafe fn is_undefined(this: *mut Self, index: u32) -> bool {
        Self::get_representation(this, index) == UNDEFINED_NAN_INT64
    }

    #[inline]
    pub unsafe fn set_the_hole_isolate(this: *mut Self, isolate: *mut Isolate, index: u32) {
        Self::set_the_hole(this, index);
    }
}

impl SetTheHole for FixedDoubleArray {
    #[inline(always)]
    unsafe fn set_the_hole(this: *mut Self, isolate: *mut Isolate, index: u32) {
        FixedDoubleArray::set_the_hole_isolate(this, isolate, index)
    }
}

impl FixedDoubleArray {
    #[inline]
    pub unsafe fn set_the_hole(this: *mut Self, index: u32) {
        UnalignedDoubleMember::set_value_as_bits(
            (Self::values(this) as *mut UnalignedDoubleMember).offset(index as isize),
            HOLE_NAN_INT64,
        );
    }

    #[inline]
    pub unsafe fn is_the_hole_isolate(this: *mut Self, isolate: *mut Isolate, index: u32) -> bool {
        Self::is_the_hole(this, index)
    }
}

impl IsTheHole for FixedDoubleArray {
    #[inline(always)]
    unsafe fn is_the_hole(this: *mut Self, isolate: *mut Isolate, index: u32) -> bool {
        FixedDoubleArray::is_the_hole_isolate(this, isolate, index)
    }
}

impl FixedDoubleArray {
    #[inline]
    pub unsafe fn is_the_hole(this: *mut Self, index: u32) -> bool {
        Self::get_representation(this, index) == HOLE_NAN_INT64
    }

    #[inline]
    pub unsafe fn move_elements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: u32,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        mem_move(
            (Self::values(this) as *mut UnalignedDoubleMember).offset(dst_index as isize) as *mut rt::c_void,
            (Self::values(this) as *mut UnalignedDoubleMember).offset(src_index as isize) as *const rt::c_void,
            len.wrapping_mul(<PrimitiveArrayBase<Self, f64>>::ELEMENT_SIZE as u32) as usize,
        );
    }
}

impl MoveElements for FixedDoubleArray {
    #[inline(always)]
    unsafe fn move_elements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: u32,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        FixedDoubleArray::move_elements(this, isolate, dst_index, src_index, len, mode)
    }
}

impl FixedDoubleArray {
    #[inline]
    pub unsafe fn fill_with_holes(this: *mut Self, from: u32, to: u32) {
        for i in from..to {
            Self::set_the_hole(this, i);
        }
    }
}

impl FillWithHoles for FixedDoubleArray {
    #[inline(always)]
    unsafe fn fill_with_holes(this: *mut Self, from: u32, to: u32) { FixedDoubleArray::fill_with_holes(this, from, to) }
}

impl ByteArray {
    #[inline]
    pub unsafe fn make<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<Self>
    where
        IsolateT: RootsTable + isolate::Factory<T>,
        FactoryBase<T>: factory_base::Isolate<IsolateT>,
        PrimitiveArrayBase<Self, u8>: Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>,
    {
        if length > MAX_LENGTH {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        } else if length == 0 {
            return FactoryBase::<T>::empty_byte_array::<IsolateT>(
                <IsolateT as isolate::Factory<T>>::factory(isolate) as *mut FactoryBase<T>
            );
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result =
            cast::<Handle<Self>, Handle<Self>, Self, Self>(<PrimitiveArrayBase<Self, u8> as Allocate<
                IsolateT,
                Self,
                { Self::MAP_ROOT_INDEX as u16 },
            >>::allocate(
                isolate, length, &raw mut no_gc, allocation, alignment
            ));
        let padding_size =
            <PrimitiveArrayBase<Self, u8>>::size_for(length as i32)
                .wrapping_sub(<PrimitiveArrayBase<Self, u8>>::offset_of_element_at(length as i32));
        rt::memset(
            (Self::values(result.arrow().arrow()) as *mut u8).offset(length as isize) as *mut rt::c_void,
            0i32,
            padding_size as usize,
        );
        result
    }
}

impl TrustedByteArray {
    #[inline]
    pub unsafe fn make<IsolateT: Copy>(
        isolate: *mut IsolateT,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle<Self>
    where
        PrimitiveArrayBaseTrustedByteArray: Allocate<IsolateT, Self, { Self::MAP_ROOT_INDEX as u16 }>,
    {
        if length > MAX_LENGTH {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        }
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result =
            trusted_cast::<Handle<Self>, Handle<Self>, Self, Self>(<PrimitiveArrayBaseTrustedByteArray as Allocate<
                IsolateT,
                Self,
                { Self::MAP_ROOT_INDEX as u16 },
            >>::allocate(
                isolate,
                length,
                &raw mut no_gc,
                allocation_type,
                AllocationAlignment::TaggedAligned,
            ));
        let padding_size = PrimitiveArrayBaseTrustedByteArray::size_for(length as i32)
            .wrapping_sub(PrimitiveArrayBaseTrustedByteArray::offset_of_element_at(length as i32));
        rt::memset(
            (Self::values(result.arrow().arrow()) as *mut u8).offset(length as isize) as *mut rt::c_void,
            0i32,
            padding_size as usize,
        );
        result
    }
}

impl TrustedFixedAddressArray {
    /// {MoreArgs...} allows passing the `AllocationType` if `Base` is `ByteArray`.
    #[inline]
    pub unsafe fn make(isolate: *mut Isolate, length: u32) -> DirectHandle<Self> {
        DirectHandle::<Self>::from_handle(trusted_cast::<
            HandleTrustedByteArray,
            Handle<Self>,
            Self,
            FixedIntegerArrayBase<usize, TrustedByteArray>,
        >(FixedIntegerArrayBase::<usize, TrustedByteArray>::make_usize(
            isolate, length,
        )))
    }
}

impl<T: Copy> FixedIntegerArrayBase<T, ByteArray> {
    /// {MoreArgs...} allows passing the `AllocationType` if `Base` is `ByteArray`.
    pub unsafe fn make(isolate: *mut Isolate, length: u32, more_args: *mut AllocationType) -> Handle<Self> {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric::<u32>::from_value(length);
        CheckedNumeric::<u32>::mul_assign(&raw mut checked_byte_length, size_of::<T>());
        check!(
            checked_byte_length.assign_if_valid::<{ IntegerRepresentation::Unsigned as i32 }>(&raw mut byte_length),
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        cast::<
            Handle<ByteArray>,
            Handle<FixedIntegerArrayBase<T, ByteArray>>,
            FixedIntegerArrayBase<T, ByteArray>,
            ByteArray,
        >(ByteArray::make::<Isolate, Factory>(
            isolate,
            byte_length,
            *more_args,
            AllocationAlignment::TaggedAligned,
        ))
    }
}

impl FixedIntegerArrayBase<usize, TrustedByteArray> {
    pub unsafe fn make_usize(isolate: *mut Isolate, length: u32) -> HandleTrustedByteArray {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric::<u32>::from_value(length);
        CheckedNumeric::<u32>::mul_assign(&raw mut checked_byte_length, size_of::<usize>());
        check!(
            checked_byte_length.assign_if_valid::<{ IntegerRepresentation::Unsigned as i32 }>(&raw mut byte_length),
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        trusted_cast::<
            Handle<TrustedByteArray>,
            HandleTrustedByteArray,
            FixedIntegerArrayBase<usize, TrustedByteArray>,
            TrustedByteArray,
        >(TrustedByteArray::make::<Isolate>(isolate, byte_length, AllocationType::Trusted))
    }
}

impl FixedIntegerArrayBase<u16, ByteArray> {
    pub unsafe fn make_u16(isolate: *mut Isolate, length: u32) -> HandleByteArrayFixedUInt16Array {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric::<u32>::from_value(length);
        CheckedNumeric::<u32>::mul_assign(&raw mut checked_byte_length, size_of::<u16>());
        check!(
            checked_byte_length.assign_if_valid::<{ IntegerRepresentation::Unsigned as i32 }>(&raw mut byte_length),
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        cast::<Handle<ByteArray>, HandleByteArrayFixedUInt16Array, FixedIntegerArrayBase<u16, ByteArray>, ByteArray>(
            ByteArray::make::<Isolate, Factory>(
                isolate,
                byte_length,
                AllocationType::Young,
                AllocationAlignment::TaggedAligned,
            ),
        )
    }
}
