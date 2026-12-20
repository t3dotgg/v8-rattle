// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-operators.cc

use crate::include::v8_maybe::Maybe_bool;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Object, HandleScope};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_Add(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_Add(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Add(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = RuntimeArguments::at_Object(&raw const args, 0);
    let rhs = RuntimeArguments::at_Object(&raw const args, 1);
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Object::Add(isolate, lhs, rhs).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_Equal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_Equal(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Equal(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let y = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let result = Object::Equals(isolate, x, y);
    if result.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_NotEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NotEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NotEqual(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let y = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let result = Object::Equals(isolate, x, y);
    if result.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(!Maybe_bool::FromJust_const(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_StrictEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StrictEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StrictEqual(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let x = RuntimeArguments::op_index(&raw const args, 0);
    let y = RuntimeArguments::op_index(&raw const args, 1);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Object::StrictEquals(x, y)).base.base.base,
    )
}

pub unsafe fn Runtime_StrictNotEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StrictNotEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StrictNotEqual(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let x = RuntimeArguments::op_index(&raw const args, 0);
    let y = RuntimeArguments::op_index(&raw const args, 1);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(!Object::StrictEquals(x, y)).base.base.base,
    )
}

pub unsafe fn Runtime_ReferenceEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ReferenceEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ReferenceEqual(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let x = RuntimeArguments::op_index(&raw const args, 0);
    let y = RuntimeArguments::op_index(&raw const args, 1);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(x.base.op_eq_1_usize(y.base)).base.base.base,
    )
}

pub unsafe fn Runtime_LessThan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LessThan(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LessThan(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let y = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let result = Object::LessThan(isolate, x, y);
    if result.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_GreaterThan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GreaterThan(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GreaterThan(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let y = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let result = Object::GreaterThan(isolate, x, y);
    if result.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_LessThanOrEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LessThanOrEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LessThanOrEqual(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let y = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let result = Object::LessThanOrEqual(isolate, x, y);
    if result.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_GreaterThanOrEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GreaterThanOrEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GreaterThanOrEqual(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let y = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let result = Object::GreaterThanOrEqual(isolate, x, y);
    if result.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const result))
            .base
            .base
            .base,
    )
}
