// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-proxy.cc

use crate::include::v8_maybe::nothing;
use crate::src::common::globals::{ShouldThrow, StoreOrigin};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, maybe_return, return_result_or_failure_5};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::numbers::conversions::number_to_int64;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_js_proxy;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_proxy::{AccessKind, JSProxy};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_is_js_proxy(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_js_proxy_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_js_proxy_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let obj = args.index(0);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(is_js_proxy(obj)).base.base.base)
}

pub unsafe fn runtime_js_proxy_get_handler(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_proxy_get_handler_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_proxy_get_handler_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let proxy = cast::<JSProxy, Object, _, Tagged<JSProxy>>(args.index(0));
    TaggedObject::from_tagged_impl(proxy.handler().base.base)
}

pub unsafe fn runtime_js_proxy_get_target(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_proxy_get_target_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_proxy_get_target_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let proxy = cast::<JSProxy, Object, _, Tagged<JSProxy>>(args.index(0));
    TaggedObject::from_tagged_impl(proxy.target().base.base)
}

pub unsafe fn runtime_get_property_with_receiver(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_property_with_receiver_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_property_with_receiver_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let holder = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let key = args.at::<Object, Handle<Object>>(1);
    let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(2));
    let mut success = false;
    rt::local!(lookup_key = PropertyKey::construct_with_success_handle(isolate, key, success.p()));
    if !success {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::local!(
        it = LookupIterator::construct_with_key_and_lookup_start_object(
            isolate,
            receiver,
            *lookup_key,
            DirectHandle::from_direct_handle_js_receiver(holder),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    return_result_or_failure_5!(isolate, Object::get_property(it, false));
}

pub unsafe fn runtime_set_property_with_receiver(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_property_with_receiver_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_property_with_receiver_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let holder = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let key = args.at::<Object, Handle<Object>>(1);
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(3));
    let mut success = false;
    rt::local!(lookup_key = PropertyKey::construct_with_success_handle(isolate, key, success.p()));
    if !success {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::local!(
        it = LookupIterator::construct_with_key_and_lookup_start_object(
            isolate,
            receiver,
            *lookup_key,
            DirectHandle::from_direct_handle_js_receiver(holder),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    let result = Object::set_super_property(it, value, StoreOrigin::MaybeKeyed, nothing::<ShouldThrow>());
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(isolate.factory().to_boolean(result.from_just()).deref().base.base)
}

pub unsafe fn runtime_check_proxy_get_set_trap_result(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_check_proxy_get_set_trap_result_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_check_proxy_get_set_trap_result_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(0));
    let target = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(1));
    let trap_result = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let access_kind = number_to_int64(args.index(3));
    let mut result = DirectHandle::<JSAny, Handle<JSAny>>::new();
    if !JSProxy::check_get_set_trap_result(isolate, name, target, trap_result, AccessKind::from_raw(access_kind as u32))
        .to_direct_handle_ptr(result.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return result.deref().base;
}

pub unsafe fn runtime_check_proxy_has_trap_result(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_check_proxy_has_trap_result_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_check_proxy_has_trap_result_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(0));
    let target = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(1));
    let result = JSProxy::check_has_trap(isolate, name, target);
    if !result.is_just() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}

pub unsafe fn runtime_check_proxy_delete_trap_result(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_check_proxy_delete_trap_result_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_check_proxy_delete_trap_result_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(0));
    let target = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(1));
    let result = JSProxy::check_delete_trap(isolate, name, target);
    if !result.is_just() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}
