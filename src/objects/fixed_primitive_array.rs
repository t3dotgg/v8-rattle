// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-primitive-array-inl.h, src/objects/fixed-primitive-array.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::isnan_f64;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::memory::{
    ReadUnalignedValue_i32, ReadUnalignedValue_u16, ReadUnalignedValue_u32, ReadUnalignedValue_usize,
    WriteUnalignedValue_i32, WriteUnalignedValue_u16, WriteUnalignedValue_u32, WriteUnalignedValue_usize,
};
use crate::src::base::numerics::checked_math::CheckedNumeric_u32;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, ReleaseStoreTag, allocation_type, kAcquireLoad, kHoleNanInt64,
    kObjectAlignmentMask, kTaggedAligned, kUndefinedNanInt64,
};
use crate::src::copies::lib::__optional::optional::optional_DisallowGarbageCollection;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle_TrustedFixedAddressArray, Handle_3826, Handle_ByteArray, Handle_FixedArrayBase,
    Handle_FixedDoubleArray, Handle_FixedInt32Array, Handle_FixedUInt16Array, Handle_FixedUInt32Array, Handle_Object,
    Handle_TrustedByteArray, handle_ByteArray, handle_ByteArray_LocalIsolate_ptr, handle_FixedDoubleArray,
    handle_FixedDoubleArray_LocalIsolate_ptr, handle_TrustedByteArray, handle_TrustedByteArray_LocalIsolate_ptr,
};
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::json::json_parser::{JsonParser_u16_BuildJsonArray_Lambda_1040, JsonParser_u8_BuildJsonArray_Lambda_1040};
use crate::src::objects::casting::{
    Cast_ByteArray_ByteArray_Handle, Cast_FixedDoubleArray_50ac, Cast_FixedInt32Array_ByteArray_Handle,
    Cast_FixedUInt16Array_2569, Cast_FixedUInt32Array_7341, Cast_Map_Object_Tagged, TrustedCast_652b,
    TrustedCast_TrustedByteArray_b727, TrustedCast_c2cb, UncheckedCast_ByteArray_HeapObject_Tagged_HeapObject,
    UncheckedCast_FixedDoubleArray_HeapObject_Tagged_HeapObject,
    UncheckedCast_TrustedByteArray_HeapObject_Tagged_HeapObject,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase, kMaxFixedArrayCapacity};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::tagged::Tagged_FixedDoubleArray;
use crate::src::objects::tagged_field::UnalignedDoubleMember;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, root_index};
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::memcopy::MemMove;
use std::mem::offset_of;

impl PrimitiveArrayBase_ByteArray_u8 {
    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> u8 {
        *(ByteArray::values_const(Self::derived_const(this)) as *const u8).offset(index as isize)
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: i32, value: u8) {
        *(ByteArray::values(Self::derived(this)) as *mut u8).offset(index as isize) = value;
    }

    // Due to right-trimming (which creates a filler object before publishing the
    // length through a release-store, see Heap::RightTrimArray), concurrent
    // visitors need to read the length with acquire semantics.
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length_AcquireLoadTag(
            this as *const FixedArrayBase,
            kAcquireLoad,
        )) as i32)
    }
}

impl PrimitiveArrayBase_FixedDoubleArray_f64 {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length_AcquireLoadTag(
            this as *const FixedArrayBase,
            kAcquireLoad,
        )) as i32)
    }
}

impl PrimitiveArrayBase_TrustedByteArray_4388 {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(*SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length_AcquireLoadTag(
            this as *const TrustedFixedArrayBase,
            kAcquireLoad,
        )) as i32)
    }
}

impl PrimitiveArrayBase_ByteArray_u8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut u8 { (ByteArray::values(Self::derived(this)) as *mut u8).add(0) }
}

impl PrimitiveArrayBase_FixedDoubleArray_f64 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut UnalignedDoubleMember {
        (FixedDoubleArray::values(Self::derived(this)) as *mut UnalignedDoubleMember).add(0)
    }
}

impl PrimitiveArrayBase_TrustedByteArray_4388 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut u8 {
        (TrustedByteArray::values(Self::derived(this)) as *mut u8).add(0)
    }
}

impl PrimitiveArrayBase_ByteArray_u8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u8 {
        (ByteArray::values(Self::derived(this)) as *mut u8)
            .offset(*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(this as *const FixedArrayBase))
                as isize)
    }
}

impl PrimitiveArrayBase_TrustedByteArray_4388 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u8 {
        (TrustedByteArray::values(Self::derived(this)) as *mut u8).offset(*SafeHeapObjectSize::base_value_a903e(
            &mut TrustedFixedArrayBase::ulength(this as *const TrustedFixedArrayBase),
        ) as isize)
    }

    #[inline]
    pub unsafe fn DataSize(this: *const Self) -> i32 {
        let data_size: i32 = Self::SizeFor(*SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
            this as *const TrustedFixedArrayBase,
        )) as i32)
        .wrapping_sub(TrustedByteArray::OffsetOfDataStart_TrustedByteArray());
        data_size
    }
}

impl PrimitiveArrayBase_ByteArray_u8 {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        length: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_ByteArray {
        let xs = UncheckedCast_ByteArray_HeapObject_Tagged_HeapObject(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(length as i32),
            allocation,
            AllocationHint::new(),
            alignment,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(roots.object_at(ByteArray::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(&raw mut (*xs.op_arrow()).base.base, length);
        handle_ByteArray(xs, isolate)
    }

    pub unsafe fn Allocate_LocalIsolate(
        isolate: *mut LocalIsolate,
        length: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_ByteArray {
        let xs = UncheckedCast_ByteArray_HeapObject_Tagged_HeapObject(FactoryBase_LocalFactory::AllocateRawArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            Self::SizeFor(length as i32),
            allocation,
            AllocationHint::new(),
            alignment,
        ));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = Cast_Map_Object_Tagged(roots.object_at(ByteArray::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_LocalIsolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(&raw mut (*xs.op_arrow()).base.base, length);
        handle_ByteArray_LocalIsolate_ptr(xs, isolate)
    }
}

impl PrimitiveArrayBase_FixedDoubleArray_f64 {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        length: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_FixedDoubleArray {
        let xs = UncheckedCast_FixedDoubleArray_HeapObject_Tagged_HeapObject(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(length as i32),
            allocation,
            AllocationHint::new(),
            alignment,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map =
            Cast_Map_Object_Tagged(roots.object_at(FixedDoubleArray::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(&raw mut (*xs.op_arrow()).base.base, length);
        handle_FixedDoubleArray(xs, isolate)
    }

    pub unsafe fn Allocate_LocalIsolate(
        isolate: *mut LocalIsolate,
        length: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_FixedDoubleArray {
        let xs =
            UncheckedCast_FixedDoubleArray_HeapObject_Tagged_HeapObject(FactoryBase_LocalFactory::AllocateRawArray(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                Self::SizeFor(length as i32),
                allocation,
                AllocationHint::new(),
                alignment,
            ));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map =
            Cast_Map_Object_Tagged(roots.object_at(FixedDoubleArray::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_LocalIsolate(
            &raw mut (*xs.op_arrow()).base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(&raw mut (*xs.op_arrow()).base.base, length);
        handle_FixedDoubleArray_LocalIsolate_ptr(xs, isolate)
    }
}

impl PrimitiveArrayBase_TrustedByteArray_4388 {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        length: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_TrustedByteArray {
        let xs = UncheckedCast_TrustedByteArray_HeapObject_Tagged_HeapObject(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(length as i32),
            allocation,
            AllocationHint::new(),
            alignment,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map =
            Cast_Map_Object_Tagged(roots.object_at(TrustedByteArray::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_Isolate(
            &raw mut (*xs.op_arrow()).base.base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        TrustedFixedArrayBase::set_length(&raw mut (*xs.op_arrow()).base.base, length);
        handle_TrustedByteArray(xs, isolate)
    }

    pub unsafe fn Allocate_LocalIsolate(
        isolate: *mut LocalIsolate,
        length: u32,
        no_gc_out: *mut optional_DisallowGarbageCollection,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_TrustedByteArray {
        let xs =
            UncheckedCast_TrustedByteArray_HeapObject_Tagged_HeapObject(FactoryBase_LocalFactory::AllocateRawArray(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                Self::SizeFor(length as i32),
                allocation,
                AllocationHint::new(),
                alignment,
            ));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map =
            Cast_Map_Object_Tagged(roots.object_at(TrustedByteArray::kMapRootIndex), SourceLocation::CurrentIfDebug());
        HeapObject::set_map_after_allocation_LocalIsolate(
            &raw mut (*xs.op_arrow()).base.base.base.base,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        TrustedFixedArrayBase::set_length(&raw mut (*xs.op_arrow()).base.base, length);
        handle_TrustedByteArray_LocalIsolate_ptr(xs, isolate)
    }
}

impl FixedDoubleArray {
    // static
    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, length: u32, allocation: AllocationType) -> Handle_FixedArrayBase {
        if length > PrimitiveArrayBase_FixedDoubleArray_f64::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        Handle_FixedArrayBase::new_FixedDoubleArray(Cast_FixedDoubleArray_50ac(
            PrimitiveArrayBase_FixedDoubleArray_f64::Allocate_Isolate(
                isolate,
                length,
                &raw mut no_gc,
                allocation,
                kTaggedAligned,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_FixedArrayBase {
        if length > PrimitiveArrayBase_FixedDoubleArray_f64::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_FixedArrayBase::new_FixedArray(FactoryBase_LocalFactory::empty_fixed_array(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            ));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        Handle_FixedArrayBase::new_FixedDoubleArray(Cast_FixedDoubleArray_50ac(
            PrimitiveArrayBase_FixedDoubleArray_f64::Allocate_LocalIsolate(
                isolate,
                length,
                &raw mut no_gc,
                allocation,
                kTaggedAligned,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    // static
    #[inline]
    pub unsafe fn internal_New_Isolate_Lambda_Isolate_ptr_u32_Lambda_AllocationType_144_42e44(
        isolate: *mut Isolate,
        length: u32,
        elements_callback: JsonParser_u8_BuildJsonArray_Lambda_1040,
        allocation: AllocationType,
    ) -> Handle_FixedArrayBase {
        if length > PrimitiveArrayBase_FixedDoubleArray_f64::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let array = Cast_FixedDoubleArray_50ac(
            PrimitiveArrayBase_FixedDoubleArray_f64::Allocate_Isolate(
                isolate,
                length,
                &raw mut no_gc,
                allocation,
                kTaggedAligned,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        for i in 0..length {
            Self::set(
                array.op_arrow().op_arrow(),
                i,
                JsonParser_u8_BuildJsonArray_Lambda_1040::call(&raw const elements_callback, i),
            );
        }
        Handle_FixedArrayBase::new_FixedDoubleArray(array)
    }

    #[inline]
    pub unsafe fn internal_New_Isolate_Lambda_Isolate_ptr_u32_Lambda_AllocationType_144_db868(
        isolate: *mut Isolate,
        length: u32,
        elements_callback: JsonParser_u16_BuildJsonArray_Lambda_1040,
        allocation: AllocationType,
    ) -> Handle_FixedArrayBase {
        if length > PrimitiveArrayBase_FixedDoubleArray_f64::kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let array = Cast_FixedDoubleArray_50ac(
            PrimitiveArrayBase_FixedDoubleArray_f64::Allocate_Isolate(
                isolate,
                length,
                &raw mut no_gc,
                allocation,
                kTaggedAligned,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        for i in 0..length {
            Self::set(
                array.op_arrow().op_arrow(),
                i,
                JsonParser_u16_BuildJsonArray_Lambda_1040::call(&raw const elements_callback, i),
            );
        }
        Handle_FixedArrayBase::new_FixedDoubleArray(array)
    }

    #[inline]
    pub unsafe fn get_scalar(this: *mut Self, index: u32) -> f64 {
        UnalignedDoubleMember::value((Self::values(this) as *mut UnalignedDoubleMember).offset(index as isize))
    }

    #[inline]
    pub unsafe fn get_representation(this: *mut Self, index: u32) -> usize {
        UnalignedDoubleMember::value_as_bits((Self::values(this) as *mut UnalignedDoubleMember).offset(index as isize))
    }

    #[inline]
    pub unsafe fn get(array: Tagged_FixedDoubleArray, index: u32, isolate: *mut Isolate) -> Handle_Object {
        if Self::is_the_hole(array.op_arrow(), index) {
            Handle_Object::new_TheHole(FactoryBase_Factory::the_hole_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ))
        } else if Self::is_undefined(array.op_arrow(), index) {
            Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ))
        } else {
            Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                Self::get_scalar(array.op_arrow(), index),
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
            kUndefinedNanInt64,
        );
    }

    #[inline]
    pub unsafe fn is_undefined(this: *mut Self, index: u32) -> bool {
        Self::get_representation(this, index) == kUndefinedNanInt64
    }

    #[inline]
    pub unsafe fn set_the_hole_Isolate_ptr(this: *mut Self, isolate: *mut Isolate, index: u32) {
        Self::set_the_hole(this, index);
    }

    #[inline]
    pub unsafe fn set_the_hole(this: *mut Self, index: u32) {
        UnalignedDoubleMember::set_value_as_bits(
            (Self::values(this) as *mut UnalignedDoubleMember).offset(index as isize),
            kHoleNanInt64,
        );
    }

    #[inline]
    pub unsafe fn is_the_hole_Isolate_ptr(this: *mut Self, isolate: *mut Isolate, index: u32) -> bool {
        Self::is_the_hole(this, index)
    }

    #[inline]
    pub unsafe fn is_the_hole(this: *mut Self, index: u32) -> bool {
        Self::get_representation(this, index) == kHoleNanInt64
    }

    #[inline]
    pub unsafe fn MoveElements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: u32,
        src_index: u32,
        len: u32,
        mode: WriteBarrierMode,
    ) {
        MemMove(
            (Self::values(this) as *mut UnalignedDoubleMember).offset(dst_index as isize) as *mut rt::c_void,
            (Self::values(this) as *mut UnalignedDoubleMember).offset(src_index as isize) as *const rt::c_void,
            len.wrapping_mul(PrimitiveArrayBase_FixedDoubleArray_f64::kElementSize as u32) as usize,
        );
    }

    #[inline]
    pub unsafe fn FillWithHoles(this: *mut Self, from: u32, to: u32) {
        for i in from..to {
            Self::set_the_hole(this, i);
        }
    }
}

impl ByteArray {
    // static
    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_ByteArray {
        if length > PrimitiveArrayBase_ByteArray_u8::kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        } else if length == 0 {
            return FactoryBase_Factory::empty_byte_array(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = Cast_ByteArray_ByteArray_Handle(
            PrimitiveArrayBase_ByteArray_u8::Allocate_Isolate(isolate, length, &raw mut no_gc, allocation, alignment),
            SourceLocation::CurrentIfDebug(),
        );
        let padding_size: i32 = PrimitiveArrayBase_ByteArray_u8::SizeFor(length as i32)
            .wrapping_sub(PrimitiveArrayBase_ByteArray_u8::OffsetOfElementAt(length as i32));
        rt::memset(
            (Self::values(result.op_arrow().op_arrow()) as *mut u8).offset(length as isize) as *mut rt::c_void,
            0i32,
            padding_size as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_ByteArray {
        if length > PrimitiveArrayBase_ByteArray_u8::kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        } else if length == 0 {
            return FactoryBase_LocalFactory::empty_byte_array(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory
            );
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = Cast_ByteArray_ByteArray_Handle(
            PrimitiveArrayBase_ByteArray_u8::Allocate_LocalIsolate(
                isolate,
                length,
                &raw mut no_gc,
                allocation,
                alignment,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let padding_size: i32 = PrimitiveArrayBase_ByteArray_u8::SizeFor(length as i32)
            .wrapping_sub(PrimitiveArrayBase_ByteArray_u8::OffsetOfElementAt(length as i32));
        rt::memset(
            (Self::values(result.op_arrow().op_arrow()) as *mut u8).offset(length as isize) as *mut rt::c_void,
            0i32,
            padding_size as usize,
        );
        result
    }
}

impl TrustedByteArray {
    // static
    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle_TrustedByteArray {
        if length > PrimitiveArrayBase_TrustedByteArray_4388::kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = TrustedCast_TrustedByteArray_b727(
            PrimitiveArrayBase_TrustedByteArray_4388::Allocate_Isolate(
                isolate,
                length,
                &raw mut no_gc,
                allocation_type,
                kTaggedAligned,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let padding_size: i32 = PrimitiveArrayBase_TrustedByteArray_4388::SizeFor(length as i32)
            .wrapping_sub(PrimitiveArrayBase_TrustedByteArray_4388::OffsetOfElementAt(length as i32));
        rt::memset(
            (Self::values(result.op_arrow().op_arrow()) as *mut u8).offset(length as isize) as *mut rt::c_void,
            0i32,
            padding_size as usize,
        );
        result
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle_TrustedByteArray {
        if length > PrimitiveArrayBase_TrustedByteArray_4388::kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        }
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = TrustedCast_TrustedByteArray_b727(
            PrimitiveArrayBase_TrustedByteArray_4388::Allocate_LocalIsolate(
                isolate,
                length,
                &raw mut no_gc,
                allocation_type,
                kTaggedAligned,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let padding_size: i32 = PrimitiveArrayBase_TrustedByteArray_4388::SizeFor(length as i32)
            .wrapping_sub(PrimitiveArrayBase_TrustedByteArray_4388::OffsetOfElementAt(length as i32));
        rt::memset(
            (Self::values(result.op_arrow().op_arrow()) as *mut u8).offset(length as isize) as *mut rt::c_void,
            0i32,
            padding_size as usize,
        );
        result
    }
}

impl TrustedFixedAddressArray {
    #[inline]
    pub unsafe fn New(isolate: *mut Isolate, length: u32) -> DirectHandle_TrustedFixedAddressArray {
        DirectHandle_TrustedFixedAddressArray::new_TrustedFixedAddressArray(TrustedCast_652b(
            FixedIntegerArrayBase_usize_TrustedByteArray::New_Isolate(isolate, length),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl FixedInt32Array {
    pub unsafe fn New_Isolate_AllocationType(
        isolate: *mut Isolate,
        length: u32,
        more_args: *mut AllocationType,
    ) -> Handle_FixedInt32Array {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric_u32::new_u32(length);
        CheckedNumeric_u32::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<i32>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        Cast_FixedInt32Array_ByteArray_Handle(
            ByteArray::New_Isolate(isolate, byte_length, *more_args, kTaggedAligned),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl FixedUInt32Array {
    pub unsafe fn New_Isolate_AllocationType(
        isolate: *mut Isolate,
        length: u32,
        more_args: *mut AllocationType,
    ) -> Handle_FixedUInt32Array {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric_u32::new_u32(length);
        CheckedNumeric_u32::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<u32>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        Cast_FixedUInt32Array_7341(
            ByteArray::New_Isolate(isolate, byte_length, *more_args, kTaggedAligned),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl FixedIntegerArrayBase_usize_TrustedByteArray {
    pub unsafe fn New_Isolate(isolate: *mut Isolate, length: u32) -> Handle_3826 {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric_u32::new_u32(length);
        CheckedNumeric_u32::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<usize>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        TrustedCast_c2cb(
            TrustedByteArray::New_Isolate(isolate, byte_length, allocation_type::kTrusted),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl FixedUInt16Array {
    pub unsafe fn New_Isolate(isolate: *mut Isolate, length: u32) -> Handle_FixedUInt16Array {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric_u32::new_u32(length);
        CheckedNumeric_u32::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<u16>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        Cast_FixedUInt16Array_2569(
            ByteArray::New_Isolate(isolate, byte_length, allocation_type::kYoung, kTaggedAligned),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl FixedInt32Array {
    pub unsafe fn get_element_address(this: *const Self, index: u32) -> usize {
        (ByteArray::values_const(this as *const ByteArray) as *const u8)
            .add((index as usize).wrapping_mul(size_of::<i32>())) as usize
    }
}

impl FixedUInt32Array {
    pub unsafe fn get_element_address(this: *const Self, index: u32) -> usize {
        (ByteArray::values_const(this as *const ByteArray) as *const u8)
            .add((index as usize).wrapping_mul(size_of::<u32>())) as usize
    }
}

impl FixedIntegerArrayBase_usize_TrustedByteArray {
    pub unsafe fn get_element_address(this: *const Self, index: u32) -> usize {
        (TrustedByteArray::values_const(this as *const TrustedByteArray) as *const u8)
            .add((index as usize).wrapping_mul(size_of::<usize>())) as usize
    }
}

impl FixedUInt16Array {
    pub unsafe fn get_element_address(this: *const Self, index: u32) -> usize {
        (ByteArray::values_const(this as *const ByteArray) as *const u8)
            .add((index as usize).wrapping_mul(size_of::<u16>())) as usize
    }
}

impl FixedInt32Array {
    pub unsafe fn get(this: *const Self, index: u32) -> i32 {
        ReadUnalignedValue_i32(Self::get_element_address(this, index))
    }
}

impl FixedUInt32Array {
    pub unsafe fn get(this: *const Self, index: u32) -> u32 {
        ReadUnalignedValue_u32(Self::get_element_address(this, index))
    }
}

impl FixedIntegerArrayBase_usize_TrustedByteArray {
    pub unsafe fn get(this: *const Self, index: u32) -> usize {
        ReadUnalignedValue_usize(Self::get_element_address(this, index))
    }
}

impl FixedUInt16Array {
    pub unsafe fn get(this: *const Self, index: u32) -> u16 {
        ReadUnalignedValue_u16(Self::get_element_address(this, index))
    }
}

impl FixedInt32Array {
    pub unsafe fn set(this: *mut Self, index: u32, value: i32) {
        WriteUnalignedValue_i32(Self::get_element_address(this, index), value);
    }
}

impl FixedUInt32Array {
    pub unsafe fn set(this: *mut Self, index: u32, value: u32) {
        WriteUnalignedValue_u32(Self::get_element_address(this, index), value);
    }
}

impl FixedIntegerArrayBase_usize_TrustedByteArray {
    pub unsafe fn set(this: *mut Self, index: u32, value: usize) {
        WriteUnalignedValue_usize(Self::get_element_address(this, index), value);
    }
}

impl FixedUInt16Array {
    pub unsafe fn set(this: *mut Self, index: u32, value: u16) {
        WriteUnalignedValue_u16(Self::get_element_address(this, index), value);
    }
}

impl FixedInt32Array {
    #[inline]
    pub unsafe fn length(this: *const Self) -> SafeHeapObjectSize {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*(this as *mut ByteArray)).base.base,
        ));
        SafeHeapObjectSize::base_new_u32_ref_d5f9d((len as usize / size_of::<i32>()) as u32)
    }
}

impl FixedUInt32Array {
    #[inline]
    pub unsafe fn length(this: *const Self) -> SafeHeapObjectSize {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*(this as *mut ByteArray)).base.base,
        ));
        SafeHeapObjectSize::base_new_u32_ref_d5f9d((len as usize / size_of::<u32>()) as u32)
    }
}

impl FixedIntegerArrayBase_usize_TrustedByteArray {
    #[inline]
    pub unsafe fn length(this: *const Self) -> SafeHeapObjectSize {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*(this as *mut TrustedByteArray)).base.base,
        ));
        SafeHeapObjectSize::base_new_u32_ref_d5f9d((len as usize / size_of::<usize>()) as u32)
    }
}

impl FixedUInt16Array {
    #[inline]
    pub unsafe fn length(this: *const Self) -> SafeHeapObjectSize {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
            &raw const (*(this as *mut ByteArray)).base.base,
        ));
        SafeHeapObjectSize::base_new_u32_ref_d5f9d((len as usize / size_of::<u16>()) as u32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveArrayBase_ByteArray_u8 {
    pub base: FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveArrayBase_FixedDoubleArray_f64 {
    pub base: FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveArrayBase_TrustedByteArray_4388 {
    pub base: TrustedFixedArrayBase,
}

impl PrimitiveArrayBase_ByteArray_u8 {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut ByteArray { this as *mut ByteArray }
}

impl PrimitiveArrayBase_FixedDoubleArray_f64 {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut FixedDoubleArray { this as *mut FixedDoubleArray }
}

impl PrimitiveArrayBase_TrustedByteArray_4388 {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut TrustedByteArray { this as *mut TrustedByteArray }
}

impl PrimitiveArrayBase_ByteArray_u8 {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const ByteArray { this as *const ByteArray }
}

impl PrimitiveArrayBase_FixedDoubleArray_f64 {
    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const FixedDoubleArray { this as *const FixedDoubleArray }

    #[inline]
    pub unsafe fn length_field(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }
}

impl PrimitiveArrayBase_ByteArray_u8 {
    pub const kElementSize: i32 = size_of::<u8>() as i32;
}

impl PrimitiveArrayBase_FixedDoubleArray_f64 {
    pub const kElementSize: i32 = size_of::<UnalignedDoubleMember>() as i32;
}

impl PrimitiveArrayBase_TrustedByteArray_4388 {
    pub const kElementSize: i32 = size_of::<u8>() as i32;
}

impl PrimitiveArrayBase_FixedDoubleArray_f64 {
    // length() / set_length() are inherited from (Trusted)FixedArrayBase. For
    // primitive arrays capacity() is an alias for length().
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_40648(*Self::length_field(this))
    }
}

impl PrimitiveArrayBase_ByteArray_u8 {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32, tag: ReleaseStoreTag) {
        FixedArrayBase::set_length_ReleaseStoreTag(this as *mut FixedArrayBase, value, tag);
    }
}

impl PrimitiveArrayBase_FixedDoubleArray_f64 {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32, tag: ReleaseStoreTag) {
        FixedArrayBase::set_length_ReleaseStoreTag(this as *mut FixedArrayBase, value, tag);
    }
}

impl PrimitiveArrayBase_ByteArray_u8 {
    // Maximal allowed length, in number of elements. Chosen s.t. the byte size
    // fits into a Smi which is necessary for being able to create a free space
    // filler.
    pub const kMaxLength: u32 = kMaxFixedArrayCapacity;
}

impl PrimitiveArrayBase_FixedDoubleArray_f64 {
    pub const kMaxLength: u32 = kMaxFixedArrayCapacity;
}

impl PrimitiveArrayBase_TrustedByteArray_4388 {
    pub const kMaxLength: u32 = kMaxFixedArrayCapacity;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDoubleArray {
    pub base: PrimitiveArrayBase_FixedDoubleArray_f64,
    pub flexible_array_member_data_: [UnalignedDoubleMember; 0],
}

impl FixedDoubleArray {
    pub const kMapRootIndex: RootIndex = root_index::kFixedDoubleArrayMap;

    #[inline]
    pub unsafe fn OffsetOfDataStart_FixedDoubleArray() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn values(this: *mut Self) -> *mut [UnalignedDoubleMember; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteArray {
    pub base: PrimitiveArrayBase_ByteArray_u8,
    pub flexible_array_member_data_: [u8; 0],
}

impl ByteArray {
    pub const kMapRootIndex: RootIndex = root_index::kByteArrayMap;

    // Given the full object size in bytes, return the length that should be
    // passed to New s.t. an object of the same size is created.
    #[inline]
    pub unsafe fn LengthFor(size_in_bytes: i32) -> u32 {
        size_in_bytes.wrapping_sub(Self::OffsetOfDataStart_ByteArray()) as u32
    }

    #[inline]
    pub unsafe fn OffsetOfDataStart_ByteArray() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn values_const(this: *const Self) -> *const [u8; 0] { &raw const (*this).flexible_array_member_data_ }

    #[inline]
    pub unsafe fn values(this: *mut Self) -> *mut [u8; 0] { &raw mut (*this).flexible_array_member_data_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedByteArray {
    pub base: PrimitiveArrayBase_TrustedByteArray_4388,
    pub flexible_array_member_data_: [u8; 0],
}

impl TrustedByteArray {
    pub const kMapRootIndex: RootIndex = root_index::kTrustedByteArrayMap;

    #[inline]
    pub unsafe fn OffsetOfDataStart_TrustedByteArray() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn OffsetOfDataStart_TrustedFixedAddressArray() -> i32 {
        offset_of!(TrustedFixedAddressArray, base.base.flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn values_const(this: *const Self) -> *const [u8; 0] { &raw const (*this).flexible_array_member_data_ }

    #[inline]
    pub unsafe fn values(this: *mut Self) -> *mut [u8; 0] { &raw mut (*this).flexible_array_member_data_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedInt32Array {
    pub base: ByteArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedUInt32Array {
    pub base: ByteArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedIntegerArrayBase_usize_TrustedByteArray {
    pub base: TrustedByteArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedUInt16Array {
    pub base: ByteArray,
}

impl FixedUInt32Array {
    // Code Generation support.
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 {
        ByteArray::OffsetOfDataStart_ByteArray().wrapping_add(index.wrapping_mul(size_of::<u32>() as i32))
    }
}

impl FixedIntegerArrayBase_usize_TrustedByteArray {
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 {
        TrustedByteArray::OffsetOfDataStart_TrustedByteArray()
            .wrapping_add(index.wrapping_mul(size_of::<usize>() as i32))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedAddressArray {
    pub base: FixedIntegerArrayBase_usize_TrustedByteArray,
}

impl PrimitiveArrayBase_ByteArray_u8 {
    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 {
        ((Self::OffsetOfElementAt(length) as isize).wrapping_add(kObjectAlignmentMask) & !kObjectAlignmentMask) as i32
    }
}

impl PrimitiveArrayBase_FixedDoubleArray_f64 {
    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 {
        ((Self::OffsetOfElementAt(length) as isize).wrapping_add(kObjectAlignmentMask) & !kObjectAlignmentMask) as i32
    }
}

impl PrimitiveArrayBase_TrustedByteArray_4388 {
    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 {
        ((Self::OffsetOfElementAt(length) as isize).wrapping_add(kObjectAlignmentMask) & !kObjectAlignmentMask) as i32
    }
}

impl PrimitiveArrayBase_ByteArray_u8 {
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 {
        ByteArray::OffsetOfDataStart_ByteArray().wrapping_add(index.wrapping_mul(Self::kElementSize))
    }
}

impl PrimitiveArrayBase_FixedDoubleArray_f64 {
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 {
        FixedDoubleArray::OffsetOfDataStart_FixedDoubleArray().wrapping_add(index.wrapping_mul(Self::kElementSize))
    }
}

impl PrimitiveArrayBase_TrustedByteArray_4388 {
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 {
        TrustedByteArray::OffsetOfDataStart_TrustedByteArray().wrapping_add(index.wrapping_mul(Self::kElementSize))
    }
}
