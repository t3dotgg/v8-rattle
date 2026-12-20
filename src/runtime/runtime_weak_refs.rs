// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-weak-refs.cc

use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::heap::Heap;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_JSFinalizationRegistryRegisterWeakCellWithUnregisterToken(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_JSFinalizationRegistryRegisterWeakCellWithUnregisterToken(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSFinalizationRegistryRegisterWeakCellWithUnregisterToken(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let finalization_registry =
        DirectHandle::<JSFinalizationRegistry>::internal_new_T_674_f08ef(args.at::<JSFinalizationRegistry>(0));
    let weak_cell = DirectHandle::<WeakCell>::internal_new_T_674_f08ef(args.at::<WeakCell>(1));
    JSFinalizationRegistry::RegisterWeakCellWithUnregisterToken(finalization_registry, weak_cell, isolate);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_JSWeakRefAddToKeptObjects(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_JSWeakRefAddToKeptObjects(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSWeakRefAddToKeptObjects(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(args.at::<HeapObject>(0));
    Heap::KeepDuringJob(Isolate::heap(isolate), object);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}
