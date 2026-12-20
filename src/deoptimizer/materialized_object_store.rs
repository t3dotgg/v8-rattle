// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/materialized-object-store.cc, src/deoptimizer/materialized-object-store.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_d2a2d;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__optional::make_optional::__Cr_make_optional_T_67_66c65;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::checked_cast_u32_CheckOnFailure_usize;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::copies::base::logging::{CmpGTImpl_u32_u32, CmpLTImpl_u32_u32};
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_usize_ptr_usize;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

impl MaterializedObjectStore {
    pub unsafe fn Get(this: *mut Self, fp: usize) -> DirectHandle<FixedArray> {
        let mut index = Self::StackIdToIndex(this, fp);
        if !index.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return DirectHandle::<FixedArray>::internal_new_T_674_f08ef(Handle::<FixedArray>::null());
        }
        let array = Self::GetStackEntries(this);
        let _cmp = CmpGTImpl_u32_u32(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            )),
            *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index),
        );
        rt::check!(_cmp, V8_Fatal, c"array->ulength().value() > *index");
        DirectHandle::<FixedArray>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            FixedArray,
        >(
            Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index),
                ),
                Self::isolate(this),
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    pub unsafe fn Set(this: *mut Self, fp: usize, materialized_objects: DirectHandle<FixedArray>) {
        let mut index = Self::StackIdToIndex(this, fp);
        if !index.base.base.base.base.base.__Cr_has_value_const_bef97() {
            index = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(checked_cast_u32_CheckOnFailure_usize(
                vector_ElementOfImplCorpusType::size(&raw const (*this).frame_fps_),
            ));
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut (*this).frame_fps_, fp);
        }
        let array = Self::EnsureStackEntries(
            this,
            (*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index)).wrapping_add(1),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut index),
            Tagged_Object::new_TaggedImpl_1_usize(materialized_objects.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
    }

    pub unsafe fn Remove(this: *mut Self, fp: usize) -> bool {
        let it = find___wrap_iter_usize_ptr_usize(
            vector_ElementOfImplCorpusType::begin(&raw mut (*this).frame_fps_),
            vector_ElementOfImplCorpusType::end(&raw mut (*this).frame_fps_),
            fp,
        );
        if __Cr_op_eq_T_T_bc68b::<usize>(it, vector_ElementOfImplCorpusType::end(&raw mut (*this).frame_fps_)) {
            return false;
        }
        let index =
            __Cr_distance_T_T_73_d2a2d::<usize>(vector_ElementOfImplCorpusType::begin(&raw mut (*this).frame_fps_), it)
                as u32;
        vector_ElementOfImplCorpusType::__Cr_erase_T_95407(
            &raw mut (*this).frame_fps_,
            __wrap_iter::<*const usize>::new_T_56(it),
        );
        let array = Heap::materialized_objects(Isolate::heap(Self::isolate(this)));
        let _cmp = CmpLTImpl_u32_u32(
            index,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                array.op_arrow() as *const FixedArrayBase
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"index < array->ulength().value()");
        let fps_size =
            checked_cast_u32_CheckOnFailure_usize(vector_ElementOfImplCorpusType::size(&raw const (*this).frame_fps_));
        for i in index..fps_size {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                array.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i.wrapping_add(1),
                ),
                kDefaultMode,
            );
        }
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            array.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            fps_size,
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base.base,
            ),
            kDefaultMode,
        );
        true
    }

    pub unsafe fn StackIdToIndex(this: *mut Self, fp: usize) -> __Cr_optional_15d95<u32> {
        let it = find___wrap_iter_usize_ptr_usize(
            vector_ElementOfImplCorpusType::begin(&raw mut (*this).frame_fps_),
            vector_ElementOfImplCorpusType::end(&raw mut (*this).frame_fps_),
            fp,
        );
        if __Cr_op_eq_T_T_bc68b::<usize>(it, vector_ElementOfImplCorpusType::end(&raw mut (*this).frame_fps_)) {
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt)
        } else {
            __Cr_make_optional_T_67_66c65::<u32>(__Cr_distance_T_T_73_d2a2d::<usize>(
                vector_ElementOfImplCorpusType::begin(&raw mut (*this).frame_fps_),
                it,
            ) as u32)
        }
    }

    pub unsafe fn GetStackEntries(this: *mut Self) -> DirectHandle<FixedArray> {
        DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Heap::materialized_objects(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    pub unsafe fn EnsureStackEntries(this: *mut Self, length: u32) -> DirectHandle<FixedArray> {
        let array = Self::GetStackEntries(this);
        let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        if array_len >= length {
            return array;
        }
        let mut new_length: u32 = if length > 10 { length } else { 10 };
        if new_length < 2u32.wrapping_mul(array_len) {
            new_length = 2u32.wrapping_mul(array_len);
        }
        let new_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                new_length,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        for i in 0..array_len {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                new_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                kDefaultMode,
            );
        }
        let undefined_value = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base;
        for i in array_len..length {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                new_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(undefined_value.base),
                kDefaultMode,
            );
        }
        Heap::SetRootMaterializedObjects(Isolate::heap(Self::isolate(this)), new_array.internal_op_deref_const_6bcd5());
        new_array
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaterializedObjectStore {
    pub isolate_: *mut Isolate,
    pub frame_fps_: vector_ElementOfImplCorpusType,
}

impl MaterializedObjectStore {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).frame_fps_);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { isolate_: isolate, frame_fps_: vector_ElementOfImplCorpusType::new() }
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}
