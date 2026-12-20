// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-collections.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::js_collection::{JSCollection, JSMap, JSSet, JSWeakCollection};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedHashTable};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_TheHole(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_TheHole(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TheHole(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base)
}

pub unsafe fn Runtime_OrderedHashSetGrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_OrderedHashSetGrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OrderedHashSetGrow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut table = args.at::<OrderedHashSet>(0);
    let method_name = args.at::<String_>(1);
    let table_candidate =
        OrderedHashTable::<OrderedHashSet, 1>::EnsureCapacityForAdding_Handle_Handle_OrderedHashSet(isolate, table);
    if !table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut table) {
        // Replace generic RangeError exception with a more descriptive one.
        Isolate::clear_exception(isolate);
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kOutOfMemory,
                    method_name,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(table.internal_op_deref_const_a21ff().base.base)
}

pub unsafe fn Runtime_SetGrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetGrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetGrow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSSet>::internal_new_T_674_f08ef(args.at::<JSSet>(0));
    let mut table = Handle::<OrderedHashSet>::internal_new_T_Isolate_ptr_8d6f3(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<OrderedHashSet>(
            JSCollection::table(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSCollection),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let table_candidate =
        OrderedHashTable::<OrderedHashSet, 1>::EnsureCapacityForAdding_Handle_Handle_OrderedHashSet(isolate, table);
    if !table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut table) {
        // Replace generic RangeError exception with a more descriptive one.
        Isolate::clear_exception(isolate);
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kCollectionGrowFailed,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Set".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    JSCollection::set_table(
        holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSCollection,
        Tagged_Object::new_TaggedImpl_1_usize(table.internal_op_deref_const_a21ff().base.base),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SetShrink(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetShrink(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetShrink(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSSet>::internal_new_T_674_f08ef(args.at::<JSSet>(0));
    let mut table = Handle::<OrderedHashSet>::internal_new_T_Isolate_ptr_8d6f3(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<OrderedHashSet>(
            JSCollection::table(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSCollection),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    table = OrderedHashTable::<OrderedHashSet, 1>::Shrink_Handle_Handle_OrderedHashSet(isolate, table);
    JSCollection::set_table(
        holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSCollection,
        Tagged_Object::new_TaggedImpl_1_usize(table.internal_op_deref_const_a21ff().base.base),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_OrderedHashSetShrink(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_OrderedHashSetShrink(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OrderedHashSetShrink(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut table = args.at::<OrderedHashSet>(0);
    table = OrderedHashTable::<OrderedHashSet, 1>::Shrink_Handle_Handle_OrderedHashSet(isolate, table);
    Tagged_Object::new_TaggedImpl_1_usize(table.internal_op_deref_const_a21ff().base.base)
}

pub unsafe fn Runtime_MapShrink(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_MapShrink(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_MapShrink(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSMap>::internal_new_T_674_f08ef(args.at::<JSMap>(0));
    let mut table = Handle::<OrderedHashMap>::internal_new_T_Isolate_ptr_8d6f3(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<OrderedHashMap>(
            JSCollection::table(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSCollection),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    table = OrderedHashTable::<OrderedHashMap, 2>::Shrink_Handle(isolate, table);
    JSCollection::set_table(
        holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSCollection,
        Tagged_Object::new_TaggedImpl_1_usize(table.internal_op_deref_const_a21ff().base.base),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_MapGrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_MapGrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_MapGrow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSMap>::internal_new_T_674_f08ef(args.at::<JSMap>(0));
    let mut table = Handle::<OrderedHashMap>::internal_new_T_Isolate_ptr_8d6f3(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<OrderedHashMap>(
            JSCollection::table(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSCollection),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let table_candidate = OrderedHashTable::<OrderedHashMap, 2>::EnsureCapacityForAdding_Handle(isolate, table);
    if !table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut table) {
        // Replace generic RangeError exception with a more descriptive one.
        Isolate::clear_exception(isolate);
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kCollectionGrowFailed,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Map".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    JSCollection::set_table(
        holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSCollection,
        Tagged_Object::new_TaggedImpl_1_usize(table.internal_op_deref_const_a21ff().base.base),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_OrderedHashMapGrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_OrderedHashMapGrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OrderedHashMapGrow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut table = args.at::<OrderedHashMap>(0);
    let methodName = args.at::<String_>(1);
    let table_candidate = OrderedHashTable::<OrderedHashMap, 2>::EnsureCapacityForAdding_Handle(isolate, table);
    if !table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut table) {
        // Replace generic RangeError exception with a more descriptive one.
        Isolate::clear_exception(isolate);
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kOutOfMemory,
                    methodName,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(table.internal_op_deref_const_a21ff().base.base)
}

pub unsafe fn Runtime_WeakCollectionDelete(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WeakCollectionDelete(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WeakCollectionDelete(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let weak_collection = DirectHandle::<JSWeakCollection>::internal_new_T_674_f08ef(args.at::<JSWeakCollection>(0));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let hash = args.smi_value_at(2);
    let was_present = JSWeakCollection::Delete(weak_collection, key, hash);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(was_present).base.base.base,
    )
}

pub unsafe fn Runtime_WeakCollectionSet(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_WeakCollectionSet(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_WeakCollectionSet(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let weak_collection = DirectHandle::<JSWeakCollection>::internal_new_T_674_f08ef(args.at::<JSWeakCollection>(0));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let hash = args.smi_value_at(3);
    JSWeakCollection::Set(weak_collection, key, value, hash);
    Tagged_Object::new_TaggedImpl_1_usize(weak_collection.internal_op_deref_const_6bcd5().base.base)
}
