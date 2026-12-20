// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-proxy.cc

use crate::include::v8_maybe::Maybe;
use crate::src::common::globals::StoreOrigin;
use crate::src::copies::include::v8_maybe::nothing_should_throw;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, maybe_return, return_result_or_failure_2};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::number_to_int64;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_js_proxy;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_proxy::{AccessKind, JSProxy};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_is_js_proxy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_js_proxy_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_js_proxy_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let obj = args.index(0);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(is_js_proxy(obj)).base.base.base)
}

pub unsafe fn runtime_js_proxy_get_handler(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_proxy_get_handler_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_proxy_get_handler_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let proxy = cast::<JSProxy, Object, _, Tagged<JSProxy>>(args.index(0));
    TaggedObject::from_tagged_impl(JSProxy::handler(proxy.arrow()).base.base)
}

pub unsafe fn runtime_js_proxy_get_target(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_proxy_get_target_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_proxy_get_target_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let proxy = cast::<JSProxy, Object, _, Tagged<JSProxy>>(args.index(0));
    TaggedObject::from_tagged_impl(JSProxy::target(proxy.arrow()).base.base)
}

pub unsafe fn runtime_get_property_with_receiver(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_property_with_receiver_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_property_with_receiver_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let holder = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let key = args.at::<Object>(1);
    let receiver = DirectHandle::from_handle(args.at::<JSAny>(2));
    let mut success = false;
    rt::local!(
        PropertyKey,
        lookup_key = PropertyKey::construct_with_success::<
            Handle<Object>,
            MaybeHandle<Name>,
            Handle<Name>,
            MaybeHandle<Object>,
            Handle<JSReceiver>,
            MaybeHandle<String>,
            Handle<String>,
        >(isolate, key, &raw mut success)
    );
    if !success {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::local!(
        it = LookupIterator::construct_with_key_and_lookup_start_object(
            isolate,
            receiver,
            *lookup_key,
            DirectHandle::<JSAny>::from_direct_handle_js_receiver(holder),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    return_result_or_failure_2!(isolate, Object::get_property(it, false));
}

pub unsafe fn runtime_set_property_with_receiver(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_property_with_receiver_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_property_with_receiver_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let holder = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let key = args.at::<Object>(1);
    let value = DirectHandle::from_handle(args.at::<Object>(2));
    let receiver = DirectHandle::from_handle(args.at::<JSAny>(3));
    let mut success = false;
    rt::local!(
        PropertyKey,
        lookup_key = PropertyKey::construct_with_success::<
            Handle<Object>,
            MaybeHandle<Name>,
            Handle<Name>,
            MaybeHandle<Object>,
            Handle<JSReceiver>,
            MaybeHandle<String>,
            Handle<String>,
        >(isolate, key, &raw mut success)
    );
    if !success {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::local!(
        it = LookupIterator::construct_with_key_and_lookup_start_object(
            isolate,
            receiver,
            *lookup_key,
            DirectHandle::<JSAny>::from_direct_handle_js_receiver(holder),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    let result = Object::set_super_property(it, value, StoreOrigin::MaybeKeyed, nothing_should_throw());
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::from_just(&raw const result),
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_check_proxy_get_set_trap_result(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_check_proxy_get_set_trap_result_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_check_proxy_get_set_trap_result_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let name = DirectHandle::from_handle(args.at::<Name>(0));
    let target = DirectHandle::from_handle(args.at::<JSReceiver>(1));
    let trap_result = DirectHandle::from_handle(args.at::<Object>(2));
    let access_kind = number_to_int64(args.index(3));
    let mut result = DirectHandle::<JSAny>::new();
    if !JSProxy::check_get_set_trap_result(isolate, name, target, trap_result, AccessKind::from_raw(access_kind as u32))
        .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    return result.deref_2().base;
}

pub unsafe fn runtime_check_proxy_has_trap_result(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_check_proxy_has_trap_result_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_check_proxy_has_trap_result_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let name = DirectHandle::from_handle(args.at::<Name>(0));
    let target = DirectHandle::from_handle(args.at::<JSReceiver>(1));
    let result = JSProxy::check_has_trap(isolate, name, target);
    if !result.is_just() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::from_just(&raw const result)).base.base.base,
    )
}

pub unsafe fn runtime_check_proxy_delete_trap_result(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_check_proxy_delete_trap_result_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_check_proxy_delete_trap_result_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let name = DirectHandle::from_handle(args.at::<Name>(0));
    let target = DirectHandle::from_handle(args.at::<JSReceiver>(1));
    let result = JSProxy::check_delete_trap(isolate, name, target);
    if !result.is_just() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::from_just(&raw const result)).base.base.base,
    )
}
