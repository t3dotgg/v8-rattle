// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-operators.cc

use crate::include::v8_maybe::Maybe;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_Add(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_Add(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Add(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = args.at::<Object>(0);
    let rhs = args.at::<Object>(1);
    let mut result__ = DirectHandle::<Object>::new();
    let isolate__ = isolate;
    if !Object::Add(isolate, lhs, rhs).internal_To_T_const_289_0bbc7(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_Equal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_Equal(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Equal(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let y = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let result = Object::Equals(isolate, x, y);
    if result.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_NotEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NotEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NotEqual(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let y = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let result = Object::Equals(isolate, x, y);
    if result.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(!Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_StrictEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StrictEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StrictEqual(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let x = args.op_index(0);
    let y = args.op_index(1);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Object::StrictEquals(x, y)).base.base.base,
    )
}

pub unsafe fn Runtime_StrictNotEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StrictNotEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StrictNotEqual(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let x = args.op_index(0);
    let y = args.op_index(1);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(!Object::StrictEquals(x, y)).base.base.base,
    )
}

pub unsafe fn Runtime_ReferenceEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ReferenceEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ReferenceEqual(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let x = args.op_index(0);
    let y = args.op_index(1);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(x.base.op_eq::<1>(y.base)).base.base.base,
    )
}

pub unsafe fn Runtime_LessThan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LessThan(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LessThan(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let y = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let result = Object::LessThan(isolate, x, y);
    if result.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_GreaterThan(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GreaterThan(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GreaterThan(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let y = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let result = Object::GreaterThan(isolate, x, y);
    if result.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_LessThanOrEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LessThanOrEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LessThanOrEqual(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let y = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let result = Object::LessThanOrEqual(isolate, x, y);
    if result.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_GreaterThanOrEqual(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GreaterThanOrEqual(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GreaterThanOrEqual(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let y = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let result = Object::GreaterThanOrEqual(isolate, x, y);
    if result.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}
