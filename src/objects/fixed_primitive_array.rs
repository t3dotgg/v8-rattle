// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-primitive-array-inl.h, src/objects/fixed-primitive-array.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::memory::{base_ReadUnalignedValue_usize_28_77a81, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::src::base::numerics::checked_math::CheckedNumeric;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, ReleaseStoreTag, allocation_type, kAcquireLoad, kHoleNanInt64,
    kObjectAlignmentMask, kTaggedAligned, kUndefinedNanInt64,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, Handle_3826, Handle_FixedUInt16Array, handle_T_LocalIsolate_ptr_77,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::json::json_parser::JsonParser_BuildJsonArray_Lambda_1040;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_TrustedCast_T_SourceLocation_390_77a4d, internal_UncheckedCast_Tagged_HeapObject_244_eea31,
};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase, kMaxFixedArrayCapacity};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::UnalignedDoubleMember;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, root_index};
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::memcopy::MemMove;
use rt::offset_of;

impl PrimitiveArrayBase_ByteArray_u8 {
    #[inline]
    pub unsafe fn internal_get_i32_const_ed5bf(this: *const Self, index: i32) -> u8 {
        *(ByteArray::values_const(Self::derived_const(this)) as *const u8).offset(index as isize)
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: i32, value: u8) {
        *(ByteArray::values(Self::derived(this)) as *mut u8).offset(index as isize) = value;
    }

    /// Due to right-trimming (which creates a filler object before publishing the
    /// length through a release-store, see Heap::RightTrimArray), concurrent
    /// visitors need to read the length with acquire semantics.
    #[inline]
    pub unsafe fn internal_AllocatedSize_const_5c2e7(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_899b3(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut FixedArrayBase::length_AcquireLoadTag(this as *const FixedArrayBase, kAcquireLoad),
        ) as i32)
    }

    /// Gives access to raw memory which stores the array's data.
    /// Note that on 32-bit archs and on 64-bit platforms with pointer compression
    /// the pointers to 8-byte size elements are not guaranteed to be aligned.
    #[inline]
    pub unsafe fn internal_begin_d7ccd(this: *mut Self) -> *mut u8 {
        (ByteArray::values(Self::derived(this)) as *mut u8).add(0)
    }

    #[inline]
    pub unsafe fn internal_end_3258b(this: *mut Self) -> *mut u8 {
        (ByteArray::values(Self::derived(this)) as *mut u8).offset(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                this as *const FixedArrayBase,
            )) as isize,
        )
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_8a1fe(
        isolate: *mut Isolate,
        length: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<ByteArray> {
        // Note 0-length is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-length instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ByteArray>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_899b3(length as i32),
                allocation,
                AllocationHint::new(),
                alignment,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(ByteArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(xs.op_arrow() as *mut FixedArrayBase, length);
        internal_handle_T_Isolate_ptr_72_3c72b::<ByteArray>(xs, isolate)
    }

    pub unsafe fn internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_8f24e(
        isolate: *mut LocalIsolate,
        length: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<ByteArray> {
        // Note 0-length is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-length instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ByteArray>(FactoryBase::<LocalFactory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_5e139(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, Self::internal_SizeFor_i32_899b3(length as i32), allocation, AllocationHint::new(), alignment));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(ByteArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(xs.op_arrow() as *mut FixedArrayBase, length);
        handle_T_LocalIsolate_ptr_77::<ByteArray>(xs, isolate)
    }

    /// TODO(375937549): Convert to use uint32_t.
    #[inline]
    pub unsafe fn internal_SizeFor_i32_899b3(length: i32) -> i32 {
        ((Self::internal_OffsetOfElementAt_i32_f163e(length) as isize).wrapping_add(kObjectAlignmentMask)
            & !kObjectAlignmentMask) as i32
    }

    #[inline]
    pub unsafe fn internal_OffsetOfElementAt_i32_f163e(index: i32) -> i32 {
        ByteArray::OffsetOfDataStart_ByteArray().wrapping_add(index.wrapping_mul(kElementSize))
    }
}

impl PrimitiveArrayBase_FixedDoubleArray_f64 {
    #[inline]
    pub unsafe fn internal_AllocatedSize_const_b3943(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_1c1a1(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut FixedArrayBase::length_AcquireLoadTag(this as *const FixedArrayBase, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_begin_fff8d(this: *mut Self) -> *mut UnalignedDoubleMember {
        (FixedDoubleArray::values(Self::derived(this)) as *mut UnalignedDoubleMember).add(0)
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_3b840(
        isolate: *mut Isolate,
        length: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<FixedDoubleArray> {
        // Note 0-length is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-length instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<FixedDoubleArray>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_1c1a1(length as i32),
                allocation,
                AllocationHint::new(),
                alignment,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(FixedDoubleArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(xs.op_arrow() as *mut FixedArrayBase, length);
        internal_handle_T_Isolate_ptr_72_3c72b::<FixedDoubleArray>(xs, isolate)
    }

    pub unsafe fn internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_21747(
        isolate: *mut LocalIsolate,
        length: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<FixedDoubleArray> {
        // Note 0-length is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-length instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<FixedDoubleArray>(FactoryBase::<LocalFactory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_5e139(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, Self::internal_SizeFor_i32_1c1a1(length as i32), allocation, AllocationHint::new(), alignment));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(FixedDoubleArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(xs.op_arrow() as *mut FixedArrayBase, length);
        handle_T_LocalIsolate_ptr_77::<FixedDoubleArray>(xs, isolate)
    }

    #[inline]
    pub unsafe fn length_field(this: *const Self) -> *const u32 {
        &raw const (*Self::derived_const(this)).base.base.length_
    }

    pub const kElementSize: i32 = size_of::<UnalignedDoubleMember>() as i32;

    /// length() / set_length() are inherited from (Trusted)FixedArrayBase. For
    /// primitive arrays capacity() is an alias for length().
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_feac3(*Self::length_field(this))
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_1c1a1(length: i32) -> i32 {
        ((Self::internal_OffsetOfElementAt_i32_73d83(length) as isize).wrapping_add(kObjectAlignmentMask)
            & !kObjectAlignmentMask) as i32
    }

    #[inline]
    pub unsafe fn internal_OffsetOfElementAt_i32_73d83(index: i32) -> i32 {
        FixedDoubleArray::OffsetOfDataStart_FixedDoubleArray().wrapping_add(index.wrapping_mul(Self::kElementSize))
    }
}

impl PrimitiveArrayBase_TrustedByteArray_4388 {
    #[inline]
    pub unsafe fn internal_AllocatedSize_const_ccfa3(this: *const Self) -> i32 {
        Self::internal_SizeFor_i32_8a283(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut TrustedFixedArrayBase::length_AcquireLoadTag(this as *const TrustedFixedArrayBase, kAcquireLoad),
        ) as i32)
    }

    #[inline]
    pub unsafe fn internal_begin_61dbb(this: *mut Self) -> *mut u8 {
        (TrustedByteArray::values(Self::derived(this)) as *mut u8).add(0)
    }

    #[inline]
    pub unsafe fn internal_end_d0304(this: *mut Self) -> *mut u8 {
        (TrustedByteArray::values(Self::derived(this)) as *mut u8).offset(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                this as *const TrustedFixedArrayBase,
            )) as isize,
        )
    }

    #[inline]
    pub unsafe fn DataSize(this: *const Self) -> i32 {
        let data_size = Self::internal_SizeFor_i32_8a283(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut TrustedFixedArrayBase::ulength(this as *const TrustedFixedArrayBase),
        ) as i32)
        .wrapping_sub(TrustedByteArray::OffsetOfDataStart_TrustedByteArray());
        data_size
    }

    pub unsafe fn internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_e322a(
        isolate: *mut Isolate,
        length: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<TrustedByteArray> {
        // Note 0-length is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-length instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedByteArray>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::internal_SizeFor_i32_8a283(length as i32),
                allocation,
                AllocationHint::new(),
                alignment,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(TrustedByteArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        TrustedFixedArrayBase::set_length(xs.op_arrow() as *mut TrustedFixedArrayBase, length);
        internal_handle_T_Isolate_ptr_72_3c72b::<TrustedByteArray>(xs, isolate)
    }

    pub unsafe fn internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_60124(
        isolate: *mut LocalIsolate,
        length: u32,
        no_gc_out: *mut __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<TrustedByteArray> {
        // Note 0-length is explicitly allowed since not all subtypes can be
        // assumed to have canonical 0-length instances.
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedByteArray>(FactoryBase::<LocalFactory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_5e139(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, Self::internal_SizeFor_i32_8a283(length as i32), allocation, AllocationHint::new(), alignment));
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            roots.object_at(TrustedByteArray::kMapRootIndex),
            SourceLocation::CurrentIfDebug(),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            map,
            SKIP_WRITE_BARRIER,
        );
        TrustedFixedArrayBase::set_length(xs.op_arrow() as *mut TrustedFixedArrayBase, length);
        handle_T_LocalIsolate_ptr_77::<TrustedByteArray>(xs, isolate)
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_8a283(length: i32) -> i32 {
        ((Self::internal_OffsetOfElementAt_i32_3ec18(length) as isize).wrapping_add(kObjectAlignmentMask)
            & !kObjectAlignmentMask) as i32
    }

    #[inline]
    pub unsafe fn internal_OffsetOfElementAt_i32_3ec18(index: i32) -> i32 {
        TrustedByteArray::OffsetOfDataStart_TrustedByteArray().wrapping_add(index.wrapping_mul(kElementSize))
    }
}

impl FixedDoubleArray {
    /// Note this returns FixedArrayBase due to canonicalization to
    /// empty_fixed_array.
    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArrayBase> {
        if length > kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle::<FixedArrayBase>::new_T_172::<FixedArray>(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        Handle::<FixedArrayBase>::new_T_172::<Self>(internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(PrimitiveArrayBase_FixedDoubleArray_f64::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_3b840(isolate, length, &raw mut no_gc, allocation, kTaggedAligned), SourceLocation::CurrentIfDebug()))
    }

    #[inline]
    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        length: u32,
        allocation: AllocationType,
    ) -> Handle<FixedArrayBase> {
        if length > kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle::<FixedArrayBase>::new_T_172::<FixedArray>(
                FactoryBase::<LocalFactory>::internal_empty_fixed_array_a6cf8(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                ),
            );
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        Handle::<FixedArrayBase>::new_T_172::<Self>(internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(PrimitiveArrayBase_FixedDoubleArray_f64::internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_21747(isolate, length, &raw mut no_gc, allocation, kTaggedAligned), SourceLocation::CurrentIfDebug()))
    }

    #[inline]
    pub unsafe fn New<T: Copy>(
        isolate: *mut Isolate,
        length: u32,
        elements_callback: JsonParser_BuildJsonArray_Lambda_1040<T>,
        allocation: AllocationType,
    ) -> Handle<FixedArrayBase> {
        if length > kMaxLength {
            FatalNoSecurityImpact(
                c"Fatal JavaScript invalid size error %d (see crbug.com/1201626)".as_ptr(),
                rt::va!(length),
            );
        } else if length == 0 {
            return Handle::<FixedArrayBase>::new_T_172::<FixedArray>(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let array = internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(PrimitiveArrayBase_FixedDoubleArray_f64::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_3b840(isolate, length, &raw mut no_gc, allocation, kTaggedAligned), SourceLocation::CurrentIfDebug());
        for i in 0..length {
            Self::set(
                array.internal_op_arrow_const_e867b().op_arrow(),
                i,
                JsonParser_BuildJsonArray_Lambda_1040::<T>::call(&raw const elements_callback, i),
            );
        }
        Handle::<FixedArrayBase>::new_T_172::<Self>(array)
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
    pub unsafe fn get(
        array: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        index: u32,
        isolate: *mut Isolate,
    ) -> Handle<Object> {
        if Self::is_the_hole(array.op_arrow(), index) {
            Handle::<Object>::new_T_172::<TheHole>(FactoryBase::<Factory>::internal_the_hole_value_53af7(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        } else if Self::is_undefined(array.op_arrow(), index) {
            Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        } else {
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumber::<0>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    Self::get_scalar(array.op_arrow(), index),
                ),
            )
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
    #[inline]
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle<Self> {
        if length > kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        } else if length == 0 {
            return FactoryBase::<Factory>::internal_empty_byte_array_cd95e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            );
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(PrimitiveArrayBase_ByteArray_u8::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_8a1fe(isolate, length, &raw mut no_gc, allocation, alignment), SourceLocation::CurrentIfDebug());
        let padding_size = PrimitiveArrayBase_ByteArray_u8::internal_SizeFor_i32_899b3(length as i32)
            .wrapping_sub(PrimitiveArrayBase_ByteArray_u8::internal_OffsetOfElementAt_i32_f163e(length as i32));
        rt::memset(
            (Self::values(result.internal_op_arrow_const_e867b().op_arrow()) as *mut u8).offset(length as isize)
                as *mut rt::c_void,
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
    ) -> Handle<Self> {
        if length > kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        } else if length == 0 {
            return FactoryBase::<LocalFactory>::internal_empty_byte_array_40089(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
            );
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(PrimitiveArrayBase_ByteArray_u8::internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_8f24e(isolate, length, &raw mut no_gc, allocation, alignment), SourceLocation::CurrentIfDebug());
        let padding_size = PrimitiveArrayBase_ByteArray_u8::internal_SizeFor_i32_899b3(length as i32)
            .wrapping_sub(PrimitiveArrayBase_ByteArray_u8::internal_OffsetOfElementAt_i32_f163e(length as i32));
        rt::memset(
            (Self::values(result.internal_op_arrow_const_e867b().op_arrow()) as *mut u8).offset(length as isize)
                as *mut rt::c_void,
            0i32,
            padding_size as usize,
        );
        result
    }
}

impl TrustedByteArray {
    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, length: u32, allocation_type: AllocationType) -> Handle<Self> {
        if length > kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_TrustedCast_T_SourceLocation_390_77a4d::<Self, Self>(PrimitiveArrayBase_TrustedByteArray_4388::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_e322a(isolate, length, &raw mut no_gc, allocation_type, kTaggedAligned), SourceLocation::CurrentIfDebug());
        let padding_size = PrimitiveArrayBase_TrustedByteArray_4388::internal_SizeFor_i32_8a283(length as i32)
            .wrapping_sub(PrimitiveArrayBase_TrustedByteArray_4388::internal_OffsetOfElementAt_i32_3ec18(
                length as i32,
            ));
        rt::memset(
            (Self::values(result.internal_op_arrow_const_e867b().op_arrow()) as *mut u8).offset(length as isize)
                as *mut rt::c_void,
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
    ) -> Handle<Self> {
        if length > kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        }
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = internal_TrustedCast_T_SourceLocation_390_77a4d::<Self, Self>(PrimitiveArrayBase_TrustedByteArray_4388::internal_Allocate_LocalIsolate_LocalIsolate_ptr_u32_optional_DisallowGarbageCo_60124(isolate, length, &raw mut no_gc, allocation_type, kTaggedAligned), SourceLocation::CurrentIfDebug());
        let padding_size = PrimitiveArrayBase_TrustedByteArray_4388::internal_SizeFor_i32_8a283(length as i32)
            .wrapping_sub(PrimitiveArrayBase_TrustedByteArray_4388::internal_OffsetOfElementAt_i32_3ec18(
                length as i32,
            ));
        rt::memset(
            (Self::values(result.internal_op_arrow_const_e867b().op_arrow()) as *mut u8).offset(length as isize)
                as *mut rt::c_void,
            0i32,
            padding_size as usize,
        );
        result
    }
}

impl TrustedFixedAddressArray {
    /// {MoreArgs...} allows passing the `AllocationType` if `Base` is `ByteArray`.
    #[inline]
    pub unsafe fn New(isolate: *mut Isolate, length: u32) -> DirectHandle<Self> {
        DirectHandle::<Self>::internal_new_T_674_f08ef(internal_TrustedCast_T_SourceLocation_390_77a4d::<
            FixedIntegerArrayBase<usize, TrustedByteArray>,
            Self,
        >(
            FixedIntegerArrayBase::<usize, TrustedByteArray>::internal_New_Isolate_Isolate_ptr_u32_330_62342(
                isolate, length,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl<T: Copy> FixedIntegerArrayBase<T, ByteArray> {
    /// {MoreArgs...} allows passing the `AllocationType` if `Base` is `ByteArray`.
    pub unsafe fn New(isolate: *mut Isolate, length: u32, more_args: *mut AllocationType) -> Handle<Self> {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric::<u32>::new_u32(length);
        CheckedNumeric::<u32>::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<T>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        internal_Cast_T_SourceLocation_520_d4b93::<ByteArray, FixedIntegerArrayBase<T, ByteArray>>(
            ByteArray::New_Isolate(isolate, byte_length, *more_args, kTaggedAligned),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn internal_get_element_address_u32_const_60e25(this: *const Self, index: u32) -> usize {
        (ByteArray::values_const(this as *const ByteArray) as *const u8)
            .add((index as usize).wrapping_mul(size_of::<T>())) as usize
    }

    /// Get/set the contents of this array.
    pub unsafe fn internal_get_u32_const_3915d(this: *const Self, index: u32) -> T {
        base_ReadUnalignedValue_usize_28_77a81::<T>(Self::internal_get_element_address_u32_const_60e25(this, index))
    }

    pub unsafe fn set(this: *mut Self, index: u32, value: T) {
        base_WriteUnalignedValue_usize_T_53_e5471::<T>(
            Self::internal_get_element_address_u32_const_60e25(this, index),
            value,
        );
    }

    #[inline]
    pub unsafe fn internal_length_const_2ac3f(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            this as *const FixedArrayBase,
        ));
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01((len as usize / size_of::<T>()) as u32)
    }
}

impl FixedIntegerArrayBase<usize, TrustedByteArray> {
    pub unsafe fn internal_New_Isolate_Isolate_ptr_u32_330_62342(isolate: *mut Isolate, length: u32) -> Handle_3826 {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric::<u32>::new_u32(length);
        CheckedNumeric::<u32>::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<usize>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        internal_TrustedCast_T_SourceLocation_390_77a4d::<
            TrustedByteArray,
            FixedIntegerArrayBase<usize, TrustedByteArray>,
        >(
            TrustedByteArray::New_Isolate(isolate, byte_length, allocation_type::kTrusted),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn internal_get_element_address_u32_const_e2b11(this: *const Self, index: u32) -> usize {
        (TrustedByteArray::values_const(this as *const TrustedByteArray) as *const u8)
            .add((index as usize).wrapping_mul(size_of::<usize>())) as usize
    }

    pub unsafe fn internal_get_u32_const_2f1a0(this: *const Self, index: u32) -> usize {
        base_ReadUnalignedValue_usize_28_77a81::<usize>(Self::internal_get_element_address_u32_const_e2b11(this, index))
    }

    pub unsafe fn set_usize(this: *mut Self, index: u32, value: usize) {
        base_WriteUnalignedValue_usize_T_53_e5471::<usize>(
            Self::internal_get_element_address_u32_const_e2b11(this, index),
            value,
        );
    }

    #[inline]
    pub unsafe fn internal_length_const_9d7e5(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
            this as *const TrustedFixedArrayBase,
        ));
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01((len as usize / size_of::<usize>()) as u32)
    }

    /// Code Generation support.
    #[inline]
    pub unsafe fn internal_OffsetOfElementAt_i32_22cfa(index: i32) -> i32 {
        TrustedByteArray::OffsetOfDataStart_TrustedByteArray()
            .wrapping_add(index.wrapping_mul(size_of::<usize>() as i32))
    }
}

impl FixedIntegerArrayBase<u16, ByteArray> {
    pub unsafe fn internal_New_Isolate_Isolate_ptr_u32_330_ea940(
        isolate: *mut Isolate,
        length: u32,
    ) -> Handle_FixedUInt16Array {
        let mut byte_length: u32 = 0;
        let mut checked_byte_length = CheckedNumeric::<u32>::new_u32(length);
        CheckedNumeric::<u32>::op_mul_assign_usize(&raw mut checked_byte_length, size_of::<u16>());
        rt::check!(
            checked_byte_length.AssignIfValid_u32(&raw mut byte_length),
            V8_Fatal,
            c"checked_byte_length.AssignIfValid(&byte_length)"
        );
        internal_Cast_T_SourceLocation_520_d4b93::<ByteArray, FixedIntegerArrayBase<u16, ByteArray>>(
            ByteArray::New_Isolate(isolate, byte_length, allocation_type::kYoung, kTaggedAligned),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveArrayBase<Derived, ElementT_, Super> {
    pub base: Super,
    pub _of: std::marker::PhantomData<(Derived, ElementT_)>,
}

pub type PrimitiveArrayBase_ByteArray_u8 = PrimitiveArrayBase<ByteArray, u8, FixedArrayBase>;

pub type PrimitiveArrayBase_FixedDoubleArray_f64 = PrimitiveArrayBase<FixedDoubleArray, f64, FixedArrayBase>;

pub type PrimitiveArrayBase_TrustedByteArray_4388 = PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>;

impl<Derived: Copy, ElementT_: Copy, Super: Copy> PrimitiveArrayBase<Derived, ElementT_, Super> {
    #[inline(always)]
    pub unsafe fn derived(this: *mut Self) -> *mut Derived { this as *mut Derived }

    #[inline(always)]
    pub unsafe fn derived_const(this: *const Self) -> *const Derived { this as *const Derived }
}

pub const kElementSize: i32 = size_of::<u8>() as i32;

impl<Derived: Copy, ElementT_: Copy> PrimitiveArrayBase<Derived, ElementT_, FixedArrayBase> {
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, value: u32, tag: ReleaseStoreTag) {
        FixedArrayBase::set_length_ReleaseStoreTag(this as *mut FixedArrayBase, value, tag);
    }
}

/// Maximal allowed length, in number of elements. Chosen s.t. the byte size
/// fits into a Smi which is necessary for being able to create a free space
/// filler.
pub const kMaxLength: u32 = kMaxFixedArrayCapacity;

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

    /// Given the full object size in bytes, return the length that should be
    /// passed to New s.t. an object of the same size is created.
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
pub struct FixedIntegerArrayBase<T, Base> {
    pub base: Base,
    pub _of: std::marker::PhantomData<T>,
}

impl FixedIntegerArrayBase<u32, ByteArray> {
    #[inline]
    pub unsafe fn internal_OffsetOfElementAt_i32_4446f(index: i32) -> i32 {
        ByteArray::OffsetOfDataStart_ByteArray().wrapping_add(index.wrapping_mul(size_of::<u32>() as i32))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedAddressArray {
    pub base: FixedIntegerArrayBase<usize, TrustedByteArray>,
}
