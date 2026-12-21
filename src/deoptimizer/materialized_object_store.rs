// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/materialized-object-store.cc, src/deoptimizer/materialized-object-store.h

use crate::lib::algorithm::find_wrap_iter;
use crate::lib::iterator::{__wrap_iter, distance, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, make_optional, optional_2};
use crate::lib::vector::vector;
use crate::src::base::logging::{check_gt, check_lt};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaterializedObjectStore {
    pub isolate: Ptr<Isolate>,
    pub frame_fps: vector<usize, allocator<usize>>,
}

impl MaterializedObjectStore {
    #[inline]
    pub unsafe fn destroy(&self) { self.frame_fps.destroy(); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { isolate, frame_fps: vector::new() } }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    pub unsafe fn get(&self, fp: usize) -> DirectHandle<FixedArray> {
        let index = self.stack_id_to_index(fp);
        if !index.has_value() {
            return DirectHandle::from_handle(Handle_2::<FixedArray>::null());
        }
        let array = self.get_stack_entries();
        check_gt!(
            *Ptr::to(&mut array.ulength()).value_move(),
            *index.deref_mut(),
            c"array->ulength().value() > *index"
        );
        DirectHandle::from_handle(cast::<FixedArray, Object, _, Handle_2<FixedArray>>(
            Handle::<Object>::with_object_object(array.get(*index.deref_mut()), self.isolate()),
        ))
    }

    pub unsafe fn set(&self, fp: usize, materialized_objects: DirectHandle<FixedArray>) {
        let mut index = self.stack_id_to_index(fp);
        if !index.has_value() {
            index = optional_2::from_value(checked_cast_u32_usize(self.frame_fps.size()));
            self.frame_fps.push_back_copy_usize_2(fp);
        }
        let array = self.ensure_stack_entries((*index.deref_mut()).wrapping_add(1));
        array.set_value(
            *index.deref_mut(),
            TaggedObject::from_tagged_impl(materialized_objects.deref().base.base),
            DEFAULT_MODE,
        );
    }

    pub unsafe fn remove(&self, fp: usize) -> bool {
        let it = find_wrap_iter(self.frame_fps.begin_mut(), self.frame_fps.end_mut(), fp);
        if eq_wrap_iter(it, self.frame_fps.end_mut()) {
            return false;
        }
        let index = distance(self.frame_fps.begin_mut(), it) as u32;
        self.frame_fps.erase_ptr(__wrap_iter::from_ptr(it));
        let array = self.isolate().heap_mut().materialized_objects();
        check_lt!(index, *Ptr::to(&mut array.ulength()).value_move(), c"index < array->ulength().value()");
        let fps_size = checked_cast_u32_usize(self.frame_fps.size());
        for i in index..fps_size {
            array.set_value(i, array.get(i + 1), DEFAULT_MODE);
        }
        array.set_value(
            fps_size,
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base,
            ),
            DEFAULT_MODE,
        );
        true
    }

    pub unsafe fn stack_id_to_index(&self, fp: usize) -> optional_2<u32> {
        let it = find_wrap_iter(self.frame_fps.begin_mut(), self.frame_fps.end_mut(), fp);
        if eq_wrap_iter(it, self.frame_fps.end_mut()) {
            optional_2::<u32>::from_nullopt_t(NULLOPT)
        } else {
            make_optional::<_, optional_2<u32>>(distance(self.frame_fps.begin_mut(), it) as u32)
        }
    }

    pub unsafe fn get_stack_entries(&self) -> DirectHandle<FixedArray> {
        <DirectHandle<FixedArray>>::with_object(self.isolate().heap_mut().materialized_objects(), self.isolate())
    }

    pub unsafe fn ensure_stack_entries(&self, length: u32) -> DirectHandle<FixedArray> {
        let array = self.get_stack_entries();
        let array_len = *Ptr::to(&mut array.ulength()).value_move();
        if array_len >= length {
            return array;
        }
        let mut new_length: u32 = if length > 10 { length } else { 10 };
        if new_length < 2u32.wrapping_mul(array_len) {
            new_length = 2u32.wrapping_mul(array_len);
        }
        let new_array = <DirectHandle<FixedArray>>::from_handle(self.isolate().factory().new_fixed_array(
            new_length,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        for i in 0..array_len {
            new_array.set_value(i, array.get(i), DEFAULT_MODE);
        }
        let undefined_value = ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base;
        for i in array_len..length {
            new_array.set_value(i, TaggedObject::from_tagged_impl(undefined_value.base), DEFAULT_MODE);
        }
        self.isolate().heap_mut().set_root_materialized_objects(new_array.deref());
        new_array
    }
}
