// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/accessors.cc, src/builtins/accessors.h
// What libv8.so has in another form than src/builtins/accessors.rs, or alone.

use super::*;

impl Accessors {
    pub unsafe extern "C" fn reconfigure_to_data_property_c(
        p0: u64,
        p1: u64,
        p2: *const PropertyCallbackInfo<Boolean>,
    ) {
        Self::reconfigure_to_data_property(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe extern "C" fn error_stack_getter_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::error_stack_getter(Ptr::new(p0))
    }

    pub unsafe extern "C" fn error_stack_setter_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::error_stack_setter(Ptr::new(p0))
    }

    pub unsafe fn make_accessor(
        isolate: Ptr<Isolate>,
        mut name_for_cpu_profiler: DirectHandle<Name>,
        getter: Option<unsafe extern "C" fn(u64, *const PropertyCallbackInfo<Value>)>,
        mut setter: Option<unsafe extern "C" fn(u64, u64, *const PropertyCallbackInfo<Boolean>)>,
    ) -> DirectHandle<AccessorInfo> {
        let factory = isolate.factory();
        name_for_cpu_profiler = factory.internalize_name_name_2(name_for_cpu_profiler);
        let info = factory.new_accessor_info();
        let raw = info.deref();
        raw.set_is_sloppy(false);
        raw.set_replace_on_access(false);
        raw.set_getter_side_effect_type(SideEffectType::HasSideEffect);
        raw.set_setter_side_effect_type(SideEffectType::HasSideEffect);
        raw.set_name(name_for_cpu_profiler.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw.set_getter(IsolateForSandbox::from_isolate(isolate), rt::fn_address(getter));
        if setter.is_none() {
            setter = Some(Self::reconfigure_to_data_property_c);
        }
        raw.set_setter(IsolateForSandbox::from_isolate(isolate), rt::fn_address(setter));
        info
    }
}

impl Accessors {
    pub unsafe extern "C" fn arguments_iterator_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::arguments_iterator_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn make_arguments_iterator_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        let name = <DirectHandle<Name>>::from_handle_symbol(isolate.factory().iterator_symbol());
        Self::make_accessor(isolate, name, Some(Self::arguments_iterator_getter_c), None)
    }

    pub unsafe extern "C" fn array_length_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::array_length_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe extern "C" fn array_length_setter_c(p0: u64, p1: u64, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::array_length_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn make_array_length_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            Some(Self::array_length_getter_c),
            Some(Self::array_length_setter_c),
        )
    }

    pub unsafe extern "C" fn module_namespace_entry_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::module_namespace_entry_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe extern "C" fn module_namespace_entry_setter_c(
        p0: u64,
        p1: u64,
        p2: *const PropertyCallbackInfo<Boolean>,
    ) {
        Self::module_namespace_entry_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn make_module_namespace_entry_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
            Some(Self::module_namespace_entry_getter_c),
            Some(Self::module_namespace_entry_setter_c),
        )
    }

    pub unsafe extern "C" fn string_length_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::string_length_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn make_string_length_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            Some(Self::string_length_getter_c),
            None,
        )
    }

    pub unsafe extern "C" fn function_prototype_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::function_prototype_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe extern "C" fn function_prototype_setter_c(p0: u64, p1: u64, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::function_prototype_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn make_function_prototype_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().prototype_string()),
            Some(Self::function_prototype_getter_c),
            Some(Self::function_prototype_setter_c),
        )
    }

    pub unsafe extern "C" fn function_length_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::function_length_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn make_function_length_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            Some(Self::function_length_getter_c),
            Some(Self::reconfigure_to_data_property_c),
        )
    }

    pub unsafe extern "C" fn function_name_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::function_name_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn make_function_name_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().name_string()),
            Some(Self::function_name_getter_c),
            Some(Self::reconfigure_to_data_property_c),
        )
    }
}

impl Accessors {
    pub unsafe extern "C" fn bound_function_length_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::bound_function_length_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn make_bound_function_length_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            Some(Self::bound_function_length_getter_c),
            Some(Self::reconfigure_to_data_property_c),
        )
    }

    pub unsafe extern "C" fn bound_function_name_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::bound_function_name_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn make_bound_function_name_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().name_string()),
            Some(Self::bound_function_name_getter_c),
            Some(Self::reconfigure_to_data_property_c),
        )
    }

    pub unsafe extern "C" fn wrapped_function_length_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::wrapped_function_length_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn make_wrapped_function_length_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            Some(Self::wrapped_function_length_getter_c),
            Some(Self::reconfigure_to_data_property_c),
        )
    }

    pub unsafe extern "C" fn instantiate_lazy_closure_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::instantiate_lazy_closure_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn make_instantiate_lazy_closure_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        let info = Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
            Some(Self::instantiate_lazy_closure_getter_c),
            None,
        );
        info.set_getter_side_effect_type(SideEffectType::HasNoSideEffect);
        info.set_replace_on_access(true);
        info
    }

    pub unsafe extern "C" fn value_unavailable_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::value_unavailable_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe extern "C" fn value_unavailable_setter_c(p0: u64, p1: u64, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::value_unavailable_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    pub unsafe fn make_value_unavailable_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
            Some(Self::value_unavailable_getter_c),
            Some(Self::value_unavailable_setter_c),
        )
    }

    pub unsafe extern "C" fn wrapped_function_name_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::wrapped_function_name_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn make_wrapped_function_name_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().name_string()),
            Some(Self::wrapped_function_name_getter_c),
            Some(Self::reconfigure_to_data_property_c),
        )
    }
}
