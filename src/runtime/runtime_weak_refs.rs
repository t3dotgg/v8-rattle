// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-weak-refs.cc

use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object, src::objects::objects::Object};

pub unsafe fn runtime_js_finalization_registry_register_weak_cell_with_unregister_token(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_finalization_registry_register_weak_cell_with_unregister_token_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_finalization_registry_register_weak_cell_with_unregister_token_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let finalization_registry = <DirectHandle<JSFinalizationRegistry>>::from_handle(
        args.at::<JSFinalizationRegistry, Handle_2<JSFinalizationRegistry>>(0),
    );
    let weak_cell = <DirectHandle<WeakCell>>::from_handle(args.at::<WeakCell, Handle_2<WeakCell>>(1));
    JSFinalizationRegistry::register_weak_cell_with_unregister_token(finalization_registry, weak_cell, isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_js_weak_ref_add_to_kept_objects(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_weak_ref_add_to_kept_objects_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_weak_ref_add_to_kept_objects_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = <DirectHandle<HeapObject>>::from_handle(args.at::<HeapObject, Handle_2<HeapObject>>(0));
    rt::dcheck!(Object::can_be_held_weakly(TaggedObject::from_tagged_impl(object.deref_heap_object().base)));
    isolate.heap_mut().keep_during_job(object);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}
