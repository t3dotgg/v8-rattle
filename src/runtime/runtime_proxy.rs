// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-proxy.cc

use crate::include::v8_maybe::{Maybe, v8_Nothing_135_f3b17};
use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::store_origin;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::NumberToInt64;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::heap_object::IsJSProxy;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_proxy::{JSProxy, JSProxy_AccessKind};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_IsJSProxy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsJSProxy(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsJSProxy(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let obj = args.op_index(0);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(IsJSProxy(obj)).base.base.base,
    )
}

pub unsafe fn Runtime_JSProxyGetHandler(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_JSProxyGetHandler(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSProxyGetHandler(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let proxy = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSProxy>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(JSProxy::handler(proxy.op_arrow()).base.base)
}

pub unsafe fn Runtime_JSProxyGetTarget(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_JSProxyGetTarget(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSProxyGetTarget(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let proxy = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSProxy>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(JSProxy::target(proxy.op_arrow()).base.base)
}

pub unsafe fn Runtime_GetPropertyWithReceiver(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetPropertyWithReceiver(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetPropertyWithReceiver(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let key = args.at::<Object>(1);
    let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(2));
    let mut success = false;
    rt::local!(lookup_key, PropertyKey);
    PropertyKey::ctor_Object_Handle(lookup_key, isolate, key, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        it,
        isolate,
        receiver,
        *lookup_key,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(holder),
        LookupIterator::DEFAULT,
    );
    let mut result__ = Handle::<Object>::new();
    let isolate__ = isolate;
    if !Object::GetProperty(it, false).internal_To_T_const_80_722a3(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.internal_op_deref_const_2e33d()
}

pub unsafe fn Runtime_SetPropertyWithReceiver(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetPropertyWithReceiver(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetPropertyWithReceiver(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let key = args.at::<Object>(1);
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(3));
    let mut success = false;
    rt::local!(lookup_key, PropertyKey);
    PropertyKey::ctor_Object_Handle(lookup_key, isolate, key, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        it,
        isolate,
        receiver,
        *lookup_key,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(holder),
        LookupIterator::DEFAULT,
    );
    let result = Object::SetSuperProperty(it, value, store_origin::kMaybeKeyed, v8_Nothing_135_f3b17());
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result),
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_CheckProxyGetSetTrapResult(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CheckProxyGetSetTrapResult(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CheckProxyGetSetTrapResult(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(0));
    let target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(1));
    let trap_result = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let access_kind = NumberToInt64(args.op_index(3));
    let mut result__ = DirectHandle::<JSAny>::new();
    let isolate__ = isolate;
    if !JSProxy::CheckGetSetTrapResult(isolate, name, target, trap_result, access_kind as JSProxy_AccessKind)
        .internal_To_T_const_289_0bbc7(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.internal_op_deref_const_8c205().base
}

pub unsafe fn Runtime_CheckProxyHasTrapResult(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CheckProxyHasTrapResult(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CheckProxyHasTrapResult(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(0));
    let target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(1));
    let result = JSProxy::CheckHasTrap(isolate, name, target);
    if !result.v8_IsJust_const_90e4f() {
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

pub unsafe fn Runtime_CheckProxyDeleteTrapResult(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CheckProxyDeleteTrapResult(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CheckProxyDeleteTrapResult(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(0));
    let target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(1));
    let result = JSProxy::CheckDeleteTrap(isolate, name, target);
    if !result.v8_IsJust_const_90e4f() {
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
