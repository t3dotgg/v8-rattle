// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-collections.cc

use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, throw_new_error_return_failure};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::js_collection::{JSCollection, JSMap, JSSet, JSWeakCollection};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedHashTable};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_the_hole(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_the_hole_impl(args, isolate).base.ptr()
}

#[inline(always)]
// DCHECK_EQ(0, args.length());
pub unsafe fn runtime_the_hole_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base)
}

pub unsafe fn runtime_ordered_hash_set_grow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_ordered_hash_set_grow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_ordered_hash_set_grow_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let mut table = args.at::<OrderedHashSet>(0);
    let method_name = args.at::<String>(1);
    let table_candidate = OrderedHashTable::<OrderedHashSet, 1>::ensure_capacity_for_adding(isolate, table);
    if !table_candidate.to_handle(&raw mut table) {
        // Replace generic range_error exception with a more descriptive one.
        rt::dcheck!(Isolate::has_exception(isolate));
        Isolate::clear_exception(isolate);
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_args_string_handle(MessageTemplate::OutOfMemory, method_name)
        );
    }
    TaggedObject::from_tagged_impl(table.deref().base.base)
}

pub unsafe fn runtime_set_grow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_grow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_grow_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let holder = DirectHandle::from_handle(args.at::<JSSet>(0));
    let mut table = Handle::with_object(
        cast::<OrderedHashSet, Object, _, Tagged<OrderedHashSet>>(JSCollection::table(
            holder.arrow().arrow().arrow() as *const JSCollection
        )),
        isolate,
    );
    let table_candidate = OrderedHashTable::<OrderedHashSet, 1>::ensure_capacity_for_adding(isolate, table);
    if !table_candidate.to_handle(&raw mut table) {
        // Replace generic range_error exception with a more descriptive one.
        rt::dcheck!(Isolate::has_exception(isolate));
        Isolate::clear_exception(isolate);
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::CollectionGrowFailed,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Set".as_ptr(),
                    AllocationType::Young
                )
            )
        );
    }
    JSCollection::set_table(
        holder.arrow().arrow().arrow() as *mut JSCollection,
        TaggedObject::from_tagged_impl(table.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_shrink(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_shrink_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_shrink_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let holder = DirectHandle::from_handle(args.at::<JSSet>(0));
    let mut table = Handle::with_object(
        cast::<OrderedHashSet, Object, _, Tagged<OrderedHashSet>>(JSCollection::table(
            holder.arrow().arrow().arrow() as *const JSCollection
        )),
        isolate,
    );
    table = OrderedHashTable::<OrderedHashSet, 1>::shrink(isolate, table);
    JSCollection::set_table(
        holder.arrow().arrow().arrow() as *mut JSCollection,
        TaggedObject::from_tagged_impl(table.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_ordered_hash_set_shrink(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_ordered_hash_set_shrink_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_ordered_hash_set_shrink_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let mut table = args.at::<OrderedHashSet>(0);
    table = OrderedHashTable::<OrderedHashSet, 1>::shrink(isolate, table);
    TaggedObject::from_tagged_impl(table.deref().base.base)
}

pub unsafe fn runtime_map_shrink(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_map_shrink_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_map_shrink_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let holder = DirectHandle::from_handle(args.at::<JSMap>(0));
    let mut table = Handle::with_object(
        cast::<OrderedHashMap, Object, _, Tagged<OrderedHashMap>>(JSCollection::table(
            holder.arrow().arrow().arrow() as *const JSCollection
        )),
        isolate,
    );
    table = OrderedHashTable::<OrderedHashMap, 2>::shrink(isolate, table);
    JSCollection::set_table(
        holder.arrow().arrow().arrow() as *mut JSCollection,
        TaggedObject::from_tagged_impl(table.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_map_grow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_map_grow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_map_grow_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let holder = DirectHandle::from_handle(args.at::<JSMap>(0));
    let mut table = Handle::with_object(
        cast::<OrderedHashMap, Object, _, Tagged<OrderedHashMap>>(JSCollection::table(
            holder.arrow().arrow().arrow() as *const JSCollection
        )),
        isolate,
    );
    let table_candidate = OrderedHashTable::<OrderedHashMap, 2>::ensure_capacity_for_adding(isolate, table);
    if !table_candidate.to_handle(&raw mut table) {
        // Replace generic range_error exception with a more descriptive one.
        rt::dcheck!(Isolate::has_exception(isolate));
        Isolate::clear_exception(isolate);
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::CollectionGrowFailed,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Map".as_ptr(),
                    AllocationType::Young
                )
            )
        );
    }
    JSCollection::set_table(
        holder.arrow().arrow().arrow() as *mut JSCollection,
        TaggedObject::from_tagged_impl(table.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_ordered_hash_map_grow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_ordered_hash_map_grow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_ordered_hash_map_grow_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let mut table = args.at::<OrderedHashMap>(0);
    let method_name = args.at::<String>(1);
    let table_candidate = OrderedHashTable::<OrderedHashMap, 2>::ensure_capacity_for_adding(isolate, table);
    if !table_candidate.to_handle(&raw mut table) {
        // Replace generic range_error exception with a more descriptive one.
        rt::dcheck!(Isolate::has_exception(isolate));
        Isolate::clear_exception(isolate);
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_args_string_handle(MessageTemplate::OutOfMemory, method_name)
        );
    }
    TaggedObject::from_tagged_impl(table.deref().base.base)
}

pub unsafe fn runtime_weak_collection_delete(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_weak_collection_delete_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_weak_collection_delete_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let weak_collection = DirectHandle::from_handle(args.at::<JSWeakCollection>(0));
    let key = DirectHandle::from_handle(args.at::<Object>(1));
    let hash = args.smi_value_at(2);
    let was_present = JSWeakCollection::delete(weak_collection, key, hash);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(was_present).base.base.base)
}

pub unsafe fn runtime_weak_collection_set(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_weak_collection_set_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_weak_collection_set_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let weak_collection = DirectHandle::from_handle(args.at::<JSWeakCollection>(0));
    let key = DirectHandle::from_handle(args.at::<Object>(1));
    let value = DirectHandle::from_handle(args.at::<Object>(2));
    let hash = args.smi_value_at(3);
    JSWeakCollection::set(weak_collection, key, value, hash);
    TaggedObject::from_tagged_impl(weak_collection.deref().base.base)
}
