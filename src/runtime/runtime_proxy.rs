// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-proxy.cc

use crate::include::v8_maybe::{Maybe_bool, Nothing_ShouldThrow};
use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::store_origin;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_JSAny, DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Object, HandleScope, Handle_Object,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::numbers::conversions::NumberToInt64;
use crate::src::objects::casting::Cast_JSProxy_Object_Tagged;
use crate::src::objects::heap_object::IsJSProxy;
use crate::src::objects::js_proxy::{JSProxy, JSProxy_AccessKind};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_IsJSProxy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsJSProxy(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsJSProxy(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let obj = RuntimeArguments::op_index(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(IsJSProxy(obj)).base.base.base,
    )
}

pub unsafe fn Runtime_JSProxyGetHandler(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_JSProxyGetHandler(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSProxyGetHandler(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let proxy =
        Cast_JSProxy_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(JSProxy::handler(proxy.op_arrow()).base.base)
}

pub unsafe fn Runtime_JSProxyGetTarget(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_JSProxyGetTarget(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSProxyGetTarget(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let proxy =
        Cast_JSProxy_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(JSProxy::target(proxy.op_arrow()).base.base)
}

pub unsafe fn Runtime_GetPropertyWithReceiver(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetPropertyWithReceiver(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetPropertyWithReceiver(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let key = RuntimeArguments::at_Object(&raw const args, 1);
    let receiver = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 2));
    let mut success: bool = false;
    let mut lookup_key = rt::room!(PropertyKey);
    PropertyKey::ctor_Object_Handle_bool_ptr(&raw mut lookup_key, isolate, key, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        &raw mut it,
        isolate,
        receiver,
        lookup_key,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(holder),
        LookupIterator::DEFAULT,
    );
    let mut result__ = Handle_Object::new();
    let isolate__ = isolate;
    if !Object::GetProperty(&raw mut it, false).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_SetPropertyWithReceiver(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetPropertyWithReceiver(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetPropertyWithReceiver(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let key = RuntimeArguments::at_Object(&raw const args, 1);
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let receiver = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 3));
    let mut success: bool = false;
    let mut lookup_key = rt::room!(PropertyKey);
    PropertyKey::ctor_Object_Handle_bool_ptr(&raw mut lookup_key, isolate, key, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        &raw mut it,
        isolate,
        receiver,
        lookup_key,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(holder),
        LookupIterator::DEFAULT,
    );
    let result = Object::SetSuperProperty(&raw mut it, value, store_origin::kMaybeKeyed, Nothing_ShouldThrow());
    if result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Maybe_bool::FromJust_const(&raw const result),
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_CheckProxyGetSetTrapResult(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CheckProxyGetSetTrapResult(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CheckProxyGetSetTrapResult(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 0));
    let target = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 1));
    let trap_result = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let access_kind = NumberToInt64(RuntimeArguments::op_index(&raw const args, 3));
    let mut result__ = DirectHandle_JSAny::new();
    let isolate__ = isolate;
    if !JSProxy::CheckGetSetTrapResult(isolate, name, target, trap_result, access_kind as JSProxy_AccessKind)
        .To_JSAny(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref().base
}

pub unsafe fn Runtime_CheckProxyHasTrapResult(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CheckProxyHasTrapResult(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CheckProxyHasTrapResult(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 0));
    let target = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 1));
    let result = JSProxy::CheckHasTrap(isolate, name, target);
    if !result.IsJust() {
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

pub unsafe fn Runtime_CheckProxyDeleteTrapResult(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CheckProxyDeleteTrapResult(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CheckProxyDeleteTrapResult(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 0));
    let target = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 1));
    let result = JSProxy::CheckDeleteTrap(isolate, name, target);
    if !result.IsJust() {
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
