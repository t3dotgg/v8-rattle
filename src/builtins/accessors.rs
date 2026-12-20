// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/accessors.cc, src/builtins/accessors.h

use crate::instance_types;
use crate::include::{v8_object, v8_primitive};
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::Boolean;
use crate::include::v8_value::Value;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, fatal, unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::common::globals::{AllocationHint, AllocationType, is_strict};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::logging::cmp_eq_impl_lookup_iterator_state;
use crate::src::deoptimizer::translated_state::{
    TranslatedFrame, TranslatedFrameIterator, TranslatedState, TranslatedValue,
};
use crate::src::execution::frames::{
    CommonFrameWithJSLinkage, FrameSummaries, FrameSummary, JavaScriptFrame, JavaScriptFrameSummary,
    JavaScriptStackFrameIterator, StackFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, MessageLocation};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind_can_deoptimize;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::field_index::{FieldIndex, FieldIndexEncoding};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{HeapObject, is_js_object_heap_object};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSWrappedFunction};
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::literal_objects::{ObjectBoilerplateDescription, PrototypeSharedClosureInfo};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::module::JSModuleNamespace;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_the_hole_object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use rt::offset_of;

// Accessors contains all predefined proxy accessors.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Accessors {
    pub _empty: u8,
}

impl Accessors {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn reconfigure_to_data_property_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::reconfigure_to_data_property(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub const ACCESSOR_INFO_COUNT: i32 = 13;

    pub const ACCESSOR_GETTER_COUNT: i32 = 0;

    pub const ACCESSOR_SETTER_COUNT: i32 = 5;

    pub const ACCESSOR_CALLBACK_COUNT: i32 = 2;

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_accessor(
        isolate: *mut Isolate,
        mut name_for_cpu_profiler: DirectHandle<Name>,
        getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
        mut setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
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
            setter = Some(Self::reconfigure_to_data_property_plain);
        }
        AccessorInfo::set_setter(raw.arrow(), IsolateForSandbox::new::<Isolate>(isolate), rt::fn_address(setter));
        info
    }
}

#[inline(always)]
pub unsafe fn check_for_name(
    isolate: *mut Isolate,
    name: DirectHandle<Name>,
    property_name: DirectHandle<String>,
    offset: i32,
    encoding: FieldIndexEncoding,
    index: *mut FieldIndex,
) -> bool {
    if Name::equals_isolate(isolate, name, DirectHandle::<Name>::from_direct_handle(property_name)) {
        *index = FieldIndex::for_in_object_offset(offset, encoding);
        return true;
    }
    false
}

impl Accessors {
    /// Returns true for properties that are accessors to object fields.
    /// If true, the matching FieldIndex is returned through |field_index|.
    /// Returns true for properties that are accessors to object fields.
    /// If true, *object_offset contains offset of object field.
    pub unsafe fn is_js_object_field_accessor(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        name: DirectHandle<Name>,
        index: *mut FieldIndex,
        fake_descriptor_index: *mut InternalIndex,
    ) -> bool {
        if Map::is_dictionary_map(map.arrow().arrow().arrow()) {
            // There are not descriptors in a dictionary mode map.
            return false;
        }
        match Map::instance_type(map.arrow().arrow().arrow()) {
            instance_types::JS_ARRAY_TYPE => {
                if !fake_descriptor_index.is_null() {
                    *fake_descriptor_index =
                        InternalIndex::new(LoadHandler::ARRAY_LENGTH_FIELD_DESCRIPTOR_INDEX as usize);
                }
                check_for_name(
                    isolate,
                    name,
                    DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    )),
                    offset_of!(JSArray, length) as i32,
                    FieldIndexEncoding::Tagged,
                    index,
                )
            }
            _ => false,
        }
    }

    pub unsafe fn replace_accessor_with_data_property(
        isolate: *mut Isolate,
        holder: DirectHandle<JSObject>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        rt::local!(it, LookupIterator);
        {
            rt::local!(t, PropertyKey);
            LookupIterator::construct_with_key_and_lookup_start_object(
                it,
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_object(holder),
                *{
                    PropertyKey::construct_direct_handle(t, isolate, name);
                    t
                },
                DirectHandle::<JSAny>::from_direct_handle_js_object(holder),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR,
            );
        }
        // Skip any access checks we might hit. This accessor should never hit in a
        // situation where the caller does not have access.
        while matches!(LookupIterator::state(it), LookupIteratorState::ACCESS_CHECK) {
            check!(LookupIterator::has_access(it), c"it.HasAccess()");
            LookupIterator::next(it);
        }
        let _cmp = cmp_eq_impl_lookup_iterator_state(LookupIteratorState::ACCESSOR, LookupIterator::state(it));
        rt::check!(_cmp, v8_fatal, c"LookupIterator::ACCESSOR == it.state()");
        LookupIterator::reconfigure_data_property(it, value, LookupIterator::property_attributes(it));
        MaybeDirectHandle::from_direct_handle(value)
    }

    ///
    /// Accessors::reconfigure_to_data_property
    pub unsafe fn reconfigure_to_data_property(
        key: Local<v8_primitive::Name>,
        val: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                &PropertyCallbackInfo::<Boolean>::holder(info),
            )),
        );
        let name = Utils::open_direct_handle_name(Local::<v8_primitive::Name>::deref(&raw const key));
        let value = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const val) as *const Data);
        let result = Self::replace_accessor_with_data_property(isolate, holder, name, value);
        if !result.is_null() {
            ReturnValue::<Boolean>::set_bool(&mut PropertyCallbackInfo::<Boolean>::get_return_value(info), true);
        }
    }

    //
    // Accessors::ArgumentsIterator

    pub unsafe fn arguments_iterator_getter(name: Local<v8_primitive::Name>, info: *const PropertyCallbackInfo<Value>) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let result = TaggedObject::from_tagged_impl(
            Context::array_values_iterator(Isolate::native_context(isolate).arrow().arrow() as *const Context)
                .base
                .base,
        );
        ReturnValue::<Value>::set_local::<Value>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            Utils::to_local_object(DirectHandle::<Object>::with_object_object(result, isolate)),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn arguments_iterator_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::arguments_iterator_getter(rt::same_bytes(p0), p1)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_arguments_iterator_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        let name = DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>));
        Self::make_accessor(isolate, name, Some(Self::arguments_iterator_getter_plain), None)
    }

    //
    // Accessors::array_length

    pub unsafe fn array_length_getter(name: Local<v8_primitive::Name>, info: *const PropertyCallbackInfo<Value>) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = cast::<Tagged<JSReceiver>, Tagged<JSArray>, JSArray, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                &PropertyCallbackInfo::<Value>::holder(info),
            ))
            .deref(),
        );
        let result = JSArray::length(holder.arrow()).base;
        ReturnValue::<Value>::set_local::<Value>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            Utils::to_local_object(DirectHandle::<Object>::with_object_object(result, isolate)),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn array_length_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::array_length_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn array_length_setter(
        name: Local<v8_primitive::Name>,
        val: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let object = Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(&PropertyCallbackInfo::<
            Boolean,
        >::holder(info)));
        let array = cast::<DirectHandle<JSReceiver>, DirectHandle<JSArray>, JSArray, JSReceiver>(object);
        let length_obj = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const val) as *const Data);
        let was_readonly = JSArray::has_read_only_length(array);
        let mut length: u32 = 0;
        if !JSArray::anything_to_array_length(isolate, length_obj, &raw mut length) {
            return;
        }
        if !was_readonly && JSArray::has_read_only_length(array) {
            // anything_to_array_length() may have called setter re-entrantly and modified
            // its property descriptor. Don't perform this check if "length" was
            // previously readonly, as this may have been called during
            // define_own_property_ignore_attributes().
            if length as f64 == Object::number_value(JSArray::length(array.arrow().arrow().arrow())) {
                ReturnValue::<Boolean>::set_bool(&mut PropertyCallbackInfo::<Boolean>::get_return_value(info), true);
            } else if PropertyCallbackInfo::<Boolean>::should_throw_on_error::<
                { PropertyCallbackInfo::<Boolean>::SHOULD_THROW_ON_ERROR_INDEX },
            >(info)
            {
                let factory = Isolate::factory(isolate);
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_3_args::<JSReceiver>(
                            factory,
                            MessageTemplate::StrictReadOnlyProperty,
                            Utils::open_direct_handle_name(Local::<v8_primitive::Name>::deref(&raw const name)),
                            Object::type_of(isolate, DirectHandle::<Object>::from_direct_handle_js_receiver(object)),
                            object,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            } else {
                ReturnValue::<Boolean>::set_bool(&mut PropertyCallbackInfo::<Boolean>::get_return_value(info), false);
            }
            return;
        }
        if JSArray::set_length_isolate(isolate, array, length).is_nothing() {
            // TODO(victorgomes): AccessorNameBooleanSetterCallback does not handle
            // exceptions.
            fatal!(c"Fatal JavaScript invalid array length %u".as_ptr(), length);
        }
        let mut actual_new_len: u32 = 0;
        check!(
            Object::to_array_length(JSArray::length(array.arrow().arrow().arrow()).base, &raw mut actual_new_len),
            c"Object::ToArrayLength(array->length(), &actual_new_len)"
        );
        // Fail if there were non-deletable elements.
        if actual_new_len != length {
            if PropertyCallbackInfo::<Boolean>::should_throw_on_error::<
                { PropertyCallbackInfo::<Boolean>::SHOULD_THROW_ON_ERROR_INDEX },
            >(info)
            {
                let factory = Isolate::factory(isolate);
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_2_args_js_array(
                            factory,
                            MessageTemplate::StrictCannotDeleteProperty,
                            FactoryBase::<Factory>::new_number_from_uint::<Isolate, { AllocationType::Young as u8 }>(
                                factory as *mut FactoryBase<Factory>,
                                actual_new_len.wrapping_sub(1),
                            ),
                            array,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            } else {
                ReturnValue::<Boolean>::set_bool(&mut PropertyCallbackInfo::<Boolean>::get_return_value(info), false);
            }
        } else {
            ReturnValue::<Boolean>::set_bool(&mut PropertyCallbackInfo::<Boolean>::get_return_value(info), true);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn array_length_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::array_length_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_array_length_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::array_length_getter_plain),
            Some(Self::array_length_setter_plain),
        )
    }

    //
    // Accessors::ModuleNamespaceEntry

    pub unsafe fn module_namespace_entry_getter(
        name: Local<v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = cast::<Tagged<JSReceiver>, Tagged<JSModuleNamespace>, JSModuleNamespace, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                &PropertyCallbackInfo::<Value>::holder(info),
            ))
            .deref(),
        );
        let mut result = DirectHandle::<Object>::new();
        if JSModuleNamespace::get_export(
            holder.arrow(),
            isolate,
            cast::<DirectHandle<Name>, DirectHandle<String>, String, Name>(Utils::open_direct_handle_name(Local::<
                v8_primitive::Name,
            >::deref(
                &raw const name,
            ))),
        )
        .to_handle(&raw mut result)
        {
            ReturnValue::<Value>::set_local::<Value>(
                &mut PropertyCallbackInfo::<Value>::get_return_value(info),
                Utils::to_local_object(result),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn module_namespace_entry_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::module_namespace_entry_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn module_namespace_entry_setter(
        name: Local<v8_primitive::Name>,
        val: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let factory = Isolate::factory(isolate);
        let holder = cast::<DirectHandle<JSReceiver>, DirectHandle<JSModuleNamespace>, JSModuleNamespace, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                &PropertyCallbackInfo::<Boolean>::holder(info),
            )),
        );
        if PropertyCallbackInfo::<Boolean>::should_throw_on_error::<
            { PropertyCallbackInfo::<Boolean>::SHOULD_THROW_ON_ERROR_INDEX },
        >(info)
        {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_3_args::<JSModuleNamespace>(
                        factory,
                        MessageTemplate::StrictReadOnlyProperty,
                        Utils::open_direct_handle_name(Local::<v8_primitive::Name>::deref(&raw const name)),
                        Object::type_of(
                            isolate,
                            DirectHandle::<Object>::from_direct_handle_js_module_namespace(holder),
                        ),
                        holder,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        } else {
            ReturnValue::<Boolean>::set_bool(&mut PropertyCallbackInfo::<Boolean>::get_return_value(info), false);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn module_namespace_entry_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::module_namespace_entry_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_module_namespace_entry_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::module_namespace_entry_getter_plain),
            Some(Self::module_namespace_entry_setter_plain),
        )
    }

    //
    // Accessors::StringLength

    pub unsafe fn string_length_getter(name: Local<v8_primitive::Name>, info: *const PropertyCallbackInfo<Value>) {
        PropertyCallbackInfo::<Value>::get_isolate(info);
        let value = JSPrimitiveWrapper::value(
            cast::<Tagged<JSReceiver>, Tagged<JSPrimitiveWrapper>, JSPrimitiveWrapper, JSReceiver>(
                Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                    &PropertyCallbackInfo::<Value>::holder(info),
                ))
                .deref(),
            )
            .arrow(),
        )
        .base;
        let length = String::length(cast::<TaggedObject, Tagged<String>, String, Object>(value).arrow()) as i32;
        ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), length);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn string_length_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::string_length_getter(rt::same_bytes(p0), p1)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_string_length_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::string_length_getter_plain),
            None,
        )
    }

    //
    // Accessors::FunctionPrototype

    pub unsafe fn function_prototype_getter(name: Local<v8_primitive::Name>, info: *const PropertyCallbackInfo<Value>) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                &PropertyCallbackInfo::<Value>::holder(info),
            )),
        );
        let result = JSFunction::get_function_prototype(isolate, function);
        ReturnValue::<Value>::set_local::<Value>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            Utils::to_local_object(result),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn function_prototype_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::function_prototype_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn function_prototype_setter(
        name: Local<v8_primitive::Name>,
        val: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const val) as *const Data);
        let object = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                &PropertyCallbackInfo::<Boolean>::holder(info),
            )),
        );
        JSFunction::set_prototype(isolate, object, value);
        ReturnValue::<Boolean>::set_bool(&mut PropertyCallbackInfo::<Boolean>::get_return_value(info), true);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn function_prototype_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::function_prototype_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_function_prototype_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::prototype_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::function_prototype_getter_plain),
            Some(Self::function_prototype_setter_plain),
        )
    }

    //
    // Accessors::FunctionLength

    pub unsafe fn function_length_getter(name: Local<v8_primitive::Name>, info: *const PropertyCallbackInfo<Value>) {
        PropertyCallbackInfo::<Value>::get_isolate(info);
        let function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                &PropertyCallbackInfo::<Value>::holder(info),
            )),
        );
        let length = JSFunction::length(function.arrow().arrow().arrow());
        ReturnValue::<Value>::set_u32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), length);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn function_length_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::function_length_getter(rt::same_bytes(p0), p1)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_function_length_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::function_length_getter_plain),
            Some(Self::reconfigure_to_data_property_plain),
        )
    }

    //
    // Accessors::function_name

    pub unsafe fn function_name_getter(name: Local<v8_primitive::Name>, info: *const PropertyCallbackInfo<Value>) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                &PropertyCallbackInfo::<Value>::holder(info),
            )),
        );
        let result = DirectHandle::<Object>::from_handle_string(JSFunction::get_name(isolate, function));
        ReturnValue::<Value>::set_local::<Value>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            Utils::to_local_object(result),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn function_name_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::function_name_getter(rt::same_bytes(p0), p1)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_function_name_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::function_name_getter_plain),
            Some(Self::reconfigure_to_data_property_plain),
        )
    }
}

//
// Accessors::FunctionArguments

pub unsafe fn arguments_from_deopt_info(frame: *mut JavaScriptFrame, inlined_frame_index: i32) -> Handle<JSObject> {
    let isolate = StackFrame::isolate(frame as *const StackFrame);
    let factory = Isolate::factory(isolate);
    rt::object!(translated_values = TranslatedState::construct_with_frame(frame));
    TranslatedState::prepare(translated_values, StackFrame::fp(frame as *const StackFrame));
    let mut argument_count: i32 = 0;
    let translated_frame = TranslatedState::get_arguments_info_from_js_frame_index(
        translated_values,
        inlined_frame_index,
        &raw mut argument_count,
    );
    let mut iter = TranslatedFrame::begin(translated_frame);
    // Materialize the function.
    let mut should_deoptimize =
        TranslatedValue::is_materialized_object(TranslatedFrameIterator::arrow_mut(&raw mut iter));
    let function =
        DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
            TranslatedValue::get_value(TranslatedFrameIterator::arrow_mut(&raw mut iter)),
        ));
    TranslatedFrameIterator::post_inc(&raw mut iter, 0);
    // Skip the receiver.
    TranslatedFrameIterator::post_inc(&raw mut iter, 0);
    argument_count = argument_count.wrapping_sub(1);
    let arguments = Factory::new_arguments_object(factory, function, argument_count);
    let array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        factory as *mut FactoryBase<Factory>,
        argument_count as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut i: i32 = 0;
    while i < argument_count {
        // If we materialize any object, we should deoptimize the frame because we
        // might alias an object that was eliminated by escape analysis.
        should_deoptimize = should_deoptimize
            || TranslatedValue::is_materialized_object(TranslatedFrameIterator::arrow_mut(&raw mut iter));
        let value = DirectHandle::<Object>::from_handle(TranslatedValue::get_value(
            TranslatedFrameIterator::arrow_mut(&raw mut iter),
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i as u32,
            value.deref_object(),
            DEFAULT_MODE,
        );
        TranslatedFrameIterator::post_inc(&raw mut iter, 0);
        i += 1;
    }
    JSObject::set_elements(
        arguments.arrow().arrow(),
        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(array.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    if should_deoptimize {
        TranslatedState::store_materialized_values_and_deopt(translated_values, frame);
    }
    // Return the freshly allocated arguments object.
    arguments
}

pub unsafe fn get_frame_arguments(
    isolate: *mut Isolate,
    it: *mut JavaScriptStackFrameIterator,
    function_index: i32,
) -> Handle<JSObject> {
    let frame = JavaScriptStackFrameIterator::frame(it);
    if function_index > 0 {
        // The function in question was inlined.  Inlined functions have the
        // correct number of arguments and no allocated arguments object, so
        // we can construct a fresh one by interpreting the function's
        // deoptimization input data.
        return self::arguments_from_deopt_info(frame, function_index);
    }
    // Construct an arguments object mirror for the right frame and the underlying
    // function.
    let length = JavaScriptFrame::get_actual_argument_count(frame);
    let function = DirectHandle::<JSFunction>::with_object(JavaScriptFrame::function(frame), isolate);
    let arguments = Factory::new_arguments_object(Isolate::factory(isolate), function, length as i32);
    let array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    // Copy the parameters to the arguments object.
    for i in 0..length {
        let mut value = CommonFrameWithJSLinkage::get_parameter(frame as *const CommonFrameWithJSLinkage, i as i32);
        if is_the_hole_object(value) {
            // Generators currently use holes as dummy arguments when resuming.  We
            // must not leak those.
            TaggedObject::assign(&raw mut value, ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
        }
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i,
            value,
            DEFAULT_MODE,
        );
    }
    JSObject::set_elements(
        arguments.arrow().arrow(),
        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(array.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // For optimized functions, the frame arguments may be outdated, so we should
    // update them with the deopt info, while keeping the length and extra
    // arguments from the actual frame.
    if code_kind_can_deoptimize(Code::kind(StackFrame::lookup_code(frame as *const StackFrame).arrow())) && length > 0 {
        let arguments_from_deopt_info =
            DirectHandle::<JSObject>::from_handle(self::arguments_from_deopt_info(frame, function_index));
        let elements_from_deopt_info = DirectHandle::<FixedArray>::with_object(
            cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(JSObject::elements(
                arguments_from_deopt_info.arrow().arrow().arrow(),
            )),
            isolate,
        );
        let common_length = length.min(*SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            elements_from_deopt_info.arrow().arrow().arrow() as *const FixedArrayBase,
        )));
        for i in 0..common_length {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                <TaggedArrayBase<FixedArray, Object>>::get(
                    elements_from_deopt_info.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                DEFAULT_MODE,
            );
        }
    }
    // Return the freshly allocated arguments object.
    arguments
}

impl Accessors {
    /// Accessor function called directly from the runtime system. Returns the
    /// newly materialized arguments object for the given {frame}. Note that for
    /// optimized frames it is possible to specify an {inlined_jsframe_index}.
    pub unsafe fn function_get_arguments(frame: *mut JavaScriptFrame, inlined_jsframe_index: i32) -> Handle<JSObject> {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        let requested_frame_fp = StackFrame::fp(frame as *const StackFrame);
        // Forward a frame iterator to the requested frame. This is needed because we
        // potentially need for advance it to the inlined arguments frame later.
        {
            rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
            while !JavaScriptStackFrameIterator::done(it) {
                'next: {
                    if StackFrame::fp(JavaScriptStackFrameIterator::frame(it) as *const StackFrame)
                        != requested_frame_fp
                    {
                        break 'next;
                    }
                    return get_frame_arguments(isolate, it, inlined_jsframe_index);
                }
                JavaScriptStackFrameIterator::advance(it);
            }
        }
        // Requested frame not found.
        unreachable!()
    }
}

#[inline]
pub unsafe fn allow_access_to_function(current_context: Tagged<Context>, function: Tagged<JSFunction>) -> bool {
    NativeContext::has_same_security_token_as(
        Context::native_context(current_context.arrow()).arrow(),
        Context::native_context(JSFunction::context(function.arrow()).arrow()),
    )
}

impl Accessors {
    /// Used to implement legacy .arguments and .caller.
    ///
    /// TODO(https://crbug.com/414525205): Move these out of accessors.
    pub unsafe fn get_legacy_function_arguments(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
    ) -> DirectHandle<Object> {
        let null_value = DirectHandle::<Object>::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        // Don't return arguments from another security context.
        if !allow_access_to_function(Isolate::context(isolate), function.deref()) {
            return null_value;
        }
        if !SharedFunctionInfo::native(JSFunction::shared(function.arrow().arrow().arrow()).arrow()) {
            // Find the top invocation of the function by traversing frames.
            {
                rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
                while !JavaScriptStackFrameIterator::done(it) {
                    {
                        let frame = JavaScriptStackFrameIterator::frame(it);
                        rt::local!(summaries, FrameSummaries);
                        CommonFrameWithJSLinkage::dyn_summarize(
                            summaries,
                            frame as *const CommonFrameWithJSLinkage,
                            AllowAllocation::new(true),
                        );
                        let _summaries = rt::guard(summaries);
                        let mut i = FrameSummaries::size(summaries).wrapping_sub(1);
                        while i >= 0 {
                            let frame_function =
                                DirectHandle::<JSFunction>::from_handle(JavaScriptFrameSummary::function(
                                    FrameSummary::as_java_script(<SmallVector<FrameSummary, 3>>::index_mut(
                                        &raw mut (*summaries).frames,
                                        i as usize,
                                    )),
                                ));
                            // Don't cross origins boundary we are not allowed to access.
                            if !allow_access_to_function(Isolate::context(isolate), frame_function.deref()) {
                                return null_value;
                            }
                            if frame_function.deref().base.base.eq(function.deref().base.base) {
                                return DirectHandle::from_handle_js_object(get_frame_arguments(isolate, it, i));
                            }
                            i -= 1;
                        }
                    }
                    JavaScriptStackFrameIterator::advance(it);
                }
            }
        }
        null_value
    }
}

//
// Accessors::FunctionCaller

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameFunctionIterator {
    pub isolate: *mut Isolate,
    pub function: DirectHandle<JSFunction>,
    pub frame_iterator: JavaScriptStackFrameIterator,
    pub summaries: FrameSummaries,
    pub inlined_frame_index: i32,
}

impl FrameFunctionIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FrameSummaries::destroy(&raw mut (*this).summaries); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).function = DirectHandle::<JSFunction>::new();
        JavaScriptStackFrameIterator::construct(&raw mut (*this).frame_iterator, isolate);
        FrameSummaries::construct(&raw mut (*this).summaries);
        (*this).inlined_frame_index = -1;
        Self::get_frames(this);
    }

    /// Iterate through functions until the first occurrence of 'function'.
    /// Returns true if one is found, and false if the iterator ends before.
    #[inline]
    pub unsafe fn find(this: *mut Self, function: DirectHandle<JSFunction>) -> bool {
        loop {
            if !Self::next(this).to_handle(&raw mut (*this).function) {
                return false;
            }
            if (*this).function.is_identical_to_direct_handle::<JSFunction>(function) {
                break;
            }
        }
        true
    }

    /// Iterate through functions, at least one step, until the first candidate
    /// is found that is not toplevel and either user-provided JavaScript or
    /// "native" (not defined in user-provided scripts, but directly exposed).
    /// Returns true if one is found, and false if the iterator ends before.
    #[inline]
    pub unsafe fn find_next_non_top_level_native_or_user_java_script(this: *mut Self) -> bool {
        loop {
            if !Self::next(this).to_handle(&raw mut (*this).function) {
                return false;
            }
            if !(SharedFunctionInfo::is_toplevel(JSFunction::shared((*this).function.arrow().arrow().arrow()).arrow())
                || (!SharedFunctionInfo::native(JSFunction::shared((*this).function.arrow().arrow().arrow()).arrow())
                    && !SharedFunctionInfo::is_user_java_script(
                        JSFunction::shared((*this).function.arrow().arrow().arrow()).arrow(),
                    )))
            {
                break;
            }
        }
        true
    }

    /// In case of inlined frames the function could have been materialized from
    /// deoptimization information. If that is the case we need to make sure that
    /// subsequent call will see the same function, since we are about to hand out
    /// the value to JavaScript. Make sure to store the materialized value and
    /// trigger a deoptimization of the underlying frame.
    #[inline]
    pub unsafe fn materialize_function(this: *mut Self) -> DirectHandle<JSFunction> {
        if (*this).inlined_frame_index == 0 {
            return (*this).function;
        }
        let frame = JavaScriptStackFrameIterator::frame(&raw const (*this).frame_iterator);
        rt::object!(translated_values = TranslatedState::construct_with_frame(frame));
        TranslatedState::prepare(translated_values, StackFrame::fp(frame as *const StackFrame));
        let translated_frame =
            TranslatedState::get_frame_from_js_frame_index(translated_values, (*this).inlined_frame_index);
        let mut iter = TranslatedFrame::begin(translated_frame);
        // First value is the function.
        let should_deoptimize =
            TranslatedValue::is_materialized_object(TranslatedFrameIterator::arrow_mut(&raw mut iter));
        let value = DirectHandle::<Object>::from_handle(TranslatedValue::get_value(
            TranslatedFrameIterator::arrow_mut(&raw mut iter),
        ));
        if should_deoptimize {
            TranslatedState::store_materialized_values_and_deopt(translated_values, frame);
        }
        cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(value)
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> MaybeDirectHandle<JSFunction> {
        loop {
            if (*this).inlined_frame_index <= 0 {
                if !JavaScriptStackFrameIterator::done(&raw const (*this).frame_iterator) {
                    JavaScriptStackFrameIterator::advance(&raw mut (*this).frame_iterator);
                    <SmallVector<FrameSummary, 3>>::clear_2(&raw mut (*this).summaries.frames);
                    (*this).inlined_frame_index = -1;
                    Self::get_frames(this);
                }
                if (*this).inlined_frame_index == -1 {
                    return MaybeDirectHandle::new();
                }
            }
            (*this).inlined_frame_index = (*this).inlined_frame_index.wrapping_sub(1);
            let next_function = DirectHandle::<JSFunction>::from_handle(JavaScriptFrameSummary::function(
                FrameSummary::as_java_script(<SmallVector<FrameSummary, 3>>::index_mut(
                    &raw mut (*this).summaries.frames,
                    (*this).inlined_frame_index as usize,
                )),
            ));
            // Don't cross origins boundary we are not allowed to access.
            if !allow_access_to_function(Isolate::context((*this).isolate), next_function.deref()) {
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::from_direct_handle(next_function);
        }
    }

    #[inline]
    pub unsafe fn get_frames(this: *mut Self) {
        if JavaScriptStackFrameIterator::done(&raw const (*this).frame_iterator) {
            return;
        }
        let frame = JavaScriptStackFrameIterator::frame(&raw const (*this).frame_iterator);
        {
            rt::temp!(t, FrameSummaries);
            CommonFrameWithJSLinkage::dyn_summarize(
                t.p(),
                frame as *const CommonFrameWithJSLinkage,
                AllowAllocation::new(true),
            );
            FrameSummaries::assign_move(&raw mut (*this).summaries, t.live());
        }
        if FrameSummaries::size(&raw const (*this).summaries) == 0 {
            // We skip method wrappers from summaries and stack traces, because
            // they are not interesting.
            return;
        }
        (*this).inlined_frame_index = FrameSummaries::size(&raw const (*this).summaries);
    }
}

impl rt::Destroy for FrameFunctionIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameFunctionIterator) { FrameFunctionIterator::destroy(this) }
}

pub unsafe fn find_caller(isolate: *mut Isolate, function: DirectHandle<JSFunction>) -> MaybeDirectHandle<JSFunction> {
    rt::object!(it = FrameFunctionIterator::construct(isolate));
    if SharedFunctionInfo::native(JSFunction::shared(function.arrow().arrow().arrow()).arrow()) {
        return MaybeDirectHandle::new();
    }
    // Find the function from the frames. Return null in case no frame
    // corresponding to the given function was found.
    if !FrameFunctionIterator::find(it, function) {
        return MaybeDirectHandle::new();
    }
    // Find previously called non-toplevel function that is also a user-land
    // JavaScript function (or the entry point into native JavaScript builtins
    // in case such a builtin was the caller).
    if !FrameFunctionIterator::find_next_non_top_level_native_or_user_java_script(it) {
        return MaybeDirectHandle::new();
    }
    // Materialize the function that the iterator is currently sitting on. Note
    // that this might trigger deoptimization in case the function was actually
    // materialized. Identity of the function must be preserved because we are
    // going to return it to JavaScript after this point.
    let caller = FrameFunctionIterator::materialize_function(it);
    // Censor if the caller is not a sloppy mode function.
    // Change from ES5, which used to throw, see:
    // https://bugs.ecmascript.org/show_bug.cgi?id=310
    if is_strict(SharedFunctionInfo::language_mode(JSFunction::shared(caller.arrow().arrow().arrow()).arrow())) {
        return MaybeDirectHandle::new();
    }
    // Don't cross origins boundary we are not allowed to access.
    if !allow_access_to_function(Isolate::context(isolate), caller.deref()) {
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::from_direct_handle(caller)
}

impl Accessors {
    pub unsafe fn get_legacy_function_caller(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
    ) -> DirectHandle<Object> {
        let maybe_caller = find_caller(isolate, function);
        let mut caller = DirectHandle::<JSFunction>::new();
        // We don't support caller access with correctness fuzzing.
        let result: DirectHandle<Object> =
            if !V8_FLAGS.correctness_fuzzer_suppressions.to_bool() && maybe_caller.to_handle(&raw mut caller) {
                DirectHandle::<Object>::from_direct_handle_js_function(caller)
            } else {
                DirectHandle::<Object>::from_handle_null(FactoryBase::<Factory>::null_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            };
        result
    }

    //
    // Accessors::BoundFunctionLength

    pub unsafe fn bound_function_length_getter(
        name: Local<v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSBoundFunction>, JSBoundFunction, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                &PropertyCallbackInfo::<Value>::holder(info),
            )),
        );
        let mut length: u32 = 0;
        if !Maybe::<u32>::to(&JSBoundFunction::get_length(isolate, function), &raw mut length) {
            return;
        }
        ReturnValue::<Value>::set_u32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), length);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn bound_function_length_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::bound_function_length_getter(rt::same_bytes(p0), p1)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_bound_function_length_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::bound_function_length_getter_plain),
            Some(Self::reconfigure_to_data_property_plain),
        )
    }

    //
    // Accessors::BoundFunctionName

    pub unsafe fn bound_function_name_getter(
        name: Local<v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSBoundFunction>, JSBoundFunction, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                &PropertyCallbackInfo::<Value>::holder(info),
            )),
        );
        let mut result = DirectHandle::<Object>::new();
        if !JSBoundFunction::get_name(isolate, function).to_handle_direct_handle_2::<Object>(&raw mut result) {
            return;
        }
        ReturnValue::<Value>::set_local::<Value>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            Utils::to_local_object(result),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn bound_function_name_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::bound_function_name_getter(rt::same_bytes(p0), p1)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_bound_function_name_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::bound_function_name_getter_plain),
            Some(Self::reconfigure_to_data_property_plain),
        )
    }

    //
    // Accessors::WrappedFunctionLength

    pub unsafe fn wrapped_function_length_getter(
        name: Local<v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSWrappedFunction>, JSWrappedFunction, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                &PropertyCallbackInfo::<Value>::holder(info),
            )),
        );
        let mut length: u32 = 0;
        if !Maybe::<u32>::to(&JSWrappedFunction::get_length(isolate, function), &raw mut length) {
            return;
        }
        ReturnValue::<Value>::set_u32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), length);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wrapped_function_length_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::wrapped_function_length_getter(rt::same_bytes(p0), p1)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_wrapped_function_length_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::wrapped_function_length_getter_plain),
            Some(Self::reconfigure_to_data_property_plain),
        )
    }

    //
    // Accessors::InstantiateLazyFunction

    pub unsafe fn instantiate_lazy_closure_getter(
        name: Local<v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
            &PropertyCallbackInfo::<Value>::holder(info),
        ));
        let property_name = Utils::open_direct_handle_name(Local::<v8_primitive::Name>::deref(&raw const name));
        let mut infos = <Tagged<PrototypeSharedClosureInfo>>::new();
        if !Map::try_get_prototype_shared_closure_info(
            HeapObject::map(holder.arrow().arrow().arrow() as *const HeapObject).arrow(),
            &raw mut infos,
        ) {
            unreachable!();
        }
        let description = DirectHandle::<ObjectBoilerplateDescription>::with_object(
            PrototypeSharedClosureInfo::boilerplate_description(infos.arrow()),
            isolate,
        );
        let mut sfi = DirectHandle::<SharedFunctionInfo>::new();
        let mut found = false;
        let properties_count =
            ObjectBoilerplateDescription::boilerplate_properties_count(description.arrow().arrow().arrow());
        for i in 0..properties_count {
            if ObjectBoilerplateDescription::name(description.arrow().arrow().arrow(), i)
                .base
                .base
                .eq(property_name.deref().base.base)
            {
                let value = ObjectBoilerplateDescription::value(description.arrow().arrow().arrow(), i);
                sfi = direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                    cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(value),
                    isolate,
                );
                found = true;
                break;
            }
        }
        check!(found, c"found");
        let feedback_cell = DirectHandle::<FeedbackCell>::with_object(
            <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::get_2(
                PrototypeSharedClosureInfo::closure_feedback_cell_array(infos.arrow()).arrow()
                    as *const TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>,
                SharedFunctionInfo::feedback_slot(sfi.arrow().arrow().arrow()) as u32,
            ),
            isolate,
        );
        let value: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    sfi,
                    direct_handle_tagged::<Tagged<Context>, Context>(
                        PrototypeSharedClosureInfo::context(infos.arrow()),
                        isolate
                    )
                )
            );
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_allocation_type(
                JSFunctionBuilder::set_feedback_cell(t, feedback_cell),
                AllocationType::Young,
            )))
        };
        ReturnValue::<Value>::set_local::<Function>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            Utils::to_local_js_function(value),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn instantiate_lazy_closure_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::instantiate_lazy_closure_getter(rt::same_bytes(p0), p1)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_instantiate_lazy_closure_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        let info = Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::instantiate_lazy_closure_getter_plain),
            None,
        );
        AccessorInfo::set_getter_side_effect_type(info.arrow().arrow().arrow(), SideEffectType::HasNoSideEffect);
        AccessorInfo::set_replace_on_access(info.arrow().arrow().arrow(), true);
        info
    }

    //
    // Accessors::ValueUnavailable

    pub unsafe fn value_unavailable_getter(name: Local<v8_primitive::Name>, info: *const PropertyCallbackInfo<Value>) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_reference_error_with_args::<DirectHandle<Name>, Name>(
                    Isolate::factory(isolate),
                    MessageTemplate::AccessedUnavailableVariable,
                    Utils::open_direct_handle_name(Local::<v8_primitive::Name>::deref(&raw const name)),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn value_unavailable_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::value_unavailable_getter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn value_unavailable_setter(
        name: Local<v8_primitive::Name>,
        val: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_reference_error_with_args::<DirectHandle<Name>, Name>(
                    Isolate::factory(isolate),
                    MessageTemplate::AccessedUnavailableVariable,
                    Utils::open_direct_handle_name(Local::<v8_primitive::Name>::deref(&raw const name)),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn value_unavailable_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::value_unavailable_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_value_unavailable_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::value_unavailable_getter_plain),
            Some(Self::value_unavailable_setter_plain),
        )
    }

    //
    // Accessors::WrappedFunctionName

    pub unsafe fn wrapped_function_name_getter(
        name: Local<v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSWrappedFunction>, JSWrappedFunction, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                &PropertyCallbackInfo::<Value>::holder(info),
            )),
        );
        let mut result = DirectHandle::<Object>::new();
        if !JSWrappedFunction::get_name(isolate, function).to_handle_direct_handle_2::<Object>(&raw mut result) {
            return;
        }
        ReturnValue::<Value>::set_local::<Value>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            Utils::to_local_object(result),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wrapped_function_name_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::wrapped_function_name_getter(rt::same_bytes(p0), p1)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_wrapped_function_name_info(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Some(Self::wrapped_function_name_getter_plain),
            Some(Self::reconfigure_to_data_property_plain),
        )
    }

    //
    // Accessors::ErrorStack

    pub unsafe fn error_stack_getter(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut formatted_stack = DirectHandle::<Object>::from_handle_undefined(
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        let maybe_error_object = Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
            &FunctionCallbackInfo::<Value>::this_(info),
        ));
        if is_js_object_heap_object(maybe_error_object.deref().base) {
            if !ErrorUtils::get_formatted_stack(
                isolate,
                cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(maybe_error_object),
            )
            .to_handle(&raw mut formatted_stack)
            {
                return;
            }
        }
        let result = Utils::to_local_object(formatted_stack);
        check!(Data::is_value(Local::<Value>::arrow(&raw const result) as *const Data), c"result->IsValue()");
        ReturnValue::<Value>::set_local::<Value>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), result);
    }

    pub unsafe fn error_stack_setter(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let maybe_error_object = Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
            &FunctionCallbackInfo::<Value>::this_(info),
        ));
        if is_js_object_heap_object(maybe_error_object.deref().base) {
            let value = FunctionCallbackInfo::<Value>::index(info, 0);
            ErrorUtils::set_formatted_stack(
                isolate,
                cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(maybe_error_object),
                cast::<DirectHandle<Object>, DirectHandle<JSAny>, JSAny, Object>(Utils::open_direct_handle_data(
                    Local::<Value>::deref(&raw const value) as *const Data,
                )),
            );
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/builtins/accessors.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
