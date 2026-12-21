// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-primitive-array-inl.h, src/objects/fixed-primitive-array.h

use std::marker::PhantomData;
use crate::lib::math::isnan_f64;
use crate::lib::optional::optional_3;
use crate::src::base::logging::{check, fatal_no_security_impact};
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::base::numerics::checked_math::CheckedNumeric;
use crate::src::base::numerics::safe_conversions_impl::IntegerRepresentation;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationAlignment, AllocationHint, AllocationType, HOLE_NAN_INT64, ReleaseStoreTag,
    UNDEFINED_NAN_INT64, object_pointer_align,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle, handle_local_isolate};
use crate::src::heap::heap::SizeFor;
use crate::src::objects::casting::{cast, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::fixed_array_base::{FixedArrayBase, MAX_FIXED_ARRAY_CAPACITY, TrustedFixedArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_field::UnalignedDoubleMember;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::memcopy::mem_move;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveArrayBase<Derived, ElementT_, Super = FixedArrayBase> {
    pub base: Super,
    pub _of: PhantomData<(Derived, ElementT_)>,
}

rt::derives!([Derived: Copy, ElementT_: Copy, Super: Copy] PrimitiveArrayBase<Derived, ElementT_, Super>, base: Super);

impl<Derived: Copy, ElementT_: Copy, Super: Copy> PrimitiveArrayBase<Derived, ElementT_, Super> {
    #[inline(always)]
    pub unsafe fn derived_mut(&self) -> Ptr<Derived> { self.p().cast() }

    #[inline(always)]
    pub unsafe fn derived(&self) -> Ptr<Derived> { self.p().cast() }
}

impl PrimitiveArrayBase<FixedDoubleArray, f64> {
    #[inline]
    pub unsafe fn length_field(&self) -> Ptr<u32> { self.derived().length.p() }

    pub const ELEMENT_SIZE: i32 = size_of::<UnalignedDoubleMember>() as i32;

    /// length() / set_length() are inherited from (Trusted)FixedArrayBase. For
    /// primitive arrays capacity() is an alias for length().
    #[inline]
    pub unsafe fn capacity(&self) -> SafeHeapObjectSize { SafeHeapObjectSize::from_copy(*self.length_field()) }

    /// TODO(375937549): Convert to use uint32_t.
    #[inline]
    pub unsafe fn size_for(length: i32) -> i32 { object_pointer_align!(Self::offset_of_element_at(length)) }

    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32 {
        FixedDoubleArray::offset_of_data_start().wrapping_add(index.wrapping_mul(Self::ELEMENT_SIZE))
    }

    /// Due to right-trimming (which creates a filler object before publishing the
    /// length through a release-store, see Heap::right_trim_array), concurrent
    /// visitors need to read the length with acquire semantics.
    #[inline]
    pub unsafe fn allocated_size(&self) -> i32 {
        Self::size_for(*Ptr::to(&mut self.length_with_tag(ACQUIRE_LOAD)).value_move() as i32)
    }

    /// Gives access to raw memory which stores the array's data.
    /// Note that on 32-bit archs and on 64-bit platforms with pointer compression
    /// the pointers to 8-byte size elements are not guaranteed to be aligned.
    #[inline]
    pub unsafe fn begin(&self) -> Ptr<UnalignedDoubleMember> {
        self.derived_mut().values().cast::<UnalignedDoubleMember>().add(0)
    }
}

pub const ELEMENT_SIZE: i32 = size_of::<u8>() as i32;

impl<Derived: Copy, ElementT_: Copy> PrimitiveArrayBase<Derived, ElementT_> {
    #[inline]
    pub unsafe fn set_capacity(&self, value: u32, tag: ReleaseStoreTag) { self.set_length_with_tag(value, tag); }

    pub unsafe fn allocate<const N: u16>(
        isolate: Ptr<Isolate>,
        length: u32,
        no_gc_out: Ptr<optional_3<DisallowGarbageCollection>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_2<Derived>
    where
        Self: SizeFor,
    {
        // Note 0-length is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-length instances.
        // DCHECK_LE(length, kMaxLength);
        // DCHECK(!no_gc_out->has_value());
        let xs = unchecked_cast_heap_object::<Tagged<Derived>>(isolate.factory().allocate_raw_array(
            <Self as SizeFor>::size_for(length as i32),
            allocation,
            AllocationHint::new(),
            alignment,
        ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let map = cast::<Map, Object, _, Tagged<Map>>(roots.object_at(RootIndex::from_raw(N)));
        // DCHECK(ReadOnlyHeap::Contains(map));
        xs.arrow().cast::<HeapObject>().set_map_after_allocation::<Isolate>(
            isolate,
            map,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        xs.arrow().cast::<FixedArrayBase>().set_length(length);
        handle(xs, isolate)
    }

    pub unsafe fn allocate_local_isolate<const N: u16>(
        isolate: Ptr<LocalIsolate>,
        length: u32,
        no_gc_out: Ptr<optional_3<DisallowGarbageCollection>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_2<Derived>
    where
        Self: SizeFor,
    {
        // Note 0-length is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-length instances.
        // DCHECK_LE(length, kMaxLength);
        // DCHECK(!no_gc_out->has_value());
        let xs = unchecked_cast_heap_object::<Tagged<Derived>>(isolate.factory().allocate_raw_array(
            <Self as SizeFor>::size_for(length as i32),
            allocation,
            AllocationHint::new(),
            alignment,
        ));
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        let map = cast::<Map, Object, _, Tagged<Map>>(roots.object_at(RootIndex::from_raw(N)));
        // DCHECK(ReadOnlyHeap::Contains(map));
        xs.arrow().cast::<HeapObject>().set_map_after_allocation::<LocalIsolate>(
            isolate,
            map,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        xs.arrow().cast::<FixedArrayBase>().set_length(length);
        handle_local_isolate(xs, isolate)
    }
}

/// Maximal allowed length, in number of elements. Chosen s.t. the byte size
/// fits into a Smi which is necessary for being able to create a free space
/// filler.
pub const MAX_LENGTH: u32 = MAX_FIXED_ARRAY_CAPACITY;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDoubleArray {
    pub base: PrimitiveArrayBase<FixedDoubleArray, f64>,
    pub flexible_array_member_data: [UnalignedDoubleMember; 0],
}

rt::derives!(FixedDoubleArray, base: PrimitiveArrayBase<FixedDoubleArray, f64>);

impl FixedDoubleArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::FixedDoubleArrayMap;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn values(&self) -> Ptr<[UnalignedDoubleMember; 0]> { self.flexible_array_member_data.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteArray {
    pub base: PrimitiveArrayBase<ByteArray, u8>,
    pub flexible_array_member_data: [u8; 0],
}

rt::derives!(ByteArray, base: PrimitiveArrayBase<ByteArray, u8>);

impl ByteArray {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::ByteArrayMap;

    /// Given the full object size in bytes, return the length that should be
    /// passed to New s.t. an object of the same size is created.
    #[inline]
    // DCHECK(is_aligned(size_in_bytes, TAGGED_SIZE));
    // DCHECK_GE(size_in_bytes, OFFSET_OF_DATA_START(ByteArray));
    pub unsafe fn length_for(size_in_bytes: i32) -> u32 {
        size_in_bytes.wrapping_sub(Self::offset_of_data_start()) as u32
    }

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn values(&self) -> Ptr<[u8; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn values_mut(&self) -> Ptr<[u8; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(ByteArray as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedByteArray {
    pub base: PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>,
    pub flexible_array_member_data: [u8; 0],
}

rt::derives!(TrustedByteArray, base: PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>);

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
    pub unsafe fn values_mut(&self) -> Ptr<[u8; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn values(&self) -> Ptr<[u8; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(TrustedByteArray as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start_trusted_byte_array);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedIntegerArrayBase<T, Base> {
    pub base: Base,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy, Base: Copy] FixedIntegerArrayBase<T, Base>, base: Base);

pub type FixedInt32Array = FixedIntegerArrayBase<i32, ByteArray>;

pub type FixedUInt32Array = FixedIntegerArrayBase<u32, ByteArray>;

pub type FixedUInt16Array = FixedIntegerArrayBase<u16, ByteArray>;

impl<T: Copy, Base: Copy> FixedIntegerArrayBase<T, Base> {
    /// Code Generation support.
    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32
    where
        Base: OffsetOfDataStart,
    {
        <Base as OffsetOfDataStart>::offset_of_data_start().wrapping_add(index.wrapping_mul(size_of::<T>() as i32))
    }

    /// Get/set the contents of this array.
    pub unsafe fn get(&self, index: u32) -> T
    where
        Self: GetElementAddress,
    {
        read_unaligned_value(<Self as GetElementAddress>::get_element_address(self, index))
    }

    pub unsafe fn set(&self, index: u32, value: T)
    where
        Self: GetElementAddress,
    {
        write_unaligned_value(<Self as GetElementAddress>::get_element_address(self, index), value);
    }
}

pub trait OffsetOfDataStart: Sized {
    unsafe fn offset_of_data_start() -> i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedAddressArray {
    pub base: FixedIntegerArrayBase<usize, TrustedByteArray>,
}

rt::derives!(TrustedFixedAddressArray, base: FixedIntegerArrayBase<usize, TrustedByteArray>);

impl<Derived: Copy, Super: Copy> PrimitiveArrayBase<Derived, u8, Super> {
    #[inline]
    pub unsafe fn size_for(length: i32) -> i32
    where
        Derived: OffsetOfDataStart,
    {
        object_pointer_align!(Self::offset_of_element_at(length))
    }

    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32
    where
        Derived: OffsetOfDataStart,
    {
        <Derived as OffsetOfDataStart>::offset_of_data_start().wrapping_add(index.wrapping_mul(ELEMENT_SIZE))
    }
}

impl<Derived: Copy, Super: Copy> SizeFor for PrimitiveArrayBase<Derived, u8, Super>
where
    Derived: OffsetOfDataStart,
{
    #[inline(always)]
    unsafe fn size_for(length: i32) -> i32 { PrimitiveArrayBase::<Derived, u8, Super>::size_for(length) }
}

rt::forward!(PrimitiveArrayBase<FixedDoubleArray, f64> as SizeFor: size_for(length: i32) -> i32 = Self::size_for);

impl PrimitiveArrayBase<ByteArray, u8> {
    #[inline]
    // DCHECK(is_in_bounds(index));
    pub unsafe fn get(&self, index: i32) -> u8 { *self.derived().values().cast::<u8>().offset(index as isize) }

    #[inline]
    pub unsafe fn set(&self, index: i32, value: u8) {
        // DCHECK(is_in_bounds(index));
        *self.derived_mut().values_mut().cast::<u8>().offset(index as isize).m() = value;
    }

    #[inline]
    pub unsafe fn allocated_size(&self) -> i32 {
        Self::size_for(*Ptr::to(&mut self.length_with_tag(ACQUIRE_LOAD)).value_move() as i32)
    }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<u8> { self.derived_mut().values_mut().cast::<u8>().add(0) }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<u8> {
        self.derived_mut().values_mut().cast::<u8>().offset(*Ptr::to(&mut self.ulength()).value_move() as isize)
    }
}

impl PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase> {
    #[inline]
    pub unsafe fn allocated_size(&self) -> i32 {
        Self::size_for(*Ptr::to(&mut self.length_with_tag(ACQUIRE_LOAD)).value_move() as i32)
    }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<u8> { self.derived_mut().values_mut().cast::<u8>().add(0) }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<u8> {
        self.derived_mut().values_mut().cast::<u8>().offset(*Ptr::to(&mut self.ulength()).value_move() as isize)
    }

    #[inline]
    pub unsafe fn data_size(&self) -> i32 {
        let data_size = Self::size_for(*Ptr::to(&mut self.ulength()).value_move() as i32)
            .wrapping_sub(TrustedByteArray::offset_of_data_start_trusted_byte_array());
        // DCHECK_EQ(data_size, OBJECT_POINTER_ALIGN(this->ulength().value() * ELEMENT_SIZE));
        data_size
    }

    pub unsafe fn allocate(
        isolate: Ptr<Isolate>,
        length: u32,
        no_gc_out: Ptr<optional_3<DisallowGarbageCollection>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_2<TrustedByteArray> {
        // Note 0-length is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-length instances.
        // DCHECK_LE(length, kMaxLength);
        // DCHECK(!no_gc_out->has_value());
        let xs = unchecked_cast_heap_object::<Tagged<TrustedByteArray>>(isolate.factory().allocate_raw_array(
            Self::size_for(length as i32),
            allocation,
            AllocationHint::new(),
            alignment,
        ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let map = cast::<Map, Object, _, Tagged<Map>>(roots.object_at(TrustedByteArray::MAP_ROOT_INDEX));
        // DCHECK(ReadOnlyHeap::Contains(map));
        xs.set_map_after_allocation::<Isolate>(isolate, map, WriteBarrierMode::SKIP_WRITE_BARRIER);
        xs.set_length(length);
        handle(xs, isolate)
    }

    pub unsafe fn allocate_trusted_byte_array(
        isolate: Ptr<LocalIsolate>,
        length: u32,
        no_gc_out: Ptr<optional_3<DisallowGarbageCollection>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_2<TrustedByteArray> {
        // Note 0-length is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-length instances.
        // DCHECK_LE(length, kMaxLength);
        // DCHECK(!no_gc_out->has_value());
        let xs = unchecked_cast_heap_object::<Tagged<TrustedByteArray>>(isolate.factory().allocate_raw_array(
            Self::size_for(length as i32),
            allocation,
            AllocationHint::new(),
            alignment,
        ));
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        let map = cast::<Map, Object, _, Tagged<Map>>(roots.object_at(TrustedByteArray::MAP_ROOT_INDEX));
        // DCHECK(ReadOnlyHeap::Contains(map));
        xs.set_map_after_allocation::<LocalIsolate>(isolate, map, WriteBarrierMode::SKIP_WRITE_BARRIER);
        xs.set_length(length);
        handle_local_isolate(xs, isolate)
    }
}

rt::forward!(PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase> as Allocate<Isolate>: allocate(isolate: Ptr<Isolate>, length: u32, no_gc_out: Ptr<optional_3<DisallowGarbageCollection>>, allocation: AllocationType, alignment: AllocationAlignment) -> Handle_2<TrustedByteArray> = Self::allocate);
rt::forward!(PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase> as Allocate<LocalIsolate>: allocate(isolate: Ptr<LocalIsolate>, length: u32, no_gc_out: Ptr<optional_3<DisallowGarbageCollection>>, allocation: AllocationType, alignment: AllocationAlignment) -> Handle_2<TrustedByteArray> = Self::allocate_trusted_byte_array);

impl FixedDoubleArray {
    /// Note this returns FixedArrayBase due to canonicalization to
    /// empty_fixed_array.
    #[inline]
    pub unsafe fn make_isolate(
        isolate: Ptr<Isolate>,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_2<FixedArrayBase> {
        if length > MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".p(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_2::from_handle(isolate.factory().empty_fixed_array());
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        Handle_2::from_handle(cast::<Self, Self, _, Handle_2<Self>>(<PrimitiveArrayBase<Self, f64>>::allocate::<
            { Self::MAP_ROOT_INDEX as u16 },
        >(
            isolate,
            length,
            no_gc.p(),
            allocation,
            AllocationAlignment::TaggedAligned,
        )))
    }

    #[inline]
    pub unsafe fn make_local_isolate(
        isolate: Ptr<LocalIsolate>,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_2<FixedArrayBase> {
        if length > MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".p(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_2::from_handle(isolate.factory().empty_fixed_array());
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        Handle_2::from_handle(cast::<Self, Self, _, Handle_2<Self>>(
            <PrimitiveArrayBase<Self, f64>>::allocate_local_isolate::<{ Self::MAP_ROOT_INDEX as u16 }>(
                isolate,
                length,
                no_gc.p(),
                allocation,
                AllocationAlignment::TaggedAligned,
            ),
        ))
    }

    #[inline]
    pub unsafe fn make_isolate_2(
        isolate: Ptr<Isolate>,
        length: u32,
        elements_callback: impl Fn(u32) -> f64 + Copy,
        allocation: AllocationType,
    ) -> Handle_2<FixedArrayBase> {
        if length > MAX_LENGTH {
            fatal_no_security_impact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".p(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_2::from_handle(isolate.factory().empty_fixed_array());
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let array = cast::<Self, Self, _, Handle_2<Self>>(<PrimitiveArrayBase<Self, f64>>::allocate::<
            { Self::MAP_ROOT_INDEX as u16 },
        >(
            isolate,
            length,
            no_gc.p(),
            allocation,
            AllocationAlignment::TaggedAligned,
        ));
        for i in 0..length {
            array.set(i, elements_callback(i));
        }
        Handle_2::from_handle(array)
    }

    /// Setter and getter for elements.
    #[inline]
    // DCHECK(!is_the_hole(index));
    pub unsafe fn get_scalar(&self, index: u32) -> f64 {
        self.values().cast::<UnalignedDoubleMember>().offset(index as isize).value()
    }

    #[inline]
    // DCHECK(is_in_bounds(index));
    pub unsafe fn get_representation(&self, index: u32) -> usize {
        self.values().cast::<UnalignedDoubleMember>().offset(index as isize).value_as_bits()
    }

    #[inline]
    pub unsafe fn get(array: Tagged<Self>, index: u32, isolate: Ptr<Isolate>) -> Handle<Object> {
        if array.is_the_hole(index) {
            Handle::<Object>::from_handle(isolate.factory().the_hole_value())
        } else if array.is_undefined(index) {
            Handle::<Object>::from_handle(isolate.factory().undefined_value())
        } else {
            Handle::<Object>::from_handle_number(isolate.factory().new_number_young(array.get_scalar(index)))
        }
    }

    #[inline]
    pub unsafe fn set(&self, index: u32, mut value: f64) {
        if isnan_f64(value) {
            value = f64::NAN;
        }
        self.values().cast::<UnalignedDoubleMember>().offset(index as isize).set_value(value);
        rt::dcheck!(!self.is_the_hole(index));
    }

    #[inline]
    pub unsafe fn set_raw(&self, index: u32, value: Float64) {
        // DCHECK(is_in_bounds(index));
        self.values().cast::<UnalignedDoubleMember>().offset(index as isize).set_value_as_bits(value.get_bits());
    }

    #[inline]
    pub unsafe fn set_undefined(&self, index: u32) {
        // DCHECK(is_in_bounds(index));
        self.values().cast::<UnalignedDoubleMember>().offset(index as isize).set_value_as_bits(UNDEFINED_NAN_INT64);
        rt::dcheck!(!self.is_the_hole(index));
        rt::dcheck!(self.is_undefined(index));
    }

    #[inline]
    pub unsafe fn is_undefined(&self, index: u32) -> bool { self.get_representation(index) == UNDEFINED_NAN_INT64 }

    #[inline]
    pub unsafe fn set_the_hole_isolate(&self, isolate: Ptr<Isolate>, index: u32) { self.set_the_hole(index); }

    #[inline]
    pub unsafe fn set_the_hole(&self, index: u32) {
        // DCHECK(is_in_bounds(index));
        self.values().cast::<UnalignedDoubleMember>().offset(index as isize).set_value_as_bits(HOLE_NAN_INT64);
    }

    #[inline]
    pub unsafe fn is_the_hole_isolate(&self, isolate: Ptr<Isolate>, index: u32) -> bool { self.is_the_hole(index) }

    #[inline]
    pub unsafe fn is_the_hole(&self, index: u32) -> bool { self.get_representation(index) == HOLE_NAN_INT64 }

    #[inline]
    pub unsafe fn move_elements(
        &self,
        isolate: Ptr<Isolate>,
        dst_index: u32,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER));
        mem_move(
            self.values().cast::<UnalignedDoubleMember>().offset(dst_index as isize).cast(),
            self.values().cast::<UnalignedDoubleMember>().offset(src_index as isize).cast(),
            len.wrapping_mul(<PrimitiveArrayBase<Self, f64>>::ELEMENT_SIZE as u32) as usize,
        );
    }

    #[inline]
    pub unsafe fn fill_with_holes(&self, from: u32, to: u32) {
        for i in from..to {
            self.set_the_hole(i);
        }
    }
}

impl ByteArray {
    #[inline]
    pub unsafe fn make_isolate(
        isolate: Ptr<Isolate>,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_2<Self> {
        if length > MAX_LENGTH {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %u".p(), rt::va!(length));
        } else if length == 0 {
            return isolate.factory().empty_byte_array();
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result = cast::<Self, Self, _, Handle_2<Self>>(<PrimitiveArrayBase<Self, u8>>::allocate::<
            { Self::MAP_ROOT_INDEX as u16 },
        >(isolate, length, no_gc.p(), allocation, alignment));
        let padding_size =
            <PrimitiveArrayBase<Self, u8>>::size_for(length as i32)
                .wrapping_sub(<PrimitiveArrayBase<Self, u8>>::offset_of_element_at(length as i32));
        rt::memset(
            result.values_mut().cast::<u8>().offset(length as isize).cast::<rt::c_void>(),
            0i32,
            padding_size as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn make_local_isolate(
        isolate: Ptr<LocalIsolate>,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_2<Self> {
        if length > MAX_LENGTH {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %u".p(), rt::va!(length));
        } else if length == 0 {
            return isolate.factory().empty_byte_array();
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result = cast::<Self, Self, _, Handle_2<Self>>(<PrimitiveArrayBase<Self, u8>>::allocate_local_isolate::<
            { Self::MAP_ROOT_INDEX as u16 },
        >(isolate, length, no_gc.p(), allocation, alignment));
        let padding_size =
            <PrimitiveArrayBase<Self, u8>>::size_for(length as i32)
                .wrapping_sub(<PrimitiveArrayBase<Self, u8>>::offset_of_element_at(length as i32));
        rt::memset(
            result.values_mut().cast::<u8>().offset(length as isize).cast::<rt::c_void>(),
            0i32,
            padding_size as usize,
        );
        result
    }
}

pub trait Allocate<IsolateT>: Sized {
    unsafe fn allocate(
        isolate: Ptr<IsolateT>,
        length: u32,
        no_gc_out: Ptr<optional_3<DisallowGarbageCollection>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_2<TrustedByteArray>;
}

impl TrustedByteArray {
    #[inline]
    pub unsafe fn make<IsolateT: Copy>(
        isolate: Ptr<IsolateT>,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle_2<Self>
    where
        PrimitiveArrayBase<Self, u8, TrustedFixedArrayBase>: Allocate<IsolateT>,
    {
        // DCHECK(allocation_type == AllocationType::Trusted || allocation_type == AllocationType::SharedTrusted);
        if length > MAX_LENGTH {
            fatal_no_security_impact(c"Fatal JavaScript invalid size error %u".p(), rt::va!(length));
        }
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result = trusted_cast::<Self, Self, _, Handle_2<Self>>(
            <PrimitiveArrayBase<Self, u8, TrustedFixedArrayBase> as Allocate<IsolateT>>::allocate(
                isolate,
                length,
                no_gc.p(),
                allocation_type,
                AllocationAlignment::TaggedAligned,
            ),
        );
        let padding_size = PrimitiveArrayBase::<Self, u8, TrustedFixedArrayBase>::size_for(length as i32)
            .wrapping_sub(PrimitiveArrayBase::<Self, u8, TrustedFixedArrayBase>::offset_of_element_at(length as i32));
        rt::memset(
            result.values_mut().cast::<u8>().offset(length as isize).cast::<rt::c_void>(),
            0i32,
            padding_size as usize,
        );
        result
    }
}

impl TrustedFixedAddressArray {
    /// {MoreArgs...} allows passing the `AllocationType` if `Base` is `ByteArray`.
    #[inline]
    pub unsafe fn make(isolate: Ptr<Isolate>, length: u32) -> DirectHandle<Self> {
        DirectHandle::from_handle(
            trusted_cast::<Self, FixedIntegerArrayBase<usize, TrustedByteArray>, _, Handle_2<Self>>(
                FixedIntegerArrayBase::<usize, TrustedByteArray>::make(isolate, length),
            ),
        )
    }
}

impl<T: Copy> FixedIntegerArrayBase<T, ByteArray> {
    /// {MoreArgs...} allows passing the `AllocationType` if `Base` is `ByteArray`.
    pub unsafe fn make(isolate: Ptr<Isolate>, length: u32, more_args: Ptr<AllocationType>) -> Handle_2<Self> {
        let mut byte_length: u32 = 0;
        let checked_byte_length = CheckedNumeric::from_value(length);
        checked_byte_length.mul_assign(size_of::<T>());
        check!(
            checked_byte_length.assign_if_valid::<{ IntegerRepresentation::Unsigned as i32 }>(byte_length.p()),
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        cast::<FixedIntegerArrayBase<T, ByteArray>, ByteArray, _, _>(ByteArray::make_isolate(
            isolate,
            byte_length,
            *more_args,
            AllocationAlignment::TaggedAligned,
        ))
    }

    // DCHECK_LT(index, length().value());
    pub unsafe fn get_element_address(&self, index: u32) -> usize {
        self.values().cast::<u8>().add((index as usize).wrapping_mul(size_of::<T>())).raw() as usize
    }

    #[inline]
    pub unsafe fn length(&self) -> SafeHeapObjectSize {
        let len = *Ptr::to(&mut FixedArrayBase::length(self)).value_move();
        // DCHECK_EQ(len % sizeof(T), 0);
        SafeHeapObjectSize::new((len as usize / size_of::<T>()) as u32)
    }
}

impl FixedIntegerArrayBase<usize, TrustedByteArray> {
    pub unsafe fn make(isolate: Ptr<Isolate>, length: u32) -> Handle_2<FixedIntegerArrayBase<usize, TrustedByteArray>> {
        let mut byte_length: u32 = 0;
        let checked_byte_length = CheckedNumeric::from_value(length);
        checked_byte_length.mul_assign(size_of::<usize>());
        check!(
            checked_byte_length.assign_if_valid::<{ IntegerRepresentation::Unsigned as i32 }>(byte_length.p()),
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        trusted_cast::<FixedIntegerArrayBase<usize, TrustedByteArray>, TrustedByteArray, _, _>(TrustedByteArray::make(
            isolate,
            byte_length,
            AllocationType::Trusted,
        ))
    }

    // DCHECK_LT(index, length().value());
    pub unsafe fn get_element_address(&self, index: u32) -> usize {
        self.values().cast::<u8>().add((index as usize).wrapping_mul(size_of::<usize>())).raw() as usize
    }

    #[inline]
    pub unsafe fn length(&self) -> SafeHeapObjectSize {
        let len = *Ptr::to(&mut TrustedFixedArrayBase::length(self)).value_move();
        // DCHECK_EQ(len % sizeof(T), 0);
        SafeHeapObjectSize::new((len as usize / size_of::<usize>()) as u32)
    }
}

impl FixedUInt16Array {
    pub unsafe fn make_u16(isolate: Ptr<Isolate>, length: u32) -> Handle_2<Self> {
        let mut byte_length: u32 = 0;
        let checked_byte_length = CheckedNumeric::from_value(length);
        checked_byte_length.mul_assign(size_of::<u16>());
        check!(
            checked_byte_length.assign_if_valid::<{ IntegerRepresentation::Unsigned as i32 }>(byte_length.p()),
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        cast::<Self, ByteArray, _, _>(ByteArray::make_isolate(
            isolate,
            byte_length,
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        ))
    }
}

impl<T: Copy> GetElementAddress for FixedIntegerArrayBase<T, ByteArray> {
    #[inline(always)]
    unsafe fn get_element_address(&self, index: u32) -> usize {
        FixedIntegerArrayBase::<T, ByteArray>::get_element_address(self, index)
    }
}

rt::forward!(FixedIntegerArrayBase<usize, TrustedByteArray> as GetElementAddress: get_element_address(&self, index: u32) -> usize = Self::get_element_address);

pub trait GetElementAddress: Sized {
    unsafe fn get_element_address(&self, index: u32) -> usize;
}
