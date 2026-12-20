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
        this: *mut Self,
        isolate: *mut Isolate,
        function: Tagged<FunctionTemplateInfo>,
        is_construct: bool,
    ) -> TaggedUnion<JSAny, TaggedObject> {
        let f: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>>(
                FunctionTemplateInfo::callback(function.arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
            );
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_callback(
                Isolate::debug(isolate),
                handle::<Tagged<FunctionTemplateInfo>, FunctionTemplateInfo>(function, isolate),
            )
        {
            return TaggedUnion::<JSAny, TaggedObject>::new();
        }
        // v8::FunctionCallbackInfo structure might start at different positions in
        // values array depending on whether it's a construct call or not.
        let info = Self::slot_at(this, 0).base.location() as *mut FunctionCallbackInfo<Value>;
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                if is_construct { ExceptionContext::Constructor } else { ExceptionContext::Operation },
                info as *const rt::c_void
            )
        );
        rt::known(f)(info);
        let result = Self::slot_at(this, FunctionCallbackInfo::<Value>::RETURN_VALUE_INDEX as u32).deref();
        cast::<TaggedObject, TaggedUnion<JSAny, TaggedObject>, JSAny, Object>(result)
    }
}

impl PropertyCallbackArguments {
    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    /// TODO(ishell): return std::optional<PropertyAttributes>.
    #[inline]
    pub unsafe fn call_named_query(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> DirectHandle<Object> {
        Self::set_property_key(this, name.deref());
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(Smi::from_int(NONE as i32).base));
        let f: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Integer>) -> u32> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>>(
                InterceptorInfo::named_query(
                    interceptor.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ),
            );
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = Self::get_property_callback_info::<Integer>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedQuery,
                callback_info as *const rt::c_void
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info));
        if matches!(intercepted, Intercepted::No) {
            return DirectHandle::new();
        }
        DirectHandle::from_handle(Self::get_return_value::<Object>(this))
    }

    #[inline]
    pub unsafe fn call_named_getter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> DirectHandle<JSAny> {
        Self::set_property_key(this, name.deref());
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>>(
                InterceptorInfo::named_getter(
                    interceptor.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ),
            );
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = Self::get_property_callback_info::<Value>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedGetter,
                callback_info as *const rt::c_void
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info));
        if matches!(intercepted, Intercepted::No) {
            return DirectHandle::new();
        }
        DirectHandle::from_handle(Self::get_return_value::<JSAny>(this))
    }

    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn call_named_descriptor(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> Handle<JSAny> {
        Self::set_property_key(this, name.deref());
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>>(
                InterceptorInfo::named_descriptor(
                    interceptor.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ),
            );
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), interceptor)
        {
            return Handle::new();
        }
        let callback_info = Self::get_property_callback_info::<Value>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedDescriptor,
                callback_info as *const rt::c_void
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info));
        if matches!(intercepted, Intercepted::No) {
            return Handle::new();
        }
        Self::get_return_value::<JSAny>(this)
    }

    /// Calls Setter/Definer/Deleter callback and returns whether the request
    /// was intercepted.
    /// Pending exception handling and interpretation of the result should be
    /// done by the caller using get_boolean_return_value(..).
    #[inline]
    pub unsafe fn call_named_setter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
    ) -> Intercepted {
        Self::set_property_key(this, name.deref());
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32> =
            rt::c_fn_from_address::<
                Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32>,
            >(InterceptorInfo::named_setter(
                interceptor.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ));
        let has_side_effects = DirectHandle::<InterceptorInfo>::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = Self::get_property_callback_info::<v8_primitive::Boolean>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedSetter,
                callback_info as *const rt::c_void
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(
            rt::same_bytes(Utils::to_local_name(name)),
            rt::same_bytes(Utils::to_local_object(value)),
            callback_info,
        ));
        intercepted
    }

    #[inline]
    pub unsafe fn call_named_definer(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
        desc: *const PropertyDescriptor,
    ) -> Intercepted {
        Self::set_property_key(this, name.deref());
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<
            unsafe extern "C" fn(
                usize,
                *const PropertyDescriptor,
                *const PropertyCallbackInfo<v8_primitive::Boolean>,
            ) -> u32,
        > = rt::c_fn_from_address::<
            Option<
                unsafe extern "C" fn(
                    usize,
                    *const PropertyDescriptor,
                    *const PropertyCallbackInfo<v8_primitive::Boolean>,
                ) -> u32,
            >,
        >(InterceptorInfo::named_definer(
            interceptor.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ));
        let has_side_effects = DirectHandle::<InterceptorInfo>::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = Self::get_property_callback_info::<v8_primitive::Boolean>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedDefiner,
                callback_info as *const rt::c_void
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), desc, callback_info));
        intercepted
    }

    #[inline]
    pub unsafe fn call_named_deleter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> Intercepted {
        Self::set_property_key(this, name.deref());
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32> =
            rt::c_fn_from_address::<
                Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32>,
            >(InterceptorInfo::named_deleter(
                interceptor.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ));
        let has_side_effects = DirectHandle::<InterceptorInfo>::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = Self::get_property_callback_info::<v8_primitive::Boolean>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedDeleter,
                callback_info as *const rt::c_void
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info));
        intercepted
    }

    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    /// TODO(ishell): return std::optional<PropertyAttributes>.
    #[inline]
    pub unsafe fn call_indexed_query(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> DirectHandle<Object> {
        Self::set_property_key_u32(this, index);
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(Smi::from_int(NONE as i32).base));
        let f: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Integer>) -> u32> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>>(
                InterceptorInfo::indexed_query(
                    interceptor.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ),
            );
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = Self::get_property_callback_info::<Integer>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedQuery,
                callback_info as *const rt::c_void
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, callback_info));
        if matches!(intercepted, Intercepted::No) {
            return DirectHandle::new();
        }
        DirectHandle::from_handle(Self::get_return_value::<Object>(this))
    }

    #[inline]
    pub unsafe fn call_indexed_getter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> DirectHandle<JSAny> {
        Self::set_property_key_u32(this, index);
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>>(
                InterceptorInfo::indexed_getter(
                    interceptor.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ),
            );
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = Self::get_property_callback_info::<Value>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedGetter,
                callback_info as *const rt::c_void
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, callback_info));
        if matches!(intercepted, Intercepted::No) {
            return DirectHandle::new();
        }
        DirectHandle::from_handle(Self::get_return_value::<JSAny>(this))
    }

    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn call_indexed_descriptor(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> Handle<JSAny> {
        Self::set_property_key_u32(this, index);
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>>(
                InterceptorInfo::indexed_descriptor(
                    interceptor.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ),
            );
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), interceptor)
        {
            return Handle::new();
        }
        let callback_info = Self::get_property_callback_info::<Value>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedDescriptor,
                callback_info as *const rt::c_void
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, callback_info));
        if matches!(intercepted, Intercepted::No) {
            return Handle::new();
        }
        Self::get_return_value::<JSAny>(this)
    }

    /// Calls Setter/Definer/Deleter callback and returns whether the request
    /// was intercepted.
    /// Pending exception handling and interpretation of the result should be
    /// done by the caller using get_boolean_return_value(..).
    #[inline]
    pub unsafe fn call_indexed_setter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
        value: DirectHandle<Object>,
    ) -> Intercepted {
        Self::set_property_key_u32(this, index);
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<unsafe extern "C" fn(u32, usize, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32> =
            rt::c_fn_from_address::<
                Option<unsafe extern "C" fn(u32, usize, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32>,
            >(InterceptorInfo::indexed_setter(
                interceptor.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ));
        let has_side_effects = DirectHandle::<InterceptorInfo>::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = Self::get_property_callback_info::<v8_primitive::Boolean>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedSetter,
                callback_info as *const rt::c_void
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(index, rt::same_bytes(Utils::to_local_object(value)), callback_info));
        intercepted
    }

    #[inline]
    pub unsafe fn call_indexed_definer(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
        desc: *const PropertyDescriptor,
    ) -> Intercepted {
        Self::set_property_key_u32(this, index);
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX)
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
        >(InterceptorInfo::indexed_definer(
            interceptor.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ));
        let has_side_effects = DirectHandle::<InterceptorInfo>::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = Self::get_property_callback_info::<v8_primitive::Boolean>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedDefiner,
                callback_info as *const rt::c_void
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, desc, callback_info));
        intercepted
    }

    #[inline]
    pub unsafe fn call_indexed_deleter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> Intercepted {
        Self::set_property_key_u32(this, index);
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32> =
            rt::c_fn_from_address::<
                Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32>,
            >(InterceptorInfo::indexed_deleter(
                interceptor.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), interceptor)
        {
            return Intercepted::Yes;
        }
        let callback_info = Self::get_property_callback_info::<v8_primitive::Boolean>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedDeleter,
                callback_info as *const rt::c_void
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, callback_info));
        intercepted
    }

    /// Returns JSArray-like object with property names or undefined.
    #[inline]
    pub unsafe fn call_property_enumerator(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
    ) -> DirectHandle<JSObjectOrUndefined> {
        // Named and indexed enumerator callbacks have same signatures.
        // The actual property key is not relevant for this callback.
        Self::set_property_key_u32(this, 0);
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        // Enumerator callback's return value is initialized with undefined even
        // though it's supposed to return v8::Array.
        Self::slot_at(this, Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        // TODO(ishell): consider making it return v8::Intercepted to indicate
        // whether the result was set or not.
        let f: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)> =
            if InterceptorInfo::is_named(interceptor.arrow().arrow().arrow()) {
                rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>>(
                    InterceptorInfo::named_enumerator(
                        interceptor.arrow().arrow().arrow(),
                        IsolateForSandbox::new::<Isolate>(isolate),
                    ),
                )
            } else {
                rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>>(
                    InterceptorInfo::indexed_enumerator(
                        interceptor.arrow().arrow().arrow(),
                        IsolateForSandbox::new::<Isolate>(isolate),
                    ),
                )
            };
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = Self::get_property_callback_info::<Array>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedEnumerator,
                callback_info as *const rt::c_void
            )
        );
        rt::known(f)(callback_info);
        let result = DirectHandle::<JSAny>::from_handle(Self::get_return_value::<JSAny>(this));
        cast::<DirectHandle<JSAny>, DirectHandle<JSObjectOrUndefined>, JSObjectOrUndefined, JSAny>(result)
    }

    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn call_indexed_index_of(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        value: DirectHandle<Object>,
        start_index: u32,
        end_index: u32,
        in_out_length: *mut u32,
    ) -> u32 {
        // The actual property key is not relevant for this callback.
        Self::set_property_key_u32(this, 0);
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        // index_of callback doesn't use return value.
        Self::slot_at(this, Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(usize, u32, u32, *mut u32, *const PropertyCallbackInfo<()>) -> u32> =
            rt::c_fn_from_address::<
                Option<unsafe extern "C" fn(usize, u32, u32, *mut u32, *const PropertyCallbackInfo<()>) -> u32>,
            >(InterceptorInfo::indexed_index_of(
                interceptor.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), interceptor)
        {
            return 0;
        }
        let callback_info = Self::get_property_callback_info::<()>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::Unknown,
                callback_info as *const rt::c_void
            )
        );
        rt::known(f)(
            rt::same_bytes(Utils::to_local_object(value)),
            start_index,
            end_index,
            in_out_length,
            callback_info,
        )
    }

    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn call_indexed_iterable_to_list(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
    ) -> DirectHandle<JSAny> {
        Self::set_property_key_u32(this, 0);
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Value>)> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Value>)>>(
                InterceptorInfo::indexed_iterable_to_list(
                    interceptor.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ),
            );
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_interceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = Self::get_property_callback_info::<Value>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::Unknown,
                callback_info as *const rt::c_void
            )
        );
        rt::known(f)(callback_info);
        DirectHandle::from_handle(Self::get_return_value::<JSAny>(this))
    }

    /// Returns the result of [[Get]] operation or throws an exception.
    /// In case of exception empty handle is returned.
    /// TODO(ishell, 328490288): stop returning empty handles.
    #[inline]
    pub unsafe fn call_accessor_getter(
        this: *mut Self,
        isolate: *mut Isolate,
        accessor_info: DirectHandle<AccessorInfo>,
        name: DirectHandle<Name>,
    ) -> DirectHandle<JSAny> {
        // Unlike interceptor callbacks we know that the property exists, so
        // the callback is allowed to have side effects.
        Self::set_property_key(this, name.deref());
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(accessor_info.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)> =
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>>(
                AccessorInfo::getter(accessor_info.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
            );
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_accessor(
                Isolate::debug(isolate),
                accessor_info,
                DirectHandle::<Object>::from_direct_handle_js_object(Self::holder(this)),
                AccessorComponent::ACCESSOR_GETTER,
            )
        {
            return DirectHandle::new();
        }
        let callback_info = Self::get_property_callback_info::<Value>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::AttributeGet,
                callback_info as *const rt::c_void
            )
        );
        rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info);
        DirectHandle::from_handle(Self::get_return_value::<JSAny>(this))
    }

    /// Returns the result of [[Set]] operation or throws an exception.
    #[inline]
    pub unsafe fn call_accessor_setter(
        this: *mut Self,
        isolate: *mut Isolate,
        accessor_info: DirectHandle<AccessorInfo>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
    ) -> bool {
        // Unlike interceptor callbacks we know that the property exists, so
        // the callback is allowed to have side effects.
        Self::set_property_key(this, name.deref());
        Self::slot_at(this, Self::CALLBACK_INFO_INDEX)
            .store(TaggedObject::from_tagged_impl(accessor_info.deref().base.base));
        Self::slot_at(this, Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        // The actual type of setter callback is either
        // v8::AccessorNameSetterCallback or
        // i::Accessors::AccessorNameBooleanSetterCallback, depending on whether the
        // AccessorInfo was created by the API or internally (see accessors.cc).
        // Here we handle both cases using the AccessorNameSetterCallback signature
        // and checking whether the returned result is set to default value
        // (the undefined value).
        let f: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<v8_primitive::Boolean>)> =
            rt::c_fn_from_address::<
                Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<v8_primitive::Boolean>)>,
            >(AccessorInfo::setter(
                accessor_info.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::perform_side_effect_check_for_accessor(
                Isolate::debug(isolate),
                accessor_info,
                DirectHandle::<Object>::from_direct_handle_js_object(Self::holder(this)),
                AccessorComponent::ACCESSOR_SETTER,
            )
        {
            return false;
        }
        let callback_info = Self::get_property_callback_info::<v8_primitive::Boolean>(this);
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::AttributeSet,
                callback_info as *const rt::c_void
            )
        );
        rt::known(f)(
            rt::same_bytes(Utils::to_local_name(name)),
            rt::same_bytes(Utils::to_local_object(value)),
            callback_info,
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
        let result = DirectHandle::<Boolean>::from_handle(Self::get_return_value::<Boolean>(this));
        is_true(result.deref().base)
    }
}
