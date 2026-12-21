// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api-arguments-inl.h, src/api/api-arguments.cc, src/api/api-arguments.h
// What libv8.so has in another form than src/api/api_arguments.rs, or alone.

use super::*;

impl FunctionCallbackArguments {
    /// Performs [[Call]] of [[Construct]] operation for a given function
    /// and new_target.
    /// Exception is supposed to be checked by the caller.
    /// It explicitly returns raw value in order to enforce the caller to create
    /// a handle if necessary.
    #[inline]
    pub unsafe fn call_or_construct(
        &self,
        isolate: Ptr<Isolate>,
        function: Tagged<FunctionTemplateInfo>,
        is_construct: bool,
    ) -> TaggedUnion<JSAny, TaggedObject> {
        let f: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(
                function.callback(IsolateForSandbox::from_isolate(isolate)),
            );
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_callback(handle(function, isolate))
        {
            return TaggedUnion::new();
        }
        // v8::FunctionCallbackInfo structure might start at different positions in
        // values array depending on whether it's a construct call or not.
        let info = self.slot_at(0).location().cast::<FunctionCallbackInfo<Value>>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                if is_construct { ExceptionContext::Constructor } else { ExceptionContext::Operation },
                info.cast()
            )
        );
        rt::known(f)(info.raw());
        let result = self.slot_at(FunctionCallbackInfo::<Value>::RETURN_VALUE_INDEX as u32).deref();
        cast::<JSAny, Object, _, _>(result)
    }
}

impl PropertyCallbackArguments {
    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    /// TODO(ishell): return std::optional<PropertyAttributes>.
    #[inline]
    pub unsafe fn call_named_query(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> DirectHandle<Object, Handle<Object>> {
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(Smi::from_int(NONE as i32).base));
        let f: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Integer>) -> u32> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Integer>) -> u32>>(
                interceptor.named_query(IsolateForSandbox::from_isolate(isolate)),
            );
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Integer>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedQuery,
                callback_info.cast()
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info.raw()));
        if matches!(intercepted, Intercepted::No) {
            return DirectHandle::new();
        }
        DirectHandle::from_handle(self.get_return_value::<Object, Handle<Object>>())
    }

    #[inline]
    pub unsafe fn call_named_getter(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> DirectHandle<JSAny, Handle<JSAny>> {
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>) -> u32> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>) -> u32>>(
                interceptor.named_getter(IsolateForSandbox::from_isolate(isolate)),
            );
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Value>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedGetter,
                callback_info.cast()
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info.raw()));
        if matches!(intercepted, Intercepted::No) {
            return DirectHandle::new();
        }
        DirectHandle::from_handle(self.get_return_value::<JSAny, Handle<JSAny>>())
    }

    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn call_named_descriptor(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> Handle<JSAny> {
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>) -> u32> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>) -> u32>>(
                interceptor.named_descriptor(IsolateForSandbox::from_isolate(isolate)),
            );
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return Handle::new();
        }
        let callback_info = self.get_property_callback_info::<Value>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedDescriptor,
                callback_info.cast()
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info.raw()));
        if matches!(intercepted, Intercepted::No) {
            return Handle::new();
        }
        self.get_return_value::<JSAny, Handle<JSAny>>()
    }

    /// Calls Setter/Definer/Deleter callback and returns whether the request
    /// was intercepted.
    /// Pending exception handling and interpretation of the result should be
    /// done by the caller using get_boolean_return_value(..).
    #[inline]
    pub unsafe fn call_named_setter(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> Intercepted {
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32> =
            rt::c_fn_from_address::<
                Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32>,
            >(interceptor.named_setter(IsolateForSandbox::from_isolate(isolate)));
        let has_side_effects = <DirectHandle<InterceptorInfo>>::new();
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedSetter,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(
            rt::same_bytes(Utils::to_local_name(name)),
            rt::same_bytes(Utils::to_local_object(value)),
            callback_info.raw(),
        ));
        intercepted
    }

    #[inline]
    pub unsafe fn call_named_definer(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
        desc: Ptr<PropertyDescriptor>,
    ) -> Intercepted {
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<
            unsafe extern "C" fn(
                u64,
                *const PropertyDescriptor,
                *const PropertyCallbackInfo<v8_primitive::Boolean>,
            ) -> u32,
        > = rt::c_fn_from_address::<
            Option<
                unsafe extern "C" fn(
                    u64,
                    *const PropertyDescriptor,
                    *const PropertyCallbackInfo<v8_primitive::Boolean>,
                ) -> u32,
            >,
        >(interceptor.named_definer(IsolateForSandbox::from_isolate(isolate)));
        let has_side_effects = <DirectHandle<InterceptorInfo>>::new();
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedDefiner,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(
            rt::same_bytes(Utils::to_local_name(name)),
            desc.raw(),
            callback_info.raw(),
        ));
        intercepted
    }

    #[inline]
    pub unsafe fn call_named_deleter(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> Intercepted {
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32> =
            rt::c_fn_from_address::<
                Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32>,
            >(interceptor.named_deleter(IsolateForSandbox::from_isolate(isolate)));
        let has_side_effects = <DirectHandle<InterceptorInfo>>::new();
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedDeleter,
                callback_info.cast()
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info.raw()));
        intercepted
    }

    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    /// TODO(ishell): return std::optional<PropertyAttributes>.
    #[inline]
    pub unsafe fn call_indexed_query(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        self.set_property_key_u32(index);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(Smi::from_int(NONE as i32).base));
        let f: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Integer>) -> u32> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>>(
                interceptor.indexed_query(IsolateForSandbox::from_isolate(isolate)),
            );
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Integer>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedQuery,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, callback_info.raw()));
        if matches!(intercepted, Intercepted::No) {
            return DirectHandle::new();
        }
        DirectHandle::from_handle(self.get_return_value::<Object, Handle<Object>>())
    }

    #[inline]
    pub unsafe fn call_indexed_getter(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> DirectHandle<JSAny, Handle<JSAny>> {
        self.set_property_key_u32(index);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>>(
                interceptor.indexed_getter(IsolateForSandbox::from_isolate(isolate)),
            );
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Value>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedGetter,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, callback_info.raw()));
        if matches!(intercepted, Intercepted::No) {
            return DirectHandle::new();
        }
        DirectHandle::from_handle(self.get_return_value::<JSAny, Handle<JSAny>>())
    }

    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn call_indexed_descriptor(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> Handle<JSAny> {
        self.set_property_key_u32(index);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>>(
                interceptor.indexed_descriptor(IsolateForSandbox::from_isolate(isolate)),
            );
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return Handle::new();
        }
        let callback_info = self.get_property_callback_info::<Value>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedDescriptor,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, callback_info.raw()));
        if matches!(intercepted, Intercepted::No) {
            return Handle::new();
        }
        self.get_return_value::<JSAny, Handle<JSAny>>()
    }

    /// Calls Setter/Definer/Deleter callback and returns whether the request
    /// was intercepted.
    /// Pending exception handling and interpretation of the result should be
    /// done by the caller using get_boolean_return_value(..).
    #[inline]
    pub unsafe fn call_indexed_setter(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> Intercepted {
        self.set_property_key_u32(index);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<unsafe extern "C" fn(u32, u64, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32> =
            rt::c_fn_from_address::<
                Option<unsafe extern "C" fn(u32, u64, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32>,
            >(interceptor.indexed_setter(IsolateForSandbox::from_isolate(isolate)));
        let has_side_effects = <DirectHandle<InterceptorInfo>>::new();
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedSetter,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(
            index,
            rt::same_bytes(Utils::to_local_object(value)),
            callback_info.raw(),
        ));
        intercepted
    }

    #[inline]
    pub unsafe fn call_indexed_definer(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
        desc: Ptr<PropertyDescriptor>,
    ) -> Intercepted {
        self.set_property_key_u32(index);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<
            unsafe extern "C" fn(
                u32,
                *const PropertyDescriptor,
                *const PropertyCallbackInfo<v8_primitive::Boolean>,
            ) -> u32,
        > = rt::c_fn_from_address::<
            Option<
                unsafe extern "C" fn(
                    u32,
                    *const PropertyDescriptor,
                    *const PropertyCallbackInfo<v8_primitive::Boolean>,
                ) -> u32,
            >,
        >(interceptor.indexed_definer(IsolateForSandbox::from_isolate(isolate)));
        let has_side_effects = <DirectHandle<InterceptorInfo>>::new();
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedDefiner,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, desc.raw(), callback_info.raw()));
        intercepted
    }

    #[inline]
    pub unsafe fn call_indexed_deleter(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> Intercepted {
        self.set_property_key_u32(index);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32> =
            rt::c_fn_from_address::<
                Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32>,
            >(interceptor.indexed_deleter(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return Intercepted::Yes;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedDeleter,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, callback_info.raw()));
        intercepted
    }

    /// Returns JSArray-like object with property names or undefined.
    #[inline]
    pub unsafe fn call_property_enumerator(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
    ) -> DirectHandle<JSObjectOrUndefined, Handle<JSObjectOrUndefined>> {
        // Named and indexed enumerator callbacks have same signatures.
        // The actual property key is not relevant for this callback.
        self.set_property_key_u32(0);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        // Enumerator callback's return value is initialized with undefined even
        // though it's supposed to return v8::Array.
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        // TODO(ishell): consider making it return v8::Intercepted to indicate
        // whether the result was set or not.
        let f: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)> = if interceptor.is_named() {
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>>(
                interceptor.named_enumerator(IsolateForSandbox::from_isolate(isolate)),
            )
        } else {
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>>(
                interceptor.indexed_enumerator(IsolateForSandbox::from_isolate(isolate)),
            )
        };
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Array>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedEnumerator,
                callback_info.cast()
            )
        );
        rt::known(f)(callback_info.raw());
        let result = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(self.get_return_value::<JSAny, Handle<JSAny>>());
        cast::<JSObjectOrUndefined, JSAny, _, _>(result)
    }

    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn call_indexed_index_of(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        value: DirectHandle<Object, Handle<Object>>,
        start_index: u32,
        end_index: u32,
        in_out_length: Ptr<u32>,
    ) -> u32 {
        // The actual property key is not relevant for this callback.
        self.set_property_key_u32(0);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        // index_of callback doesn't use return value.
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(u64, u32, u32, *mut u32, *const PropertyCallbackInfo<()>) -> u32> =
            rt::c_fn_from_address::<
                Option<unsafe extern "C" fn(u64, u32, u32, *mut u32, *const PropertyCallbackInfo<()>) -> u32>,
            >(interceptor.indexed_index_of(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return 0;
        }
        let callback_info = self.get_property_callback_info::<()>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::Unknown,
                callback_info.cast()
            )
        );
        rt::known(f)(
            rt::same_bytes(Utils::to_local_object(value)),
            start_index,
            end_index,
            in_out_length.raw(),
            callback_info.raw(),
        )
    }

    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn call_indexed_iterable_to_list(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
    ) -> DirectHandle<JSAny, Handle<JSAny>> {
        self.set_property_key_u32(0);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Value>)> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Value>)>>(
                interceptor.indexed_iterable_to_list(IsolateForSandbox::from_isolate(isolate)),
            );
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Value>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::Unknown,
                callback_info.cast()
            )
        );
        rt::known(f)(callback_info.raw());
        DirectHandle::from_handle(self.get_return_value::<JSAny, Handle<JSAny>>())
    }

    /// Returns the result of [[Get]] operation or throws an exception.
    /// In case of exception empty handle is returned.
    /// TODO(ishell, 328490288): stop returning empty handles.
    #[inline]
    pub unsafe fn call_accessor_getter(
        &self,
        isolate: Ptr<Isolate>,
        accessor_info: DirectHandle<AccessorInfo>,
        name: DirectHandle<Name>,
    ) -> DirectHandle<JSAny, Handle<JSAny>> {
        // Unlike interceptor callbacks we know that the property exists, so
        // the callback is allowed to have side effects.
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(accessor_info.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>>(
                accessor_info.getter(IsolateForSandbox::from_isolate(isolate)),
            );
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_accessor(
                accessor_info,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(self.holder()),
                AccessorComponent::ACCESSOR_GETTER,
            )
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Value>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::AttributeGet,
                callback_info.cast()
            )
        );
        rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info.raw());
        DirectHandle::from_handle(self.get_return_value::<JSAny, Handle<JSAny>>())
    }

    /// Returns the result of [[Set]] operation or throws an exception.
    #[inline]
    pub unsafe fn call_accessor_setter(
        &self,
        isolate: Ptr<Isolate>,
        accessor_info: DirectHandle<AccessorInfo>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        // Unlike interceptor callbacks we know that the property exists, so
        // the callback is allowed to have side effects.
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(accessor_info.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        // The actual type of setter callback is either
        // v8::AccessorNameSetterCallback or
        // i::Accessors::AccessorNameBooleanSetterCallback, depending on whether the
        // AccessorInfo was created by the API or internally (see accessors.cc).
        // Here we handle both cases using the AccessorNameSetterCallback signature
        // and checking whether the returned result is set to default value
        // (the undefined value).
        let f: Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<v8_primitive::Boolean>)> =
            rt::c_fn_from_address::<
                Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<v8_primitive::Boolean>)>,
            >(accessor_info.setter(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_accessor(
                accessor_info,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(self.holder()),
                AccessorComponent::ACCESSOR_SETTER,
            )
        {
            return false;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::AttributeSet,
                callback_info.cast()
            )
        );
        rt::known(f)(
            rt::same_bytes(Utils::to_local_name(name)),
            rt::same_bytes(Utils::to_local_object(value)),
            callback_info.raw(),
        );
        // Historically, in case of v8::AccessorNameSetterCallback it wasn't allowed
        // to set the result and not setting the result was treated as successful
        // execution.
        // During interceptors Api refactoring it was temporarily allowed to call
        // v8::ReturnValue<void>::Set[NonEmpty](Local<S>) and the result was just
        // converted to v8::Boolean which was then treated as a result of [[Set]].
        // In case of AccessorNameBooleanSetterCallback, the result is always
        // set to v8::Boolean or an exception is be thrown (in which case the
        // result is ignored anyway). So, regardless of whether the signature was
        // v8::AccessorNameSetterCallback or AccessorNameBooleanSetterCallback
        // the result is guaranteed to be v8::Boolean value indicating success or
        // failure.
        let result = <DirectHandle<Boolean>>::from_handle(self.get_return_value::<Boolean, Handle_2<Boolean>>());
        is_true(result.deref().base)
    }
}
