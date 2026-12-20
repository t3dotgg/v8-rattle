// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/materialized-object-store.cc, src/deoptimizer/materialized-object-store.h

use crate::lib::algorithm::find_usize;
use crate::lib::iterator::{__wrap_iter, distance_4, eq_wrap_iter};
use crate::lib::optional::{NULLOPT, make_optional, optional};
use crate::lib::vector::VectorElementOfImplCorpusTypeAllocator;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{check_lt_2, v8_fatal};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::copies::base::logging::cmp_gt_impl_lhs_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaterializedObjectStore {
    pub isolate: *mut Isolate,
    pub frame_fps: VectorElementOfImplCorpusTypeAllocator,
}

impl MaterializedObjectStore {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).frame_fps);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { isolate, frame_fps: VectorElementOfImplCorpusTypeAllocator::new() }
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    pub unsafe fn get(this: *mut Self, fp: usize) -> DirectHandle<FixedArray> {
        let mut index = Self::stack_id_to_index(this, fp);
        if !index.base.base.base.base.base.has_value() {
            return DirectHandle::from_handle(Handle::<FixedArray>::null());
        }
        let array = Self::get_stack_entries(this);
        let _cmp = cmp_gt_impl_lhs_u32(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                array.arrow().arrow().arrow() as *const FixedArrayBase,
            )),
            *optional::<u32>::deref_mut(&raw mut index),
        );
        rt::check!(_cmp, v8_fatal, c"array->ulength().value() > *index");
        DirectHandle::from_handle(cast::<Handle<Object>, Handle<FixedArray>, FixedArray, Object>(
            Handle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    *optional::<u32>::deref_mut(&raw mut index),
                ),
                Self::isolate(this),
            ),
        ))
    }

    pub unsafe fn set(this: *mut Self, fp: usize, materialized_objects: DirectHandle<FixedArray>) {
        let mut index = Self::stack_id_to_index(this, fp);
        if !index.base.base.base.base.base.has_value() {
            index = optional::<u32>::from_v(checked_cast_u32_usize(VectorElementOfImplCorpusTypeAllocator::size(
                &raw const (*this).frame_fps,
            )));
            VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(&raw mut (*this).frame_fps, fp);
        }
        let array = Self::ensure_stack_entries(this, (*optional::<u32>::deref_mut(&raw mut index)).wrapping_add(1));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            *optional::<u32>::deref_mut(&raw mut index),
            TaggedObject::from_tagged_impl(materialized_objects.deref().base.base),
            DEFAULT_MODE,
        );
    }

    pub unsafe fn remove(this: *mut Self, fp: usize) -> bool {
        let it = find_usize::<*mut usize>(
            VectorElementOfImplCorpusTypeAllocator::begin(&raw mut (*this).frame_fps),
            VectorElementOfImplCorpusTypeAllocator::end(&raw mut (*this).frame_fps),
            fp,
        );
        if eq_wrap_iter::<usize>(it, VectorElementOfImplCorpusTypeAllocator::end(&raw mut (*this).frame_fps)) {
            return false;
        }
        let index = distance_4::<__wrap_iter<*mut usize>, *mut usize>(
            VectorElementOfImplCorpusTypeAllocator::begin(&raw mut (*this).frame_fps),
            it,
        ) as u32;
        VectorElementOfImplCorpusTypeAllocator::erase_ptr___wrap_iter(
            &raw mut (*this).frame_fps,
            __wrap_iter::<*const usize>::from_ptr(it),
        );
        let array = Heap::materialized_objects(Isolate::heap(Self::isolate(this)));
        check_lt_2!(
            index,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                array.arrow() as *const FixedArrayBase
            )),
            c"index < array->ulength().value()"
        );
        let fps_size =
            checked_cast_u32_usize(VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).frame_fps));
        for i in index..fps_size {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                array.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                <TaggedArrayBase<FixedArray, Object>>::get(
                    array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i + 1,
                ),
                DEFAULT_MODE,
            );
        }
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            array.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            fps_size,
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(Self::isolate(this)).undefined_value().base.base.base,
            ),
            DEFAULT_MODE,
        );
        true
    }

    pub unsafe fn stack_id_to_index(this: *mut Self, fp: usize) -> optional<u32> {
        let it = find_usize::<*mut usize>(
            VectorElementOfImplCorpusTypeAllocator::begin(&raw mut (*this).frame_fps),
            VectorElementOfImplCorpusTypeAllocator::end(&raw mut (*this).frame_fps),
            fp,
        );
        if eq_wrap_iter::<usize>(it, VectorElementOfImplCorpusTypeAllocator::end(&raw mut (*this).frame_fps)) {
            optional::<u32>::from_nullopt_t_u32(NULLOPT)
        } else {
            make_optional::<u32>(distance_4::<__wrap_iter<*mut usize>, *mut usize>(
                VectorElementOfImplCorpusTypeAllocator::begin(&raw mut (*this).frame_fps),
                it,
            ) as u32)
        }
    }

    pub unsafe fn get_stack_entries(this: *mut Self) -> DirectHandle<FixedArray> {
        DirectHandle::with_object(Heap::materialized_objects(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    pub unsafe fn ensure_stack_entries(this: *mut Self, length: u32) -> DirectHandle<FixedArray> {
        let array = Self::get_stack_entries(this);
        let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            array.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        if array_len >= length {
            return array;
        }
        let mut new_length: u32 = if length > 10 { length } else { 10 };
        if new_length < 2u32.wrapping_mul(array_len) {
            new_length = 2u32.wrapping_mul(array_len);
        }
        let new_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            new_length,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        for i in 0..array_len {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                new_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                <TaggedArrayBase<FixedArray, Object>>::get(
                    array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                DEFAULT_MODE,
            );
        }
        let undefined_value = ReadOnlyRoots::from_isolate(Self::isolate(this)).undefined_value().base.base;
        for i in array_len..length {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                new_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                TaggedObject::from_tagged_impl(undefined_value.base),
                DEFAULT_MODE,
            );
        }
        Heap::set_root_materialized_objects(Isolate::heap(Self::isolate(this)), new_array.deref());
        new_array
    }
}
