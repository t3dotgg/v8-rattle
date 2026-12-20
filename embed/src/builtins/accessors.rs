// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/accessors.cc, src/builtins/accessors.h
// What libv8.so has in another form than src/builtins/accessors.rs, or alone.

use super::*;

impl Accessors {
    pub unsafe extern "C" fn reconfigure_to_data_property_c(
        p0: usize,
        p1: usize,
        p2: *const PropertyCallbackInfo<Boolean>,
    ) {
        Self::reconfigure_to_data_property(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe extern "C" fn error_stack_getter_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::error_stack_getter(p0)
    }

    pub unsafe extern "C" fn error_stack_setter_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::error_stack_setter(p0)
    }

    pub unsafe fn make_accessor(
        isolate: *mut Isolate,
        mut name_for_cpu_profiler: DirectHandle<Name>,
        getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)>,
        mut setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
    ) -> DirectHandle<AccessorInfo> {
        let factory = Isolate::factory(isolate);
        name_for_cpu_profiler = Factory::internalize_name_name_2(factory, name_for_cpu_profiler);
        let info = Factory::new_accessor_info(factory);
        let raw = info.deref();
        AccessorInfo::set_is_sloppy(raw.arrow(), false);
        AccessorInfo::set_replace_on_access(raw.arrow(), false);
        AccessorInfo::set_getter_side_effect_type(raw.arrow(), SideEffectType::HasSideEffect);
        AccessorInfo::set_setter_side_effect_type(raw.arrow(), SideEffectType::HasSideEffect);
        AccessorInfo::set_name(raw.arrow(), name_for_cpu_profiler.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        AccessorInfo::set_getter(raw.arrow(), IsolateForSandbox::new::<Isolate>(isolate), rt::fn_address(getter));
        if setter.is_none() {
            setter = Some(Self::reconfigure_to_data_property_c);
        }
        AccessorInfo::set_setter(raw.arrow(), IsolateForSandbox::new::<Isolate>(isolate), rt::fn_address(setter));
        info
    }
}

impl Accessors {
    pub unsafe extern "C" fn arguments_iterator_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::arguments_iterator_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn make_arguments_iterator_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        let name = DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>));
        Self::make_accessor(isolate, name, Some(Self::arguments_iterator_getter_c), None)
    }

    pub unsafe extern "C" fn array_length_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::array_length_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe extern "C" fn array_length_setter_c(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::array_length_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn make_array_length_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::array_length_getter_c),
            Some(Self::array_length_setter_c),
        )
    }

    pub unsafe extern "C" fn module_namespace_entry_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::module_namespace_entry_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe extern "C" fn module_namespace_entry_setter_c(
        p0: usize,
        p1: usize,
        p2: *const PropertyCallbackInfo<Boolean>,
    ) {
        Self::module_namespace_entry_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn make_module_namespace_entry_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::module_namespace_entry_getter_c),
            Some(Self::module_namespace_entry_setter_c),
        )
    }

    pub unsafe extern "C" fn string_length_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::string_length_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn make_string_length_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::string_length_getter_c),
            None,
        )
    }

    pub unsafe extern "C" fn function_prototype_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::function_prototype_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe extern "C" fn function_prototype_setter_c(
        p0: usize,
        p1: usize,
        p2: *const PropertyCallbackInfo<Boolean>,
    ) {
        Self::function_prototype_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn make_function_prototype_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::prototype_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::function_prototype_getter_c),
            Some(Self::function_prototype_setter_c),
        )
    }

    pub unsafe extern "C" fn function_length_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::function_length_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn make_function_length_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::function_length_getter_c),
            Some(Self::reconfigure_to_data_property_c),
        )
    }

    pub unsafe extern "C" fn function_name_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::function_name_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn make_function_name_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::function_name_getter_c),
            Some(Self::reconfigure_to_data_property_c),
        )
    }
}

impl Accessors {
    pub unsafe extern "C" fn bound_function_length_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::bound_function_length_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn make_bound_function_length_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::bound_function_length_getter_c),
            Some(Self::reconfigure_to_data_property_c),
        )
    }

    pub unsafe extern "C" fn bound_function_name_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::bound_function_name_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn make_bound_function_name_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::bound_function_name_getter_c),
            Some(Self::reconfigure_to_data_property_c),
        )
    }

    pub unsafe extern "C" fn wrapped_function_length_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::wrapped_function_length_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn make_wrapped_function_length_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::wrapped_function_length_getter_c),
            Some(Self::reconfigure_to_data_property_c),
        )
    }

    pub unsafe extern "C" fn instantiate_lazy_closure_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::instantiate_lazy_closure_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn make_instantiate_lazy_closure_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        let info = Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::instantiate_lazy_closure_getter_c),
            None,
        );
        AccessorInfo::set_getter_side_effect_type(info.arrow().arrow().arrow(), SideEffectType::HasNoSideEffect);
        AccessorInfo::set_replace_on_access(info.arrow().arrow().arrow(), true);
        info
    }

    pub unsafe extern "C" fn value_unavailable_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::value_unavailable_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe extern "C" fn value_unavailable_setter_c(
        p0: usize,
        p1: usize,
        p2: *const PropertyCallbackInfo<Boolean>,
    ) {
        Self::value_unavailable_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn make_value_unavailable_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::value_unavailable_getter_c),
            Some(Self::value_unavailable_setter_c),
        )
    }

    pub unsafe extern "C" fn wrapped_function_name_getter_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::wrapped_function_name_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn make_wrapped_function_name_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::wrapped_function_name_getter_c),
            Some(Self::reconfigure_to_data_property_c),
        )
    }
}
