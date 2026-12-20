// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-collections.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSMap, DirectHandle_JSSet, DirectHandle_JSWeakCollection, DirectHandle_Object, HandleScope,
    Handle_OrderedHashMap, Handle_OrderedHashSet,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_OrderedHashMap_Object_Tagged, Cast_OrderedHashSet_Object_Tagged};
use crate::src::objects::js_collection::{JSCollection, JSWeakCollection};
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::ordered_hash_table::{OrderedHashTable_OrderedHashMap_2, OrderedHashTable_OrderedHashSet_1};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_TheHole(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TheHole(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TheHole(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base)
}

pub unsafe fn Runtime_OrderedHashSetGrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_OrderedHashSetGrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OrderedHashSetGrow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut table = RuntimeArguments::at_OrderedHashSet(&raw const args, 0);
    let method_name = RuntimeArguments::at_String_(&raw const args, 1);
    let table_candidate = OrderedHashTable_OrderedHashSet_1::EnsureCapacityForAdding_Handle(isolate, table);
    if !table_candidate.ToHandle_OrderedHashSet(&raw mut table) {
        Isolate::clear_exception(isolate);
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kOutOfMemory,
                    method_name,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(table.op_deref().base.base)
}

pub unsafe fn Runtime_SetGrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetGrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetGrow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle_JSSet::new_JSSet(RuntimeArguments::at_JSSet(&raw const args, 0));
    let mut table = Handle_OrderedHashSet::new_Tagged_OrderedHashSet(
        Cast_OrderedHashSet_Object_Tagged(
            JSCollection::table(holder.op_arrow().op_arrow().op_arrow() as *const JSCollection),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let table_candidate = OrderedHashTable_OrderedHashSet_1::EnsureCapacityForAdding_Handle(isolate, table);
    if !table_candidate.ToHandle_OrderedHashSet(&raw mut table) {
        Isolate::clear_exception(isolate);
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kCollectionGrowFailed,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Set".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    JSCollection::set_table(
        holder.op_arrow().op_arrow().op_arrow() as *mut JSCollection,
        Tagged_Object::new_TaggedImpl_1_usize(table.op_deref().base.base),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SetShrink(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetShrink(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetShrink(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle_JSSet::new_JSSet(RuntimeArguments::at_JSSet(&raw const args, 0));
    let mut table = Handle_OrderedHashSet::new_Tagged_OrderedHashSet(
        Cast_OrderedHashSet_Object_Tagged(
            JSCollection::table(holder.op_arrow().op_arrow().op_arrow() as *const JSCollection),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    table = OrderedHashTable_OrderedHashSet_1::Shrink_Handle(isolate, table);
    JSCollection::set_table(
        holder.op_arrow().op_arrow().op_arrow() as *mut JSCollection,
        Tagged_Object::new_TaggedImpl_1_usize(table.op_deref().base.base),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_OrderedHashSetShrink(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_OrderedHashSetShrink(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OrderedHashSetShrink(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut table = RuntimeArguments::at_OrderedHashSet(&raw const args, 0);
    table = OrderedHashTable_OrderedHashSet_1::Shrink_Handle(isolate, table);
    Tagged_Object::new_TaggedImpl_1_usize(table.op_deref().base.base)
}

pub unsafe fn Runtime_MapShrink(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_MapShrink(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_MapShrink(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle_JSMap::new_JSMap(RuntimeArguments::at_JSMap(&raw const args, 0));
    let mut table = Handle_OrderedHashMap::new_Tagged_OrderedHashMap(
        Cast_OrderedHashMap_Object_Tagged(
            JSCollection::table(holder.op_arrow().op_arrow().op_arrow() as *const JSCollection),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    table = OrderedHashTable_OrderedHashMap_2::Shrink_Handle(isolate, table);
    JSCollection::set_table(
        holder.op_arrow().op_arrow().op_arrow() as *mut JSCollection,
        Tagged_Object::new_TaggedImpl_1_usize(table.op_deref().base.base),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_MapGrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_MapGrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_MapGrow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle_JSMap::new_JSMap(RuntimeArguments::at_JSMap(&raw const args, 0));
    let mut table = Handle_OrderedHashMap::new_Tagged_OrderedHashMap(
        Cast_OrderedHashMap_Object_Tagged(
            JSCollection::table(holder.op_arrow().op_arrow().op_arrow() as *const JSCollection),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let table_candidate = OrderedHashTable_OrderedHashMap_2::EnsureCapacityForAdding_Handle(isolate, table);
    if !table_candidate.ToHandle_OrderedHashMap(&raw mut table) {
        Isolate::clear_exception(isolate);
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kCollectionGrowFailed,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Map".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    JSCollection::set_table(
        holder.op_arrow().op_arrow().op_arrow() as *mut JSCollection,
        Tagged_Object::new_TaggedImpl_1_usize(table.op_deref().base.base),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_OrderedHashMapGrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_OrderedHashMapGrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OrderedHashMapGrow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut table = RuntimeArguments::at_OrderedHashMap(&raw const args, 0);
    let methodName = RuntimeArguments::at_String_(&raw const args, 1);
    let table_candidate = OrderedHashTable_OrderedHashMap_2::EnsureCapacityForAdding_Handle(isolate, table);
    if !table_candidate.ToHandle_OrderedHashMap(&raw mut table) {
        Isolate::clear_exception(isolate);
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kOutOfMemory,
                    methodName,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(table.op_deref().base.base)
}

pub unsafe fn Runtime_WeakCollectionDelete(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_WeakCollectionDelete(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WeakCollectionDelete(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let weak_collection =
        DirectHandle_JSWeakCollection::new_JSWeakCollection(RuntimeArguments::at_JSWeakCollection(&raw const args, 0));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let hash = RuntimeArguments::smi_value_at(&raw const args, 2);
    let was_present = JSWeakCollection::Delete(weak_collection, key, hash);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(was_present).base.base.base,
    )
}

pub unsafe fn Runtime_WeakCollectionSet(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_WeakCollectionSet(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WeakCollectionSet(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let weak_collection =
        DirectHandle_JSWeakCollection::new_JSWeakCollection(RuntimeArguments::at_JSWeakCollection(&raw const args, 0));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let hash = RuntimeArguments::smi_value_at(&raw const args, 3);
    JSWeakCollection::Set(weak_collection, key, value, hash);
    Tagged_Object::new_TaggedImpl_1_usize(weak_collection.op_deref().base.base)
}
