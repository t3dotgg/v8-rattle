// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/accessors.cc, src/builtins/accessors.h

use crate::include::v8_data::Data;
use crate::include::v8_function_callback::{
    FunctionCallbackInfo_Value, PropertyCallbackInfo_Boolean, PropertyCallbackInfo_Value, ReturnValue_Boolean,
    ReturnValue_Value,
};
use crate::include::v8_local_handle::{Local_Name, Local_Object, Local_Value};
use crate::include::v8_maybe::Maybe_u32;
use crate::include::v8_object::side_effect_type;
use crate::include::v8_source_location::SourceLocation;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_FrameSummary_3;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::common::globals::{AllocationHint, allocation_type, is_strict};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::logging::base_CmpEQImpl_State_State_State_State_424_ec6b3;
use crate::src::deoptimizer::translated_state::{
    TranslatedFrame, TranslatedFrame_iterator, TranslatedState, TranslatedValue,
};
use crate::src::execution::frames::{
    CommonFrameWithJSLinkage, CommonFrameWithJSLinkage_vtable, FrameSummaries, FrameSummary,
    FrameSummary_JavaScriptFrameSummary, JavaScriptFrame, JavaScriptStackFrameIterator, StackFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, MessageLocation};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_AccessorInfo, DirectHandle_FeedbackCell, DirectHandle_FixedArray, DirectHandle_JSAny,
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_Map, DirectHandle_Name, DirectHandle_Object,
    DirectHandle_ObjectBoilerplateDescription, DirectHandle_SharedFunctionInfo, DirectHandle_String_, HandleScope,
    Handle_JSObject, direct_handle_Context, direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_JSFunction, MaybeDirectHandle_Object};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::{
    Cast_08c0, Cast_5106, Cast_9ffb, Cast_FixedArray_FixedArrayBase_Tagged, Cast_JSAny_Object_DirectHandle,
    Cast_JSArray_JSReceiver_DirectHandle, Cast_JSArray_JSReceiver_Tagged, Cast_JSBoundFunction_be18,
    Cast_JSFunction_Object_DirectHandle, Cast_JSFunction_Object_Handle, Cast_JSFunction_d281,
    Cast_JSObject_JSReceiver_DirectHandle, Cast_SharedFunctionInfo_Object_Tagged, Cast_String__Name_DirectHandle,
    Cast_String__Object_Tagged, Cast_fbd5,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKindCanDeoptimize;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::field_index::{FieldIndex, FieldIndex_Encoding};
use crate::src::objects::fixed_array::{TaggedArrayBase_FixedArray_Object, TaggedArrayBase_ebc1};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{HeapObject, IsJSObject_Tagged_HeapObject};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSWrappedFunction};
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper};
use crate::src::objects::literal_objects::{ObjectBoilerplateDescription, PrototypeSharedClosureInfo};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::module::JSModuleNamespace;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::IsTheHole;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_AccessorInfo, Tagged_Context, Tagged_FixedArrayBase, Tagged_JSFunction, Tagged_Object,
    Tagged_PrototypeSharedClosureInfo,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use std::mem::offset_of;

impl Accessors {
    pub unsafe fn MakeAccessor(
        isolate: *mut Isolate,
        mut name_for_cpu_profiler: DirectHandle_Name,
        getter: Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)>,
        mut setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo_Boolean)>,
    ) -> DirectHandle_AccessorInfo {
        let factory = Isolate::factory(isolate);
        name_for_cpu_profiler = Factory::InternalizeName_Name_DirectHandle_Name(factory, name_for_cpu_profiler);
        let info = Factory::NewAccessorInfo(factory);
        let raw: Tagged_AccessorInfo = info.op_deref();
        AccessorInfo::set_is_sloppy(raw.op_arrow(), false);
        AccessorInfo::set_replace_on_access(raw.op_arrow(), false);
        AccessorInfo::set_getter_side_effect_type(raw.op_arrow(), side_effect_type::kHasSideEffect);
        AccessorInfo::set_setter_side_effect_type(raw.op_arrow(), side_effect_type::kHasSideEffect);
        AccessorInfo::set_name(raw.op_arrow(), name_for_cpu_profiler.op_deref(), UPDATE_WRITE_BARRIER);
        AccessorInfo::set_getter(raw.op_arrow(), IsolateForSandbox::new_Isolate(isolate), rt::fn_address(getter));
        if setter.is_none() {
            setter = Some(Self::ReconfigureToDataProperty_plain);
        }
        AccessorInfo::set_setter(raw.op_arrow(), IsolateForSandbox::new_Isolate(isolate), rt::fn_address(setter));
        info
    }
}

#[inline(always)]
pub unsafe fn CheckForName(
    isolate: *mut Isolate,
    name: DirectHandle_Name,
    property_name: DirectHandle_String_,
    offset: i32,
    encoding: FieldIndex_Encoding,
    index: *mut FieldIndex,
) -> bool {
    if Name::Equals_Isolate_ptr(isolate, name, DirectHandle_Name::new_String__DirectHandle_String_(property_name)) {
        *index = FieldIndex::ForInObjectOffset(offset, encoding);
        return true;
    }
    false
}

impl Accessors {
    // Returns true for properties that are accessors to object fields.
    // If true, *object_offset contains offset of object field.
    pub unsafe fn IsJSObjectFieldAccessor(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        name: DirectHandle_Name,
        index: *mut FieldIndex,
        fake_descriptor_index: *mut InternalIndex,
    ) -> bool {
        if Map::is_dictionary_map(map.op_arrow().op_arrow().op_arrow()) {
            // There are not descriptors in a dictionary mode map.
            return false;
        }
        match Map::instance_type(map.op_arrow().op_arrow().op_arrow()) as i32 {
            2120 /* JS_ARRAY_TYPE */ => {
                if !fake_descriptor_index.is_null() {
                    *fake_descriptor_index = InternalIndex::new(LoadHandler::kArrayLengthFieldDescriptorIndex as usize);
                }
                CheckForName(isolate, name, DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::length_string(Isolate::factory(isolate) as *mut FactoryBase_Factory)), offset_of!(JSArray, length_) as i32, FieldIndex::kTagged, index)
            }
            _ => false,
        }
    }

    pub unsafe fn ReplaceAccessorWithDataProperty(
        isolate: *mut Isolate,
        holder: DirectHandle_JSObject,
        name: DirectHandle_Name,
        value: DirectHandle_Object,
    ) -> MaybeDirectHandle_Object {
        let mut it = rt::room!(LookupIterator);
        {
            let mut t_1 = rt::room!(PropertyKey);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
                &raw mut it,
                isolate,
                DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
                *{
                    PropertyKey::ctor_DirectHandle(&raw mut t_1, isolate, name);
                    &raw mut t_1
                },
                DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(holder),
                LookupIterator::OWN_SKIP_INTERCEPTOR,
            );
        }
        // Skip any access checks we might hit. This accessor should never hit in a
        // situation where the caller does not have access.
        while LookupIterator::state(&raw const it) as i32 == LookupIterator::ACCESS_CHECK as i32 {
            rt::check!(LookupIterator::HasAccess(&raw const it), V8_Fatal, c"it.HasAccess()");
            LookupIterator::Next(&raw mut it);
        }
        let _cmp = base_CmpEQImpl_State_State_State_State_424_ec6b3(
            LookupIterator::ACCESSOR,
            LookupIterator::state(&raw const it),
        );
        rt::check!(_cmp, V8_Fatal, c"LookupIterator::ACCESSOR == it.state()");
        LookupIterator::ReconfigureDataProperty(&raw mut it, value, LookupIterator::property_attributes(&raw const it));
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value)
    }

    //
    // Accessors::ReconfigureToDataProperty
    //
    pub unsafe fn ReconfigureToDataProperty(
        key: Local_Name,
        val: Local_Value,
        info: *const PropertyCallbackInfo_Boolean,
    ) {
        let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = Cast_JSObject_JSReceiver_DirectHandle(
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PropertyCallbackInfo_Boolean::Holder(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let name = Utils::OpenDirectHandle_Name_ptr(Local_Name::op_deref(&raw const key), false);
        let value = Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const val) as *const Data, false);
        let result = Self::ReplaceAccessorWithDataProperty(isolate, holder, name, value);
        if !result.is_null() {
            ReturnValue_Boolean::Set(&mut PropertyCallbackInfo_Boolean::GetReturnValue(info), true);
        }
    }

    pub unsafe fn ArgumentsIteratorGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let result = Tagged_Object::new_TaggedImpl_1_usize(
            Context::array_values_iterator(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context)
                .base
                .base,
        );
        ReturnValue_Value::Set_Value(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            Utils::ToLocal_DirectHandle_Object(DirectHandle_Object::new_Tagged_Object_Isolate_ptr(result, isolate)),
        );
    }

    pub unsafe fn ArgumentsIteratorGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::ArgumentsIteratorGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeArgumentsIteratorInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        let name = DirectHandle_Name::new_Symbol(FactoryBase_Factory::iterator_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        Self::MakeAccessor(isolate, name, Some(Self::ArgumentsIteratorGetter_plain), None)
    }

    pub unsafe fn ArrayLengthGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = Cast_JSArray_JSReceiver_Tagged(
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)),
                false,
            )
            .op_deref(),
            SourceLocation::CurrentIfDebug(),
        );
        let result = JSArray::length(holder.op_arrow()).base;
        ReturnValue_Value::Set_Value(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            Utils::ToLocal_DirectHandle_Object(DirectHandle_Object::new_Tagged_Object_Isolate_ptr(result, isolate)),
        );
    }

    pub unsafe fn ArrayLengthGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::ArrayLengthGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ArrayLengthSetter(name: Local_Name, val: Local_Value, info: *const PropertyCallbackInfo_Boolean) {
        let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let object = Utils::OpenDirectHandle_Object_ptr(
            Local_Object::op_deref(&PropertyCallbackInfo_Boolean::Holder(info)),
            false,
        );
        let array = Cast_JSArray_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug());
        let length_obj = Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const val) as *const Data, false);
        let was_readonly = JSArray::HasReadOnlyLength(array);
        let mut length: u32 = 0;
        if !JSArray::AnythingToArrayLength(isolate, length_obj, &raw mut length) {
            return;
        }
        if !was_readonly && JSArray::HasReadOnlyLength(array) {
            // AnythingToArrayLength() may have called setter re-entrantly and modified
            // its property descriptor. Don't perform this check if "length" was
            // previously readonly, as this may have been called during
            // DefineOwnPropertyIgnoreAttributes().
            if length as f64
                == Object::NumberValue_Tagged_Number(JSArray::length(array.op_arrow().op_arrow().op_arrow()))
            {
                ReturnValue_Boolean::Set(&mut PropertyCallbackInfo_Boolean::GetReturnValue(info), true);
            } else if PropertyCallbackInfo_Boolean::ShouldThrowOnError(info) {
                let factory = Isolate::factory(isolate);
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_2ab9(
                            factory,
                            message_template::kStrictReadOnlyProperty,
                            Utils::OpenDirectHandle_Name_ptr(Local_Name::op_deref(&raw const name), false),
                            Object::TypeOf(
                                isolate,
                                DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(object),
                            ),
                            object,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            } else {
                ReturnValue_Boolean::Set(&mut PropertyCallbackInfo_Boolean::GetReturnValue(info), false);
            }
            return;
        }
        if JSArray::SetLength(isolate, array, length).IsNothing() {
            V8_Fatal(c"Fatal JavaScript invalid array length %u".as_ptr(), rt::va!(length));
        }
        let mut actual_new_len: u32 = 0;
        rt::check!(
            Object::ToArrayLength(
                JSArray::length(array.op_arrow().op_arrow().op_arrow()).base,
                &raw mut actual_new_len
            ),
            V8_Fatal,
            c"Object::ToArrayLength(array->length(), &actual_new_len)"
        );
        // Fail if there were non-deletable elements.
        if actual_new_len != length {
            if PropertyCallbackInfo_Boolean::ShouldThrowOnError(info) {
                let factory = Isolate::factory(isolate);
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_Number_3af2(
                            factory,
                            message_template::kStrictCannotDeleteProperty,
                            FactoryBase_Factory::NewNumberFromUint_0(
                                factory as *mut FactoryBase_Factory,
                                actual_new_len.wrapping_sub(1),
                            ),
                            array,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            } else {
                ReturnValue_Boolean::Set(&mut PropertyCallbackInfo_Boolean::GetReturnValue(info), false);
            }
        } else {
            ReturnValue_Boolean::Set(&mut PropertyCallbackInfo_Boolean::GetReturnValue(info), true);
        }
    }

    pub unsafe fn ArrayLengthSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
        Self::ArrayLengthSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn MakeArrayLengthInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        Self::MakeAccessor(
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Some(Self::ArrayLengthGetter_plain),
            Some(Self::ArrayLengthSetter_plain),
        )
    }

    pub unsafe fn ModuleNamespaceEntryGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = Cast_fbd5(
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)),
                false,
            )
            .op_deref(),
            SourceLocation::CurrentIfDebug(),
        );
        let mut result = DirectHandle_Object::new();
        if JSModuleNamespace::GetExport(
            holder.op_arrow(),
            isolate,
            Cast_String__Name_DirectHandle(
                Utils::OpenDirectHandle_Name_ptr(Local_Name::op_deref(&raw const name), false),
                SourceLocation::CurrentIfDebug(),
            ),
        )
        .ToHandle_Object(&raw mut result)
        {
            ReturnValue_Value::Set_Value(
                &mut PropertyCallbackInfo_Value::GetReturnValue(info),
                Utils::ToLocal_DirectHandle_Object(result),
            );
        }
    }

    pub unsafe fn ModuleNamespaceEntryGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::ModuleNamespaceEntryGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ModuleNamespaceEntrySetter(
        name: Local_Name,
        val: Local_Value,
        info: *const PropertyCallbackInfo_Boolean,
    ) {
        let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let factory = Isolate::factory(isolate);
        let holder = Cast_5106(
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PropertyCallbackInfo_Boolean::Holder(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if PropertyCallbackInfo_Boolean::ShouldThrowOnError(info) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_19ee(
                        factory,
                        message_template::kStrictReadOnlyProperty,
                        Utils::OpenDirectHandle_Name_ptr(Local_Name::op_deref(&raw const name), false),
                        Object::TypeOf(isolate, DirectHandle_Object::new_JSModuleNamespace(holder)),
                        holder,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        } else {
            ReturnValue_Boolean::Set(&mut PropertyCallbackInfo_Boolean::GetReturnValue(info), false);
        }
    }

    pub unsafe fn ModuleNamespaceEntrySetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
        Self::ModuleNamespaceEntrySetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn MakeModuleNamespaceEntryInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        Self::MakeAccessor(
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Some(Self::ModuleNamespaceEntryGetter_plain),
            Some(Self::ModuleNamespaceEntrySetter_plain),
        )
    }

    pub unsafe fn StringLengthGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let value = JSPrimitiveWrapper::value(
            Cast_9ffb(
                Utils::OpenDirectHandle_Object_ptr(
                    Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)),
                    false,
                )
                .op_deref(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
        .base;
        let length =
            String_::length(Cast_String__Object_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow()) as i32;
        ReturnValue_Value::Set_i32(&mut PropertyCallbackInfo_Value::GetReturnValue(info), length);
    }

    pub unsafe fn StringLengthGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::StringLengthGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeStringLengthInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        Self::MakeAccessor(
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Some(Self::StringLengthGetter_plain),
            None,
        )
    }

    pub unsafe fn FunctionPrototypeGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = Cast_JSFunction_d281(
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let result = JSFunction::GetFunctionPrototype(isolate, function);
        ReturnValue_Value::Set_Value(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            Utils::ToLocal_DirectHandle_Object(result),
        );
    }

    pub unsafe fn FunctionPrototypeGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::FunctionPrototypeGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn FunctionPrototypeSetter(
        name: Local_Name,
        val: Local_Value,
        info: *const PropertyCallbackInfo_Boolean,
    ) {
        let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value = Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const val) as *const Data, false);
        let object = Cast_JSFunction_d281(
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PropertyCallbackInfo_Boolean::Holder(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        JSFunction::SetPrototype(isolate, object, value);
        ReturnValue_Boolean::Set(&mut PropertyCallbackInfo_Boolean::GetReturnValue(info), true);
    }

    pub unsafe fn FunctionPrototypeSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
        Self::FunctionPrototypeSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn MakeFunctionPrototypeInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        Self::MakeAccessor(
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::prototype_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Some(Self::FunctionPrototypeGetter_plain),
            Some(Self::FunctionPrototypeSetter_plain),
        )
    }

    pub unsafe fn FunctionLengthGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let function = Cast_JSFunction_d281(
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length = JSFunction::length(function.op_arrow().op_arrow().op_arrow());
        ReturnValue_Value::Set_u32(&mut PropertyCallbackInfo_Value::GetReturnValue(info), length);
    }

    pub unsafe fn FunctionLengthGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::FunctionLengthGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeFunctionLengthInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        Self::MakeAccessor(
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Some(Self::FunctionLengthGetter_plain),
            Some(Self::ReconfigureToDataProperty_plain),
        )
    }

    pub unsafe fn FunctionNameGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = Cast_JSFunction_d281(
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let result = DirectHandle_Object::new_String_(JSFunction::GetName(isolate, function));
        ReturnValue_Value::Set_Value(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            Utils::ToLocal_DirectHandle_Object(result),
        );
    }

    pub unsafe fn FunctionNameGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::FunctionNameGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeFunctionNameInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        Self::MakeAccessor(
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::name_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Some(Self::FunctionNameGetter_plain),
            Some(Self::ReconfigureToDataProperty_plain),
        )
    }
}

pub unsafe fn ArgumentsFromDeoptInfo(frame: *mut JavaScriptFrame, inlined_frame_index: i32) -> Handle_JSObject {
    let isolate = StackFrame::isolate(frame as *const StackFrame);
    let factory = Isolate::factory(isolate);
    rt::large!(translated_values, TranslatedState);
    TranslatedState::ctor_JavaScriptFrame_ptr(translated_values, frame);
    let _translated_values = rt::guard(translated_values);
    TranslatedState::Prepare(translated_values, StackFrame::fp(frame as *const StackFrame));
    let mut argument_count: i32 = 0;
    let translated_frame = TranslatedState::GetArgumentsInfoFromJSFrameIndex(
        translated_values,
        inlined_frame_index,
        &raw mut argument_count,
    );
    let mut iter = TranslatedFrame::begin(translated_frame);
    // Materialize the function.
    let mut should_deoptimize =
        TranslatedValue::IsMaterializedObject(TranslatedFrame_iterator::op_arrow(&raw mut iter));
    let function = DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
        TranslatedValue::GetValue(TranslatedFrame_iterator::op_arrow(&raw mut iter)),
        SourceLocation::CurrentIfDebug(),
    ));
    TranslatedFrame_iterator::op_post_inc(&raw mut iter, 0);
    // Skip the receiver.
    TranslatedFrame_iterator::op_post_inc(&raw mut iter, 0);
    argument_count = argument_count.wrapping_sub(1);
    let arguments = Factory::NewArgumentsObject(factory, function, argument_count);
    let array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        factory as *mut FactoryBase_Factory,
        argument_count as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let mut i: i32 = 0;
    while i < argument_count {
        // If we materialize any object, we should deoptimize the frame because we
        // might alias an object that was eliminated by escape analysis.
        should_deoptimize = should_deoptimize
            || TranslatedValue::IsMaterializedObject(TranslatedFrame_iterator::op_arrow(&raw mut iter));
        let value = DirectHandle_Object::new_Object(TranslatedValue::GetValue(TranslatedFrame_iterator::op_arrow(
            &raw mut iter,
        )));
        TaggedArrayBase_FixedArray_Object::set(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i as u32,
            value.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TranslatedFrame_iterator::op_post_inc(&raw mut iter, 0);
        i = i.wrapping_add(1);
    }
    JSObject::set_elements(
        arguments.op_arrow().op_arrow(),
        Tagged_FixedArrayBase::new_FixedArray(array.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    if should_deoptimize {
        TranslatedState::StoreMaterializedValuesAndDeopt(translated_values, frame);
    }
    // Return the freshly allocated arguments object.
    arguments
}

pub unsafe fn GetFrameArguments(
    isolate: *mut Isolate,
    it: *mut JavaScriptStackFrameIterator,
    function_index: i32,
) -> Handle_JSObject {
    let frame = JavaScriptStackFrameIterator::frame(it);
    if function_index > 0 {
        // The function in question was inlined.  Inlined functions have the
        // correct number of arguments and no allocated arguments object, so
        // we can construct a fresh one by interpreting the function's
        // deoptimization input data.
        return ArgumentsFromDeoptInfo(frame, function_index);
    }
    // Construct an arguments object mirror for the right frame and the underlying
    // function.
    let length: u32 = JavaScriptFrame::GetActualArgumentCount(frame);
    let function = DirectHandle_JSFunction::new_Tagged_JSFunction(JavaScriptFrame::function(frame), isolate);
    let arguments = Factory::NewArgumentsObject(Isolate::factory(isolate), function, length as i32);
    let array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        length,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    for i in 0..length {
        let mut value: Tagged_Object =
            CommonFrameWithJSLinkage::GetParameter(frame as *const CommonFrameWithJSLinkage, i as i32);
        if IsTheHole(value) {
            Tagged_Object::op_assign(
                &raw mut value,
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        TaggedArrayBase_FixedArray_Object::set(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
    JSObject::set_elements(
        arguments.op_arrow().op_arrow(),
        Tagged_FixedArrayBase::new_FixedArray(array.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    // For optimized functions, the frame arguments may be outdated, so we should
    // update them with the deopt info, while keeping the length and extra
    // arguments from the actual frame.
    if CodeKindCanDeoptimize(Code::kind(StackFrame::LookupCode(frame as *const StackFrame).op_arrow())) && length > 0 {
        let arguments_from_deopt_info =
            DirectHandle_JSObject::new_JSObject(ArgumentsFromDeoptInfo(frame, function_index));
        let elements_from_deopt_info = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Cast_FixedArray_FixedArrayBase_Tagged(
                JSObject::elements(arguments_from_deopt_info.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let common_length: u32 = length.min(*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*elements_from_deopt_info.op_arrow().op_arrow().op_arrow()).base.base,
        )));
        for i in 0..common_length {
            TaggedArrayBase_FixedArray_Object::set(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                TaggedArrayBase_FixedArray_Object::get(
                    elements_from_deopt_info.op_arrow().op_arrow().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
    }
    // Return the freshly allocated arguments object.
    arguments
}

impl Accessors {
    pub unsafe fn FunctionGetArguments(frame: *mut JavaScriptFrame, inlined_jsframe_index: i32) -> Handle_JSObject {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        let requested_frame_fp = StackFrame::fp(frame as *const StackFrame);
        // Forward a frame iterator to the requested frame. This is needed because we
        // potentially need for advance it to the inlined arguments frame later.
        {
            let mut it = rt::room!(JavaScriptStackFrameIterator);
            JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
            while !JavaScriptStackFrameIterator::done(&raw const it) {
                'next: {
                    if StackFrame::fp(JavaScriptStackFrameIterator::frame(&raw const it) as *const StackFrame)
                        != requested_frame_fp
                    {
                        break 'next;
                    }
                    return GetFrameArguments(isolate, &raw mut it, inlined_jsframe_index);
                }
                JavaScriptStackFrameIterator::Advance(&raw mut it);
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[inline]
pub unsafe fn AllowAccessToFunction(current_context: Tagged_Context, function: Tagged_JSFunction) -> bool {
    NativeContext::HasSameSecurityTokenAs(
        Context::native_context(current_context.op_arrow()).op_arrow(),
        Context::native_context(JSFunction::context(function.op_arrow()).op_arrow()),
    )
}

impl Accessors {
    // static
    pub unsafe fn GetLegacyFunctionArguments(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
    ) -> DirectHandle_Object {
        let null_value = DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        // Don't return arguments from another security context.
        if !AllowAccessToFunction(Isolate::context(isolate), function.op_deref()) {
            return null_value;
        }
        if !SharedFunctionInfo::native(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()) {
            // Find the top invocation of the function by traversing frames.
            {
                let mut it = rt::room!(JavaScriptStackFrameIterator);
                JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
                while !JavaScriptStackFrameIterator::done(&raw const it) {
                    {
                        let frame = JavaScriptStackFrameIterator::frame(&raw const it);
                        rt::large!(summaries, FrameSummaries);
                        ((**(frame as *const *const CommonFrameWithJSLinkage_vtable)).Summarize)(
                            summaries,
                            frame as *const CommonFrameWithJSLinkage,
                            rt::same_bytes(AllowAllocation::new(true)),
                        );
                        let _summaries = rt::guard(summaries);
                        let mut i: i32 = FrameSummaries::size(summaries).wrapping_sub(1);
                        while i >= 0 {
                            let frame_function = DirectHandle_JSFunction::new_JSFunction(
                                FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(
                                    SmallVector_FrameSummary_3::op_index(&raw mut (*summaries).frames, i as usize),
                                )),
                            );
                            // Don't cross origins boundary we are not allowed to access.
                            if !AllowAccessToFunction(Isolate::context(isolate), frame_function.op_deref()) {
                                return null_value;
                            }
                            if frame_function.op_deref().base.base.op_eq_1_usize(function.op_deref().base.base) {
                                return DirectHandle_Object::new_JSObject(GetFrameArguments(isolate, &raw mut it, i));
                            }
                            i = i.wrapping_sub(1);
                        }
                    }
                    JavaScriptStackFrameIterator::Advance(&raw mut it);
                }
            }
        }
        null_value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameFunctionIterator {
    pub isolate_: *mut Isolate,
    pub function_: DirectHandle_JSFunction,
    pub frame_iterator_: JavaScriptStackFrameIterator,
    pub summaries_: FrameSummaries,
    pub inlined_frame_index_: i32,
}

impl rt::Destroy for FrameFunctionIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameFunctionIterator) { FrameFunctionIterator::dtor(this) }
}

impl FrameFunctionIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FrameSummaries::dtor(&raw mut (*this).summaries_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).function_ = DirectHandle_JSFunction::new();
        JavaScriptStackFrameIterator::ctor(&raw mut (*this).frame_iterator_, isolate);
        FrameSummaries::ctor(&raw mut (*this).summaries_);
        (*this).inlined_frame_index_ = -1;
        Self::GetFrames(this);
    }

    // Iterate through functions until the first occurrence of 'function'.
    // Returns true if one is found, and false if the iterator ends before.
    #[inline]
    pub unsafe fn Find(this: *mut Self, function: DirectHandle_JSFunction) -> bool {
        loop {
            if !Self::next(this).ToHandle_JSFunction(&raw mut (*this).function_) {
                return false;
            }
            if (*this).function_.is_identical_to_JSFunction_DirectHandle_JSFunction(function) {
                break;
            }
        }
        true
    }

    // Iterate through functions, at least one step, until the first candidate
    // is found that is not toplevel and either user-provided JavaScript or
    // "native" (not defined in user-provided scripts, but directly exposed).
    // Returns true if one is found, and false if the iterator ends before.
    #[inline]
    pub unsafe fn FindNextNonTopLevelNativeOrUserJavaScript(this: *mut Self) -> bool {
        loop {
            if !Self::next(this).ToHandle_JSFunction(&raw mut (*this).function_) {
                return false;
            }
            if !(SharedFunctionInfo::is_toplevel(
                JSFunction::shared((*this).function_.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ) || (!SharedFunctionInfo::native(
                JSFunction::shared((*this).function_.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ) && !SharedFunctionInfo::IsUserJavaScript(
                JSFunction::shared((*this).function_.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ))) {
                break;
            }
        }
        true
    }

    // In case of inlined frames the function could have been materialized from
    // deoptimization information. If that is the case we need to make sure that
    // subsequent call will see the same function, since we are about to hand out
    // the value to JavaScript. Make sure to store the materialized value and
    // trigger a deoptimization of the underlying frame.
    #[inline]
    pub unsafe fn MaterializeFunction(this: *mut Self) -> DirectHandle_JSFunction {
        if (*this).inlined_frame_index_ == 0 {
            return (*this).function_;
        }
        let frame = JavaScriptStackFrameIterator::frame(&raw const (*this).frame_iterator_);
        rt::large!(translated_values, TranslatedState);
        TranslatedState::ctor_JavaScriptFrame_ptr(translated_values, frame);
        let _translated_values = rt::guard(translated_values);
        TranslatedState::Prepare(translated_values, StackFrame::fp(frame as *const StackFrame));
        let translated_frame =
            TranslatedState::GetFrameFromJSFrameIndex(translated_values, (*this).inlined_frame_index_);
        let mut iter = TranslatedFrame::begin(translated_frame);
        // First value is the function.
        let should_deoptimize =
            TranslatedValue::IsMaterializedObject(TranslatedFrame_iterator::op_arrow(&raw mut iter));
        let value = DirectHandle_Object::new_Object(TranslatedValue::GetValue(TranslatedFrame_iterator::op_arrow(
            &raw mut iter,
        )));
        if should_deoptimize {
            TranslatedState::StoreMaterializedValuesAndDeopt(translated_values, frame);
        }
        Cast_JSFunction_Object_DirectHandle(value, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> MaybeDirectHandle_JSFunction {
        loop {
            if (*this).inlined_frame_index_ <= 0 {
                if !JavaScriptStackFrameIterator::done(&raw const (*this).frame_iterator_) {
                    JavaScriptStackFrameIterator::Advance(&raw mut (*this).frame_iterator_);
                    SmallVector_FrameSummary_3::clear(&raw mut (*this).summaries_.frames);
                    (*this).inlined_frame_index_ = -1;
                    Self::GetFrames(this);
                }
                if (*this).inlined_frame_index_ == -1 {
                    return MaybeDirectHandle_JSFunction::new();
                }
            }
            (*this).inlined_frame_index_ = (*this).inlined_frame_index_.wrapping_sub(1);
            let next_function = DirectHandle_JSFunction::new_JSFunction(FrameSummary_JavaScriptFrameSummary::function(
                FrameSummary::AsJavaScript(SmallVector_FrameSummary_3::op_index(
                    &raw mut (*this).summaries_.frames,
                    (*this).inlined_frame_index_ as usize,
                )),
            ));
            // Don't cross origins boundary we are not allowed to access.
            if !AllowAccessToFunction(Isolate::context((*this).isolate_), next_function.op_deref()) {
                return MaybeDirectHandle_JSFunction::new();
            }
            return MaybeDirectHandle_JSFunction::new_JSFunction_DirectHandle_JSFunction(next_function);
        }
    }

    #[inline]
    pub unsafe fn GetFrames(this: *mut Self) {
        if JavaScriptStackFrameIterator::done(&raw const (*this).frame_iterator_) {
            return;
        }
        let frame = JavaScriptStackFrameIterator::frame(&raw const (*this).frame_iterator_);
        {
            rt::large_temp!(t_1, FrameSummaries);
            ((**(frame as *const *const CommonFrameWithJSLinkage_vtable)).Summarize)(
                t_1.p(),
                frame as *const CommonFrameWithJSLinkage,
                rt::same_bytes(AllowAllocation::new(true)),
            );
            FrameSummaries::op_assign(&raw mut (*this).summaries_, t_1.live())
        };
        if FrameSummaries::size(&raw const (*this).summaries_) == 0 {
            return;
        }
        (*this).inlined_frame_index_ = FrameSummaries::size(&raw const (*this).summaries_);
    }
}

pub unsafe fn FindCaller(isolate: *mut Isolate, function: DirectHandle_JSFunction) -> MaybeDirectHandle_JSFunction {
    rt::large!(it, FrameFunctionIterator);
    FrameFunctionIterator::ctor(it, isolate);
    let _it = rt::guard(it);
    if SharedFunctionInfo::native(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()) {
        return MaybeDirectHandle_JSFunction::new();
    }
    // Find the function from the frames. Return null in case no frame
    // corresponding to the given function was found.
    if !FrameFunctionIterator::Find(it, function) {
        return MaybeDirectHandle_JSFunction::new();
    }
    // Find previously called non-toplevel function that is also a user-land
    // JavaScript function (or the entry point into native JavaScript builtins
    // in case such a builtin was the caller).
    if !FrameFunctionIterator::FindNextNonTopLevelNativeOrUserJavaScript(it) {
        return MaybeDirectHandle_JSFunction::new();
    }
    // Materialize the function that the iterator is currently sitting on. Note
    // that this might trigger deoptimization in case the function was actually
    // materialized. Identity of the function must be preserved because we are
    // going to return it to JavaScript after this point.
    let caller = FrameFunctionIterator::MaterializeFunction(it);
    // Censor if the caller is not a sloppy mode function.
    // Change from ES5, which used to throw, see:
    // https://bugs.ecmascript.org/show_bug.cgi?id=310
    if is_strict(SharedFunctionInfo::language_mode(
        JSFunction::shared(caller.op_arrow().op_arrow().op_arrow()).op_arrow(),
    )) {
        return MaybeDirectHandle_JSFunction::new();
    }
    // Don't cross origins boundary we are not allowed to access.
    if !AllowAccessToFunction(Isolate::context(isolate), caller.op_deref()) {
        return MaybeDirectHandle_JSFunction::new();
    }
    MaybeDirectHandle_JSFunction::new_JSFunction_DirectHandle_JSFunction(caller)
}

impl Accessors {
    // static
    pub unsafe fn GetLegacyFunctionCaller(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
    ) -> DirectHandle_Object {
        let mut result = DirectHandle_Object::new();
        let mut maybe_caller = MaybeDirectHandle_JSFunction::new();
        maybe_caller = FindCaller(isolate, function);
        let mut caller = DirectHandle_JSFunction::new();
        // We don't support caller access with correctness fuzzing.
        if !(*v8_flags.p()).correctness_fuzzer_suppressions.to_bool()
            && maybe_caller.ToHandle_JSFunction(&raw mut caller)
        {
            result = DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(caller);
        } else {
            result = DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        result
    }

    pub unsafe fn BoundFunctionLengthGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let function = Cast_JSBoundFunction_be18(
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let mut length: u32 = 0;
        if !Maybe_u32::To(&JSBoundFunction::GetLength(isolate, function), &raw mut length) {
            return;
        }
        ReturnValue_Value::Set_u32(&mut PropertyCallbackInfo_Value::GetReturnValue(info), length);
    }

    pub unsafe fn BoundFunctionLengthGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::BoundFunctionLengthGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeBoundFunctionLengthInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        Self::MakeAccessor(
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Some(Self::BoundFunctionLengthGetter_plain),
            Some(Self::ReconfigureToDataProperty_plain),
        )
    }

    pub unsafe fn BoundFunctionNameGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = Cast_JSBoundFunction_be18(
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let mut result = DirectHandle_Object::new();
        if !JSBoundFunction::GetName(isolate, function).ToHandle_Object_DirectHandle_Object_ptr(&raw mut result) {
            return;
        }
        ReturnValue_Value::Set_Value(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            Utils::ToLocal_DirectHandle_Object(result),
        );
    }

    pub unsafe fn BoundFunctionNameGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::BoundFunctionNameGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeBoundFunctionNameInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        Self::MakeAccessor(
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::name_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Some(Self::BoundFunctionNameGetter_plain),
            Some(Self::ReconfigureToDataProperty_plain),
        )
    }

    pub unsafe fn WrappedFunctionLengthGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let function = Cast_08c0(
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let mut length: u32 = 0;
        if !Maybe_u32::To(&JSWrappedFunction::GetLength(isolate, function), &raw mut length) {
            return;
        }
        ReturnValue_Value::Set_u32(&mut PropertyCallbackInfo_Value::GetReturnValue(info), length);
    }

    pub unsafe fn WrappedFunctionLengthGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::WrappedFunctionLengthGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeWrappedFunctionLengthInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        Self::MakeAccessor(
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::length_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Some(Self::WrappedFunctionLengthGetter_plain),
            Some(Self::ReconfigureToDataProperty_plain),
        )
    }

    pub unsafe fn InstantiateLazyClosureGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = Utils::OpenDirectHandle_Object_ptr(
            Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)),
            false,
        );
        let property_name = Utils::OpenDirectHandle_Name_ptr(Local_Name::op_deref(&raw const name), false);
        let mut infos = Tagged_PrototypeSharedClosureInfo::new();
        if !Map::TryGetPrototypeSharedClosureInfo(
            HeapObject::map(holder.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
            &raw mut infos,
        ) {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        let description = DirectHandle_ObjectBoilerplateDescription::new_Tagged_ObjectBoilerplateDescription(
            PrototypeSharedClosureInfo::boilerplate_description(infos.op_arrow()),
            isolate,
        );
        let mut sfi = DirectHandle_SharedFunctionInfo::new();
        let mut found: bool = false;
        let properties_count =
            ObjectBoilerplateDescription::boilerplate_properties_count(description.op_arrow().op_arrow().op_arrow());
        for i in 0..properties_count {
            if ObjectBoilerplateDescription::name(description.op_arrow().op_arrow().op_arrow(), i)
                .base
                .base
                .op_eq_1_usize(property_name.op_deref().base.base)
            {
                let value = ObjectBoilerplateDescription::value(description.op_arrow().op_arrow().op_arrow(), i);
                sfi = direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
                    Cast_SharedFunctionInfo_Object_Tagged(value, SourceLocation::CurrentIfDebug()),
                    isolate,
                );
                found = true;
                break;
            }
        }
        rt::check!(found, V8_Fatal, c"found");
        let feedback_cell = DirectHandle_FeedbackCell::new_Tagged_FeedbackCell(
            TaggedArrayBase_ebc1::get(
                PrototypeSharedClosureInfo::closure_feedback_cell_array(infos.op_arrow()).op_arrow()
                    as *const TaggedArrayBase_ebc1,
                SharedFunctionInfo::feedback_slot(sfi.op_arrow().op_arrow().op_arrow()) as u32,
            ),
            isolate,
        );
        let value: DirectHandle_JSFunction = {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_1,
                isolate,
                sfi,
                direct_handle_Context(PrototypeSharedClosureInfo::context(infos.op_arrow()), isolate),
            );
            DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(
                Factory_JSFunctionBuilder::set_allocation_type(
                    Factory_JSFunctionBuilder::set_feedback_cell(&raw mut t_1, feedback_cell),
                    allocation_type::kYoung,
                ),
            ))
        };
        ReturnValue_Value::Set_Function(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            Utils::ToLocal_DirectHandle_JSFunction(value),
        );
    }

    pub unsafe fn InstantiateLazyClosureGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::InstantiateLazyClosureGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeInstantiateLazyClosureInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        let info = Self::MakeAccessor(
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Some(Self::InstantiateLazyClosureGetter_plain),
            None,
        );
        AccessorInfo::set_getter_side_effect_type(
            info.op_arrow().op_arrow().op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_replace_on_access(info.op_arrow().op_arrow().op_arrow(), true);
        info
    }

    pub unsafe fn ValueUnavailableGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewReferenceError_DirectHandle_Name(
                    Isolate::factory(isolate),
                    message_template::kAccessedUnavailableVariable,
                    Utils::OpenDirectHandle_Name_ptr(Local_Name::op_deref(&raw const name), false),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }

    pub unsafe fn ValueUnavailableGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::ValueUnavailableGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ValueUnavailableSetter(
        name: Local_Name,
        val: Local_Value,
        info: *const PropertyCallbackInfo_Boolean,
    ) {
        let isolate = PropertyCallbackInfo_Boolean::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewReferenceError_DirectHandle_Name(
                    Isolate::factory(isolate),
                    message_template::kAccessedUnavailableVariable,
                    Utils::OpenDirectHandle_Name_ptr(Local_Name::op_deref(&raw const name), false),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }

    pub unsafe fn ValueUnavailableSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
        Self::ValueUnavailableSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn MakeValueUnavailableInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        Self::MakeAccessor(
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Some(Self::ValueUnavailableGetter_plain),
            Some(Self::ValueUnavailableSetter_plain),
        )
    }

    pub unsafe fn WrappedFunctionNameGetter(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let isolate = PropertyCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = Cast_08c0(
            Utils::OpenDirectHandle_Object_ptr(
                Local_Object::op_deref(&PropertyCallbackInfo_Value::Holder(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let mut result = DirectHandle_Object::new();
        if !JSWrappedFunction::GetName(isolate, function).ToHandle_Object_DirectHandle_Object_ptr(&raw mut result) {
            return;
        }
        ReturnValue_Value::Set_Value(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            Utils::ToLocal_DirectHandle_Object(result),
        );
    }

    pub unsafe fn WrappedFunctionNameGetter_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::WrappedFunctionNameGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeWrappedFunctionNameInfo(isolate: *mut Isolate) -> DirectHandle_AccessorInfo {
        Self::MakeAccessor(
            isolate,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::name_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Some(Self::WrappedFunctionNameGetter_plain),
            Some(Self::ReconfigureToDataProperty_plain),
        )
    }

    pub unsafe fn ErrorStackGetter(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut formatted_stack = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let maybe_error_object =
            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&FunctionCallbackInfo_Value::This(info)), false);
        if IsJSObject_Tagged_HeapObject(maybe_error_object.op_deref().base) {
            if !ErrorUtils::GetFormattedStack(
                isolate,
                Cast_JSObject_JSReceiver_DirectHandle(maybe_error_object, SourceLocation::CurrentIfDebug()),
            )
            .ToHandle_Object(&raw mut formatted_stack)
            {
                return;
            }
        }
        let result = Utils::ToLocal_DirectHandle_Object(formatted_stack);
        rt::check!(
            Data::IsValue(Local_Value::op_arrow(&raw const result) as *const Data),
            V8_Fatal,
            c"result->IsValue()"
        );
        ReturnValue_Value::Set_Value(&mut FunctionCallbackInfo_Value::GetReturnValue(info), result);
    }

    pub unsafe fn ErrorStackSetter(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let maybe_error_object =
            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&FunctionCallbackInfo_Value::This(info)), false);
        if IsJSObject_Tagged_HeapObject(maybe_error_object.op_deref().base) {
            let value = FunctionCallbackInfo_Value::op_index(info, 0);
            ErrorUtils::SetFormattedStack(
                isolate,
                Cast_JSObject_JSReceiver_DirectHandle(maybe_error_object, SourceLocation::CurrentIfDebug()),
                Cast_JSAny_Object_DirectHandle(
                    Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const value) as *const Data, false),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Accessors {
    pub _empty: u8,
}

impl Accessors {
    pub unsafe fn ReconfigureToDataProperty_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) {
        Self::ReconfigureToDataProperty(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub const kAccessorInfoCount: i32 = 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1;

    pub const kAccessorGetterCount: i32 = 0;

    pub const kAccessorSetterCount: i32 = 0 + 1 + 1 + 1 + 1 + 1;

    pub const kAccessorCallbackCount: i32 = 1 + 1;
}
