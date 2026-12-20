// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/materialized-object-store.cc, src/deoptimizer/materialized-object-store.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::distance::distance___wrap_iter_usize_ptr;
use crate::lib::__iterator::wrap_iter::op_eq;
use crate::lib::__optional::make_optional::make_optional_u32_0;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__vector::vector::vector_usize;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::checked_cast_u32_CheckOnFailure_usize;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::copies::base::logging::{CmpGTImpl_u32_u32, CmpLTImpl_u32_u32};
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_usize_ptr_usize;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_usize_ptr;
use crate::src::copies::lib::__optional::optional::optional_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_FixedArray, Handle_FixedArray, Handle_Object};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::Cast_FixedArray_Object_Handle;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

impl MaterializedObjectStore {
    pub unsafe fn Get(this: *mut Self, fp: usize) -> DirectHandle_FixedArray {
        let mut index = Self::StackIdToIndex(this, fp);
        if !index.base.base.base.base.base.has_value() {
            return DirectHandle_FixedArray::new_FixedArray(Handle_FixedArray::null());
        }
        let array = Self::GetStackEntries(this);
        let _cmp = CmpGTImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
            )),
            *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
        );
        rt::check!(_cmp, V8_Fatal, c"array->ulength().value() > *index");
        DirectHandle_FixedArray::new_FixedArray(Cast_FixedArray_Object_Handle(
            Handle_Object::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::get(
                    array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
                ),
                Self::isolate(this),
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    pub unsafe fn Set(this: *mut Self, fp: usize, materialized_objects: DirectHandle_FixedArray) {
        let mut index = Self::StackIdToIndex(this, fp);
        if !index.base.base.base.base.base.has_value() {
            index = optional_u32::new_u32_0(checked_cast_u32_CheckOnFailure_usize(
                vector_usize::__Cr_size_const_9a6d6(&raw const (*this).frame_fps_),
            ));
            vector_usize::__Cr_push_back_usize_ref_dd770(&raw mut (*this).frame_fps_, &raw const fp);
        }
        let array =
            Self::EnsureStackEntries(this, (*optional_u32::__Cr_op_deref_7b1ba(&raw mut index)).wrapping_add(1));
        TaggedArrayBase_FixedArray_Object::set(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            *optional_u32::__Cr_op_deref_7b1ba(&raw mut index),
            Tagged_Object::new_TaggedImpl_1_usize(materialized_objects.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }

    pub unsafe fn Remove(this: *mut Self, fp: usize) -> bool {
        let it = find___wrap_iter_usize_ptr_usize(
            vector_usize::__Cr_begin_0d1a4(&raw mut (*this).frame_fps_),
            vector_usize::__Cr_end_cc3a1(&raw mut (*this).frame_fps_),
            fp,
        );
        let a_2 = vector_usize::__Cr_end_cc3a1(&raw mut (*this).frame_fps_);
        if op_eq(it, a_2) {
            return false;
        }
        let index =
            distance___wrap_iter_usize_ptr(vector_usize::__Cr_begin_0d1a4(&raw mut (*this).frame_fps_), it) as u32;
        vector_usize::erase(&raw mut (*this).frame_fps_, __wrap_iter_const_usize_ptr::new_usize_ptr_0(it));
        let array = Heap::materialized_objects(Isolate::heap(Self::isolate(this)));
        let _cmp = CmpLTImpl_u32_u32(
            index,
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*array.op_arrow()).base.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"index < array->ulength().value()");
        let fps_size =
            checked_cast_u32_CheckOnFailure_usize(vector_usize::__Cr_size_const_9a6d6(&raw const (*this).frame_fps_));
        for i in index..fps_size {
            TaggedArrayBase_FixedArray_Object::set(
                array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                TaggedArrayBase_FixedArray_Object::get(
                    array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i.wrapping_add(1),
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        TaggedArrayBase_FixedArray_Object::set(
            array.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            fps_size,
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base.base,
            ),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        true
    }

    pub unsafe fn StackIdToIndex(this: *mut Self, fp: usize) -> optional_u32 {
        let it = find___wrap_iter_usize_ptr_usize(
            vector_usize::__Cr_begin_0d1a4(&raw mut (*this).frame_fps_),
            vector_usize::__Cr_end_cc3a1(&raw mut (*this).frame_fps_),
            fp,
        );
        let a_2 = vector_usize::__Cr_end_cc3a1(&raw mut (*this).frame_fps_);
        if op_eq(it, a_2) {
            optional_u32::new_nullopt_t(nullopt)
        } else {
            make_optional_u32_0(distance___wrap_iter_usize_ptr(
                vector_usize::__Cr_begin_0d1a4(&raw mut (*this).frame_fps_),
                it,
            ) as u32)
        }
    }

    pub unsafe fn GetStackEntries(this: *mut Self) -> DirectHandle_FixedArray {
        DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Heap::materialized_objects(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    pub unsafe fn EnsureStackEntries(this: *mut Self, length: u32) -> DirectHandle_FixedArray {
        let array = Self::GetStackEntries(this);
        let array_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        if array_len >= length {
            return array;
        }
        let mut new_length: u32 = if length > 10 { length } else { 10 };
        if new_length < 2u32.wrapping_mul(array_len) {
            new_length = 2u32.wrapping_mul(array_len);
        }
        let new_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory,
            new_length,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        for i in 0..array_len {
            TaggedArrayBase_FixedArray_Object::set(
                new_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                TaggedArrayBase_FixedArray_Object::get(
                    array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        let undefined_value = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base;
        for i in array_len..length {
            TaggedArrayBase_FixedArray_Object::set(
                new_array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(undefined_value.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        Heap::SetRootMaterializedObjects(Isolate::heap(Self::isolate(this)), new_array.op_deref());
        new_array
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaterializedObjectStore {
    pub isolate_: *mut Isolate,
    pub frame_fps_: vector_usize,
}

impl MaterializedObjectStore {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_usize::__Cr_dtor_37e37(&raw mut (*this).frame_fps_); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { isolate_: isolate, frame_fps_: vector_usize::__Cr_new_ed013() }
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}
