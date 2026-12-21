// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/accessors.cc, src/builtins/accessors.h

use crate::instance_types;
use crate::include::v8_primitive;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::Boolean;
use crate::include::v8_value::Value;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, fatal, unreachable, v8_fatal};
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::common::globals::{AllocationHint, AllocationType, is_strict};
use crate::src::common::message_template::MessageTemplate;
use crate::src::deoptimizer::translated_state::TranslatedState;
use crate::src::execution::frames::{FrameSummaries, JavaScriptFrame, JavaScriptStackFrameIterator};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::ErrorUtils;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::cast;
use crate::src::objects::code_kind::code_kind_can_deoptimize;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::field_index::{FieldIndex, FieldIndexEncoding};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::is_js_object_heap_object;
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
use rt::{Place as _, Ptr, Text as _};

// Accessors contains all predefined proxy accessors.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Accessors {
    pub _empty: u8,
}

impl Accessors {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn reconfigure_to_data_property_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::reconfigure_to_data_property(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn error_stack_getter_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::error_stack_getter(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn error_stack_setter_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::error_stack_setter(Ptr::new(p0))
    }

    pub const ACCESSOR_INFO_COUNT: i32 = 13;

    pub const ACCESSOR_GETTER_COUNT: i32 = 0;

    pub const ACCESSOR_SETTER_COUNT: i32 = 5;

    pub const ACCESSOR_CALLBACK_COUNT: i32 = 2;

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_accessor(
        isolate: Ptr<Isolate>,
        mut name_for_cpu_profiler: DirectHandle<Name>,
        getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
        mut setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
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
            setter = Some(Self::reconfigure_to_data_property_plain);
        }
        raw.set_setter(IsolateForSandbox::from_isolate(isolate), rt::fn_address(setter));
        info
    }
}

#[inline(always)]
pub unsafe fn check_for_name(
    isolate: Ptr<Isolate>,
    name: DirectHandle<Name>,
    property_name: DirectHandle<String>,
    offset: i32,
    encoding: FieldIndexEncoding,
    index: Ptr<FieldIndex>,
) -> bool {
    if Name::equals_isolate(isolate, name, DirectHandle::from_direct_handle(property_name)) {
        *index.m() = FieldIndex::for_in_object_offset(offset, encoding);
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
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        name: DirectHandle<Name>,
        index: Ptr<FieldIndex>,
        fake_descriptor_index: Ptr<InternalIndex>,
    ) -> bool {
        if map.is_dictionary_map() {
            // There are not descriptors in a dictionary mode map.
            return false;
        }
        match map.instance_type() {
            instance_types::JS_ARRAY_TYPE => {
                if !fake_descriptor_index.is_null() {
                    *fake_descriptor_index.m() =
                        InternalIndex::new(LoadHandler::ARRAY_LENGTH_FIELD_DESCRIPTOR_INDEX as usize);
                }
                check_for_name(
                    isolate,
                    name,
                    DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
                    offset_of!(JSArray, length) as i32,
                    FieldIndexEncoding::Tagged,
                    index,
                )
            }
            // DCHECK_IMPLIES(InstanceTypeChecker::IsString(map->instance_type()), !Name::Equals(isolate, name,
            //     isolate->factory()->length_string()));
            _ => false,
        }
    }

    pub unsafe fn replace_accessor_with_data_property(
        isolate: Ptr<Isolate>,
        holder: DirectHandle<JSObject>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Object> {
        rt::local!(it, LookupIterator);
        {
            rt::local!(t, PropertyKey);
            it.construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_object(holder),
                *{
                    t.construct_direct_handle(isolate, name);
                    t
                },
                DirectHandle::from_direct_handle_js_object(holder),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR,
            );
        }
        // Skip any access checks we might hit. This accessor should never hit in a
        // situation where the caller does not have access.
        while matches!(it.state(), LookupIteratorState::ACCESS_CHECK) {
            check!(it.has_access(), c"it.HasAccess()");
            it.next();
        }
        // DCHECK(holder.is_identical_to(it.get_holder<JSObject>()) || (is_js_global_proxy(*holder) &&
        //     holder->map()->prototype() == *it.get_holder<JSObject>()));
        let _cmp = matches!(it.state(), LookupIteratorState::ACCESSOR);
        rt::check!(_cmp, v8_fatal, c"LookupIterator::ACCESSOR == it.state()");
        it.reconfigure_data_property(value, it.property_attributes());
        MaybeDirectHandle::from_direct_handle_2(value)
    }

    ///
    /// Accessors::reconfigure_to_data_property
    pub unsafe fn reconfigure_to_data_property(
        key: Local<v8_primitive::Name>,
        val: Local<Value>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(
            info.holder().deref(),
        ));
        let name = Utils::open_direct_handle_name(key.deref());
        let value = Utils::open_direct_handle_data(val.deref().cast());
        let result = Self::replace_accessor_with_data_property(isolate, holder, name, value);
        if !result.is_null() {
            Ptr::to(&mut info.get_return_value()).set_bool(true);
        }
    }

    //
    // Accessors::ArgumentsIterator

    pub unsafe fn arguments_iterator_getter(name: Local<v8_primitive::Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let result = TaggedObject::from_tagged_impl(isolate.native_context().array_values_iterator().base.base);
        Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_object(
            DirectHandle::<Object, Handle<Object>>::with_object_object(result, isolate),
        ));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn arguments_iterator_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::arguments_iterator_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_arguments_iterator_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        let name = <DirectHandle<Name>>::from_handle_symbol(isolate.factory().iterator_symbol());
        Self::make_accessor(isolate, name, Some(Self::arguments_iterator_getter_plain), None)
    }

    //
    // Accessors::array_length

    pub unsafe fn array_length_getter(name: Local<v8_primitive::Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = cast::<JSArray, JSReceiver, _, Tagged<JSArray>>(
            Utils::open_direct_handle_object(info.holder().deref()).deref(),
        );
        let result = holder.length().base;
        Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_object(
            DirectHandle::<Object, Handle<Object>>::with_object_object(result, isolate),
        ));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn array_length_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::array_length_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn array_length_setter(
        name: Local<v8_primitive::Name>,
        val: Local<Value>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        // DCHECK(Object::SameValue(*Utils::OpenDirectHandle(*name), ReadOnlyRoots(isolate).length_string()));
        let object = Utils::open_direct_handle_object(info.holder().deref());
        let array = cast::<JSArray, JSReceiver, _, DirectHandle<JSArray>>(object);
        let length_obj = Utils::open_direct_handle_data(val.deref().cast());
        let was_readonly = JSArray::has_read_only_length(array);
        let mut length: u32 = 0;
        if !JSArray::anything_to_array_length(isolate, length_obj, length.p()) {
            return;
        }
        if !was_readonly && JSArray::has_read_only_length(array) {
            // anything_to_array_length() may have called setter re-entrantly and modified
            // its property descriptor. Don't perform this check if "length" was
            // previously readonly, as this may have been called during
            // define_own_property_ignore_attributes().
            if length as f64 == Object::number_value(array.length()) {
                Ptr::to(&mut info.get_return_value()).set_bool(true);
            } else if info.should_throw_on_error::<{ PropertyCallbackInfo::<Boolean>::SHOULD_THROW_ON_ERROR_INDEX }>() {
                let factory = isolate.factory();
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        factory
                            .new_type_error_with_3_args_name_js_receiver(
                                MessageTemplate::StrictReadOnlyProperty,
                                Utils::open_direct_handle_name(name.deref()),
                                Object::type_of(isolate, DirectHandle::from_direct_handle_js_receiver(object)),
                                object,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
            } else {
                Ptr::to(&mut info.get_return_value()).set_bool(false);
            }
            return;
        }
        if JSArray::set_length_isolate(isolate, array, length).is_nothing() {
            // TODO(victorgomes): AccessorNameBooleanSetterCallback does not handle
            // exceptions.
            fatal!(c"Fatal JavaScript invalid array length %u".p(), length);
        }
        let mut actual_new_len: u32 = 0;
        check!(
            Object::to_array_length(array.length().base, actual_new_len.p()),
            c"Object::ToArrayLength(array->length(), &actual_new_len)"
        );
        // Fail if there were non-deletable elements.
        if actual_new_len != length {
            if info.should_throw_on_error::<{ PropertyCallbackInfo::<Boolean>::SHOULD_THROW_ON_ERROR_INDEX }>() {
                let factory = isolate.factory();
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        factory
                            .new_type_error_with_2_args_js_array(
                                MessageTemplate::StrictCannotDeleteProperty,
                                factory.new_number_from_uint_young(actual_new_len.wrapping_sub(1)),
                                array,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
            } else {
                Ptr::to(&mut info.get_return_value()).set_bool(false);
            }
        } else {
            Ptr::to(&mut info.get_return_value()).set_bool(true);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn array_length_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::array_length_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_array_length_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            Some(Self::array_length_getter_plain),
            Some(Self::array_length_setter_plain),
        )
    }

    //
    // Accessors::ModuleNamespaceEntry

    pub unsafe fn module_namespace_entry_getter(
        name: Local<v8_primitive::Name>,
        info: Ptr<PropertyCallbackInfo<Value>>,
    ) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = cast::<JSModuleNamespace, JSReceiver, _, Tagged<JSModuleNamespace>>(
            Utils::open_direct_handle_object(info.holder().deref()).deref(),
        );
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if holder
            .get_export(isolate, cast::<String, Name, _, _>(Utils::open_direct_handle_name(name.deref())))
            .to_handle_direct_handle_ptr(result.p())
        {
            Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_object(result));
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn module_namespace_entry_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::module_namespace_entry_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn module_namespace_entry_setter(
        name: Local<v8_primitive::Name>,
        val: Local<Value>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let factory = isolate.factory();
        let holder = cast::<JSModuleNamespace, JSReceiver, _, DirectHandle<JSModuleNamespace>>(
            Utils::open_direct_handle_object(info.holder().deref()),
        );
        if info.should_throw_on_error::<{ PropertyCallbackInfo::<Boolean>::SHOULD_THROW_ON_ERROR_INDEX }>() {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    factory
                        .new_type_error_with_3_args_name_js_module_namespace(
                            MessageTemplate::StrictReadOnlyProperty,
                            Utils::open_direct_handle_name(name.deref()),
                            Object::type_of(isolate, DirectHandle::from_direct_handle_js_module_namespace(holder)),
                            holder,
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
        } else {
            Ptr::to(&mut info.get_return_value()).set_bool(false);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn module_namespace_entry_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::module_namespace_entry_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_module_namespace_entry_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
            Some(Self::module_namespace_entry_getter_plain),
            Some(Self::module_namespace_entry_setter_plain),
        )
    }

    //
    // Accessors::StringLength

    pub unsafe fn string_length_getter(name: Local<v8_primitive::Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        info.get_isolate();
        let value = cast::<JSPrimitiveWrapper, JSReceiver, _, Tagged<JSPrimitiveWrapper>>(
            Utils::open_direct_handle_object(info.holder().deref()).deref(),
        )
        .value()
        .base;
        let length = cast::<String, Object, _, Tagged<String>>(value).length() as i32;
        Ptr::to(&mut info.get_return_value()).set_i32(length);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn string_length_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::string_length_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_string_length_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            Some(Self::string_length_getter_plain),
            None,
        )
    }

    //
    // Accessors::FunctionPrototype

    pub unsafe fn function_prototype_getter(name: Local<v8_primitive::Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_object(
            info.holder().deref(),
        ));
        // DCHECK(function->has_prototype_property());
        let result = JSFunction::get_function_prototype(isolate, function);
        Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_object(result));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn function_prototype_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::function_prototype_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn function_prototype_setter(
        name: Local<v8_primitive::Name>,
        val: Local<Value>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value = Utils::open_direct_handle_data(val.deref().cast());
        let object = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_object(
            info.holder().deref(),
        ));
        // DCHECK(object->has_prototype_property());
        JSFunction::set_prototype(isolate, object, value);
        Ptr::to(&mut info.get_return_value()).set_bool(true);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn function_prototype_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::function_prototype_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_function_prototype_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().prototype_string()),
            Some(Self::function_prototype_getter_plain),
            Some(Self::function_prototype_setter_plain),
        )
    }

    //
    // Accessors::FunctionLength

    pub unsafe fn function_length_getter(name: Local<v8_primitive::Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        info.get_isolate();
        let function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_object(
            info.holder().deref(),
        ));
        let length = function.length();
        Ptr::to(&mut info.get_return_value()).set_u32(length);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn function_length_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::function_length_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_function_length_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            Some(Self::function_length_getter_plain),
            Some(Self::reconfigure_to_data_property_plain),
        )
    }

    //
    // Accessors::function_name

    pub unsafe fn function_name_getter(name: Local<v8_primitive::Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_object(
            info.holder().deref(),
        ));
        let result =
            DirectHandle::<Object, Handle<Object>>::from_handle_string(JSFunction::get_name(isolate, function));
        Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_object(result));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn function_name_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::function_name_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_function_name_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().name_string()),
            Some(Self::function_name_getter_plain),
            Some(Self::reconfigure_to_data_property_plain),
        )
    }
}

//
// Accessors::FunctionArguments

pub unsafe fn arguments_from_deopt_info(frame: Ptr<JavaScriptFrame>, inlined_frame_index: i32) -> Handle_2<JSObject> {
    let isolate = frame.isolate();
    let factory = isolate.factory();
    rt::object!(translated_values = TranslatedState::construct_with_frame(frame));
    translated_values.prepare(frame.fp());
    let mut argument_count: i32 = 0;
    let translated_frame =
        translated_values.get_arguments_info_from_js_frame_index(inlined_frame_index, argument_count.p());
    let iter = translated_frame.begin();
    // Materialize the function.
    let mut should_deoptimize = iter.arrow_mut().is_materialized_object();
    let function = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
        iter.arrow_mut().get_value(),
    ));
    iter.post_inc(0);
    // Skip the receiver.
    iter.post_inc(0);
    argument_count = argument_count.wrapping_sub(1);
    let arguments = factory.new_arguments_object(function, argument_count);
    let array = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
        argument_count as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut i: i32 = 0;
    while i < argument_count {
        // If we materialize any object, we should deoptimize the frame because we
        // might alias an object that was eliminated by escape analysis.
        should_deoptimize = should_deoptimize || iter.arrow_mut().is_materialized_object();
        let value = DirectHandle::<Object, Handle<Object>>::from_handle(iter.arrow_mut().get_value());
        array.set_value(i as u32, value.deref_object(), DEFAULT_MODE);
        iter.post_inc(0);
        i += 1;
    }
    arguments.set_elements(Tagged::from_tagged(array.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    if should_deoptimize {
        translated_values.store_materialized_values_and_deopt(frame);
    }
    // Return the freshly allocated arguments object.
    arguments
}

pub unsafe fn get_frame_arguments(
    isolate: Ptr<Isolate>,
    it: Ptr<JavaScriptStackFrameIterator>,
    function_index: i32,
) -> Handle_2<JSObject> {
    let frame = it.frame();
    if function_index > 0 {
        // The function in question was inlined.  Inlined functions have the
        // correct number of arguments and no allocated arguments object, so
        // we can construct a fresh one by interpreting the function's
        // deoptimization input data.
        return self::arguments_from_deopt_info(frame, function_index);
    }
    // Construct an arguments object mirror for the right frame and the underlying
    // function.
    let length = frame.get_actual_argument_count();
    let function = <DirectHandle<JSFunction>>::with_object(frame.function(), isolate);
    let arguments = isolate.factory().new_arguments_object(function, length as i32);
    let array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        length,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    // Copy the parameters to the arguments object.
    // DCHECK_EQ(array->ulength().value(), length);
    for i in 0..length {
        let value = frame.get_parameter(i as i32);
        if is_the_hole_object(value) {
            // Generators currently use holes as dummy arguments when resuming.  We
            // must not leak those.
            // DCHECK(is_resumable_function(function->shared()->kind()));
            value.assign(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
        }
        array.set_value(i, value, DEFAULT_MODE);
    }
    arguments.set_elements(Tagged::from_tagged(array.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    // For optimized functions, the frame arguments may be outdated, so we should
    // update them with the deopt info, while keeping the length and extra
    // arguments from the actual frame.
    if code_kind_can_deoptimize(frame.lookup_code().kind()) && length > 0 {
        let arguments_from_deopt_info =
            <DirectHandle<JSObject>>::from_handle(self::arguments_from_deopt_info(frame, function_index));
        let elements_from_deopt_info = <DirectHandle<FixedArray>>::with_object(
            cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(arguments_from_deopt_info.elements()),
            isolate,
        );
        let common_length = length.min(*Ptr::to(&mut elements_from_deopt_info.ulength()).value_move());
        for i in 0..common_length {
            array.set_value(i, elements_from_deopt_info.get(i), DEFAULT_MODE);
        }
    }
    // Return the freshly allocated arguments object.
    arguments
}

impl Accessors {
    /// Accessor function called directly from the runtime system. Returns the
    /// newly materialized arguments object for the given {frame}. Note that for
    /// optimized frames it is possible to specify an {inlined_jsframe_index}.
    pub unsafe fn function_get_arguments(
        frame: Ptr<JavaScriptFrame>,
        inlined_jsframe_index: i32,
    ) -> Handle_2<JSObject> {
        let isolate = frame.isolate();
        let requested_frame_fp = frame.fp();
        // Forward a frame iterator to the requested frame. This is needed because we
        // potentially need for advance it to the inlined arguments frame later.
        {
            rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
            while !it.done() {
                'next: {
                    if it.frame().fp() != requested_frame_fp {
                        break 'next;
                    }
                    return get_frame_arguments(isolate, it, inlined_jsframe_index);
                }
                it.advance();
            }
        }
        // Requested frame not found.
        unreachable!()
    }
}

#[inline]
pub unsafe fn allow_access_to_function(current_context: Tagged<Context>, function: Tagged<JSFunction>) -> bool {
    current_context.native_context().has_same_security_token_as(function.context().native_context())
}

impl Accessors {
    /// Used to implement legacy .arguments and .caller.
    ///
    /// TODO(https://crbug.com/414525205): Move these out of accessors.
    pub unsafe fn get_legacy_function_arguments(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
    ) -> DirectHandle<Object, Handle<Object>> {
        let null_value = DirectHandle::<Object, Handle<Object>>::from_handle_null(isolate.factory().null_value());
        // Don't return arguments from another security context.
        if !allow_access_to_function(isolate.context(), function.deref()) {
            return null_value;
        }
        if !function.shared().native() {
            // Find the top invocation of the function by traversing frames.
            rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
            while !it.done() {
                {
                    let frame = it.frame();
                    rt::local!(summaries, FrameSummaries);
                    frame.dyn_summarize(summaries, AllowAllocation::new(true));
                    let _summaries = rt::guard(summaries);
                    let mut i = summaries.size().wrapping_sub(1);
                    while i >= 0 {
                        let frame_function = <DirectHandle<JSFunction>>::from_handle(
                            summaries.frames.index_mut(i as usize).as_java_script().function(),
                        );
                        // Don't cross origins boundary we are not allowed to access.
                        if !allow_access_to_function(isolate.context(), frame_function.deref()) {
                            return null_value;
                        }
                        if frame_function.deref().base.base.eq(function.deref().base.base) {
                            return DirectHandle::from_handle_js_object(get_frame_arguments(isolate, it, i));
                        }
                        i -= 1;
                    }
                }
                it.advance();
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
    pub isolate: Ptr<Isolate>,
    pub function: DirectHandle<JSFunction>,
    pub frame_iterator: JavaScriptStackFrameIterator,
    pub summaries: FrameSummaries,
    pub inlined_frame_index: i32,
}

impl FrameFunctionIterator {
    #[inline]
    pub unsafe fn destroy(&self) { self.summaries.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().function = <DirectHandle<JSFunction>>::new();
        self.frame_iterator.construct(isolate);
        self.summaries.construct();
        self.m().inlined_frame_index = -1;
        self.get_frames();
    }

    /// Iterate through functions until the first occurrence of 'function'.
    /// Returns true if one is found, and false if the iterator ends before.
    #[inline]
    pub unsafe fn find(&self, function: DirectHandle<JSFunction>) -> bool {
        loop {
            if !self.next().to_handle(self.function.p()) {
                return false;
            }
            if self.function.is_identical_to_direct_handle(function) {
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
    pub unsafe fn find_next_non_top_level_native_or_user_java_script(&self) -> bool {
        loop {
            if !self.next().to_handle(self.function.p()) {
                return false;
            }
            if !(self.function.shared().is_toplevel()
                || (!self.function.shared().native() && !self.function.shared().is_user_java_script()))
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
    pub unsafe fn materialize_function(&self) -> DirectHandle<JSFunction> {
        if self.inlined_frame_index == 0 {
            return self.function;
        }
        let frame = self.frame_iterator.frame();
        rt::object!(translated_values = TranslatedState::construct_with_frame(frame));
        translated_values.prepare(frame.fp());
        let translated_frame = translated_values.get_frame_from_js_frame_index(self.inlined_frame_index);
        let iter = translated_frame.begin();
        // First value is the function.
        let should_deoptimize = iter.arrow_mut().is_materialized_object();
        let value = DirectHandle::<Object, Handle<Object>>::from_handle(iter.arrow_mut().get_value());
        if should_deoptimize {
            translated_values.store_materialized_values_and_deopt(frame);
        }
        cast::<JSFunction, Object, _, _>(value)
    }

    #[inline]
    pub unsafe fn next(&self) -> MaybeDirectHandle<JSFunction> {
        loop {
            if self.inlined_frame_index <= 0 {
                if !self.frame_iterator.done() {
                    self.frame_iterator.advance();
                    self.summaries.frames.clear_2();
                    self.m().inlined_frame_index = -1;
                    self.get_frames();
                }
                if self.inlined_frame_index == -1 {
                    return MaybeDirectHandle::new();
                }
            }
            self.m().inlined_frame_index = self.inlined_frame_index.wrapping_sub(1);
            let next_function = <DirectHandle<JSFunction>>::from_handle(
                self.summaries.frames.index_mut(self.inlined_frame_index as usize).as_java_script().function(),
            );
            // Don't cross origins boundary we are not allowed to access.
            if !allow_access_to_function(self.isolate.context(), next_function.deref()) {
                return MaybeDirectHandle::new();
            }
            return MaybeDirectHandle::from_direct_handle(next_function);
        }
    }

    #[inline]
    pub unsafe fn get_frames(&self) {
        rt::dcheck!(-1 == self.inlined_frame_index);
        if self.frame_iterator.done() {
            return;
        }
        let frame = self.frame_iterator.frame();
        {
            rt::temp!(t, FrameSummaries);
            self.summaries.assign_move({
                frame.dyn_summarize(t.p(), AllowAllocation::new(true));
                t.live()
            });
        }
        if self.summaries.size() == 0 {
            // We skip method wrappers from summaries and stack traces, because
            // they are not interesting.
            // DCHECK_EQ(frame->function()->shared()->builtin_id(), Builtin::kWasmMethodWrapper);
            return;
        }
        self.m().inlined_frame_index = self.summaries.size();
        rt::dcheck!(0 < self.inlined_frame_index);
    }
}

impl rt::Destroy for FrameFunctionIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameFunctionIterator) { FrameFunctionIterator::destroy(&*this) }
}

pub unsafe fn find_caller(isolate: Ptr<Isolate>, function: DirectHandle<JSFunction>) -> MaybeDirectHandle<JSFunction> {
    rt::object!(it = FrameFunctionIterator::construct(isolate));
    if function.shared().native() {
        return MaybeDirectHandle::new();
    }
    // Find the function from the frames. Return null in case no frame
    // corresponding to the given function was found.
    if !it.find(function) {
        return MaybeDirectHandle::new();
    }
    // Find previously called non-toplevel function that is also a user-land
    // JavaScript function (or the entry point into native JavaScript builtins
    // in case such a builtin was the caller).
    if !it.find_next_non_top_level_native_or_user_java_script() {
        return MaybeDirectHandle::new();
    }
    // Materialize the function that the iterator is currently sitting on. Note
    // that this might trigger deoptimization in case the function was actually
    // materialized. Identity of the function must be preserved because we are
    // going to return it to JavaScript after this point.
    let caller = it.materialize_function();
    // Censor if the caller is not a sloppy mode function.
    // Change from ES5, which used to throw, see:
    // https://bugs.ecmascript.org/show_bug.cgi?id=310
    if is_strict(caller.shared().language_mode()) {
        return MaybeDirectHandle::new();
    }
    // Don't cross origins boundary we are not allowed to access.
    if !allow_access_to_function(isolate.context(), caller.deref()) {
        return MaybeDirectHandle::new();
    }
    MaybeDirectHandle::from_direct_handle(caller)
}

impl Accessors {
    pub unsafe fn get_legacy_function_caller(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
    ) -> DirectHandle<Object, Handle<Object>> {
        let maybe_caller = find_caller(isolate, function);
        let mut caller = <DirectHandle<JSFunction>>::new();
        // We don't support caller access with correctness fuzzing.
        let result: DirectHandle<Object, Handle<Object>> =
            if !V8_FLAGS.correctness_fuzzer_suppressions.to_value() && maybe_caller.to_handle(caller.p()) {
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(caller)
            } else {
                DirectHandle::<Object, Handle<Object>>::from_handle_null(isolate.factory().null_value())
            };
        result
    }

    //
    // Accessors::BoundFunctionLength

    pub unsafe fn bound_function_length_getter(
        name: Local<v8_primitive::Name>,
        info: Ptr<PropertyCallbackInfo<Value>>,
    ) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let function = cast::<JSBoundFunction, JSReceiver, _, DirectHandle<JSBoundFunction>>(
            Utils::open_direct_handle_object(info.holder().deref()),
        );
        let mut length: u32 = 0;
        if !JSBoundFunction::get_length(isolate, function).to(length.p()) {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_u32(length);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn bound_function_length_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::bound_function_length_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_bound_function_length_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            Some(Self::bound_function_length_getter_plain),
            Some(Self::reconfigure_to_data_property_plain),
        )
    }

    //
    // Accessors::BoundFunctionName

    pub unsafe fn bound_function_name_getter(name: Local<v8_primitive::Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = cast::<JSBoundFunction, JSReceiver, _, DirectHandle<JSBoundFunction>>(
            Utils::open_direct_handle_object(info.holder().deref()),
        );
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if !JSBoundFunction::get_name(isolate, function).to_handle_direct_handle_string(result.p()) {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_object(result));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn bound_function_name_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::bound_function_name_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_bound_function_name_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().name_string()),
            Some(Self::bound_function_name_getter_plain),
            Some(Self::reconfigure_to_data_property_plain),
        )
    }

    //
    // Accessors::WrappedFunctionLength

    pub unsafe fn wrapped_function_length_getter(
        name: Local<v8_primitive::Name>,
        info: Ptr<PropertyCallbackInfo<Value>>,
    ) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let function = cast::<JSWrappedFunction, JSReceiver, _, DirectHandle<JSWrappedFunction>>(
            Utils::open_direct_handle_object(info.holder().deref()),
        );
        let mut length: u32 = 0;
        if !JSWrappedFunction::get_length(isolate, function).to(length.p()) {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_u32(length);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wrapped_function_length_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::wrapped_function_length_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_wrapped_function_length_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().length_string()),
            Some(Self::wrapped_function_length_getter_plain),
            Some(Self::reconfigure_to_data_property_plain),
        )
    }

    //
    // Accessors::InstantiateLazyFunction

    pub unsafe fn instantiate_lazy_closure_getter(
        name: Local<v8_primitive::Name>,
        info: Ptr<PropertyCallbackInfo<Value>>,
    ) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = Utils::open_direct_handle_object(info.holder().deref());
        let property_name = Utils::open_direct_handle_name(name.deref());
        // DCHECK(holder->map()->is_prototype_map());
        let mut infos = <Tagged<PrototypeSharedClosureInfo>>::new();
        if !holder.map().try_get_prototype_shared_closure_info(infos.p()) {
            unreachable!();
        }
        let description =
            <DirectHandle<ObjectBoilerplateDescription>>::with_object(infos.boilerplate_description(), isolate);
        let mut sfi = <DirectHandle<SharedFunctionInfo>>::new();
        let mut found = false;
        let properties_count = description.boilerplate_properties_count();
        for i in 0..properties_count {
            if description.name(i).base.base.eq(property_name.deref().base.base) {
                let value = description.value(i);
                sfi = direct_handle_tagged::<SharedFunctionInfo, _, Handle_2<SharedFunctionInfo>>(
                    cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(value),
                    isolate,
                );
                found = true;
                break;
            }
        }
        check!(found, c"found");
        let feedback_cell = <DirectHandle<FeedbackCell>>::with_object(
            infos.closure_feedback_cell_array().get(sfi.feedback_slot() as u32),
            isolate,
        );
        let value: DirectHandle<JSFunction> = {
            rt::local!(t = JSFunctionBuilder::construct(isolate, sfi, direct_handle_tagged(infos.context(), isolate)));
            <DirectHandle<JSFunction>>::from_handle(
                t.set_feedback_cell(feedback_cell).set_allocation_type(AllocationType::Young).build(),
            )
        };
        Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_js_function(value));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn instantiate_lazy_closure_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::instantiate_lazy_closure_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_instantiate_lazy_closure_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        let info = Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
            Some(Self::instantiate_lazy_closure_getter_plain),
            None,
        );
        info.set_getter_side_effect_type(SideEffectType::HasNoSideEffect);
        info.set_replace_on_access(true);
        info
    }

    //
    // Accessors::ValueUnavailable

    pub unsafe fn value_unavailable_getter(name: Local<v8_primitive::Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_reference_error_with_args_name_direct_handle(
                        MessageTemplate::AccessedUnavailableVariable,
                        Utils::open_direct_handle_name(name.deref()),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn value_unavailable_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::value_unavailable_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn value_unavailable_setter(
        name: Local<v8_primitive::Name>,
        val: Local<Value>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_reference_error_with_args_name_direct_handle(
                        MessageTemplate::AccessedUnavailableVariable,
                        Utils::open_direct_handle_name(name.deref()),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn value_unavailable_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::value_unavailable_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_value_unavailable_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
            Some(Self::value_unavailable_getter_plain),
            Some(Self::value_unavailable_setter_plain),
        )
    }

    //
    // Accessors::WrappedFunctionName

    pub unsafe fn wrapped_function_name_getter(
        name: Local<v8_primitive::Name>,
        info: Ptr<PropertyCallbackInfo<Value>>,
    ) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = cast::<JSWrappedFunction, JSReceiver, _, DirectHandle<JSWrappedFunction>>(
            Utils::open_direct_handle_object(info.holder().deref()),
        );
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if !JSWrappedFunction::get_name(isolate, function).to_handle_direct_handle_string(result.p()) {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_local(Utils::to_local_object(result));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wrapped_function_name_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::wrapped_function_name_getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_wrapped_function_name_info(isolate: Ptr<Isolate>) -> DirectHandle<AccessorInfo> {
        Self::make_accessor(
            isolate,
            DirectHandle::from_handle_internalized_string(isolate.factory().name_string()),
            Some(Self::wrapped_function_name_getter_plain),
            Some(Self::reconfigure_to_data_property_plain),
        )
    }

    //
    // Accessors::ErrorStack

    pub unsafe fn error_stack_getter(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut formatted_stack =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
        let maybe_error_object = Utils::open_direct_handle_object(info.this_().deref());
        if is_js_object_heap_object(maybe_error_object.deref().base) {
            if !ErrorUtils::get_formatted_stack(isolate, cast::<JSObject, JSReceiver, _, _>(maybe_error_object))
                .to_handle_direct_handle_ptr(formatted_stack.p())
            {
                return;
            }
        }
        let result = Utils::to_local_object(formatted_stack);
        check!(result.is_value(), c"result->IsValue()");
        Ptr::to(&mut info.get_return_value()).set_local(result);
    }

    pub unsafe fn error_stack_setter(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate().cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let maybe_error_object = Utils::open_direct_handle_object(info.this_().deref());
        if is_js_object_heap_object(maybe_error_object.deref().base) {
            let value = info.index(0);
            ErrorUtils::set_formatted_stack(
                isolate,
                cast::<JSObject, JSReceiver, _, _>(maybe_error_object),
                cast::<JSAny, Object, _, _>(Utils::open_direct_handle_data(value.deref().cast())),
            );
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/builtins/accessors.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
