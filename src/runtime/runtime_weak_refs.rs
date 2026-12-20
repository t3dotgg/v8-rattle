// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-weak-refs.cc

use crate::src::common::globals::ArgumentsType;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::heap::Heap;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn runtime_js_finalization_registry_register_weak_cell_with_unregister_token(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_js_finalization_registry_register_weak_cell_with_unregister_token_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_finalization_registry_register_weak_cell_with_unregister_token_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let finalization_registry =
        DirectHandle::<JSFinalizationRegistry>::from_handle(args.at::<JSFinalizationRegistry>(0));
    let weak_cell = DirectHandle::<WeakCell>::from_handle(args.at::<WeakCell>(1));
    JSFinalizationRegistry::register_weak_cell_with_unregister_token(finalization_registry, weak_cell, isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_js_weak_ref_add_to_kept_objects(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_js_weak_ref_add_to_kept_objects_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_weak_ref_add_to_kept_objects_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<HeapObject>::from_handle(args.at::<HeapObject>(0));
    Heap::keep_during_job(Isolate::heap(isolate), object);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}
