// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/accessors.cc, src/builtins/accessors.h

use crate::instance_types;
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::side_effect_type;
use crate::include::v8_primitive::Boolean;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::api::api::Utils;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AllocationHint, allocation_type, is_strict};
use crate::src::common::message_template::message_template;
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
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKindCanDeoptimize;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::field_index::{FieldIndex, FieldIndex_Encoding};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsJSObject_Tagged_HeapObject};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSWrappedFunction};
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::literal_objects::{ObjectBoilerplateDescription, PrototypeSharedClosureInfo};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::module::JSModuleNamespace;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::IsTheHole;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use rt::offset_of;

impl Accessors {
    pub unsafe fn MakeAccessor(
        isolate: *mut Isolate,
        mut name_for_cpu_profiler: DirectHandle<Name>,
        getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)>,
        mut setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>)>,
    ) -> DirectHandle<AccessorInfo> {
        let factory = Isolate::factory(isolate);
        name_for_cpu_profiler = Factory::InternalizeName_Name_DirectHandle_Name(factory, name_for_cpu_profiler);
        let info = Factory::NewAccessorInfo(factory);
        let raw = info.internal_op_deref_const_6bcd5();
        AccessorInfo::set_is_sloppy(raw.op_arrow(), false);
        AccessorInfo::set_replace_on_access(raw.op_arrow(), false);
        AccessorInfo::set_getter_side_effect_type(raw.op_arrow(), side_effect_type::kHasSideEffect);
        AccessorInfo::set_setter_side_effect_type(raw.op_arrow(), side_effect_type::kHasSideEffect);
        AccessorInfo::set_name(
            raw.op_arrow(),
            name_for_cpu_profiler.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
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
    name: DirectHandle<Name>,
    property_name: DirectHandle<String_>,
    offset: i32,
    encoding: FieldIndex_Encoding,
    index: *mut FieldIndex,
) -> bool {
    if Name::Equals_Isolate_ptr(isolate, name, DirectHandle::<Name>::new_T_669::<String_>(property_name)) {
        *index = FieldIndex::ForInObjectOffset(offset, encoding);
        return true;
    }
    false
}

impl Accessors {
    /// Returns true for properties that are accessors to object fields.
    /// If true, the matching FieldIndex is returned through |field_index|.
    /// Returns true for properties that are accessors to object fields.
    /// If true, *object_offset contains offset of object field.
    pub unsafe fn IsJSObjectFieldAccessor(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        name: DirectHandle<Name>,
        index: *mut FieldIndex,
        fake_descriptor_index: *mut InternalIndex,
    ) -> bool {
        if Map::is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // There are not descriptors in a dictionary mode map.
            return false;
        }
        match Map::instance_type(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            instance_types::JS_ARRAY_TYPE => {
                if !fake_descriptor_index.is_null() {
                    *fake_descriptor_index = InternalIndex::new(LoadHandler::kArrayLengthFieldDescriptorIndex as usize);
                }
                CheckForName(
                    isolate,
                    name,
                    DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_length_string_e82f3(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                    offset_of!(JSArray, length_) as i32,
                    FieldIndex::kTagged,
                    index,
                )
            }
            _ => false,
        }
    }

    pub unsafe fn ReplaceAccessorWithDataProperty(
        isolate: *mut Isolate,
        holder: DirectHandle<JSObject>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        rt::local!(it, LookupIterator);
        {
            rt::local!(t_1, PropertyKey);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
                it,
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
                *{
                    PropertyKey::ctor_DirectHandle(t_1, isolate, name);
                    t_1
                },
                DirectHandle::<JSAny>::new_T_669::<JSObject>(holder),
                LookupIterator::OWN_SKIP_INTERCEPTOR,
            );
        }
        // Skip any access checks we might hit. This accessor should never hit in a
        // situation where the caller does not have access.
        while LookupIterator::state(it) == LookupIterator::ACCESS_CHECK {
            rt::check!(LookupIterator::HasAccess(it), V8_Fatal, c"it.HasAccess()");
            LookupIterator::Next(it);
        }
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(LookupIterator::ACCESSOR, LookupIterator::state(it));
        rt::check!(_cmp, V8_Fatal, c"LookupIterator::ACCESSOR == it.state()");
        LookupIterator::ReconfigureDataProperty(it, value, LookupIterator::property_attributes(it));
        MaybeDirectHandle::<Object>::new_T_259::<Object>(value)
    }

    ///
    /// Accessors::ReconfigureToDataProperty
    ///
    pub unsafe fn ReconfigureToDataProperty(
        key: Local<crate::include::v8_primitive::Name>,
        val: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Boolean>::Holder::<
                    { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kHolderIndex },
                >(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let name = Utils::OpenDirectHandle_Name_ptr(
            Local::<crate::include::v8_primitive::Name>::op_deref(&raw const key),
            false,
        );
        let value = Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const val) as *const Data, false);
        let result = Self::ReplaceAccessorWithDataProperty(isolate, holder, name, value);
        if !result.is_null() {
            ReturnValue::<Boolean>::Set_bool(
                &mut PropertyCallbackInfo::<Boolean>::GetReturnValue::<
                    { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex },
                >(info),
                true,
            );
        }
    }

    //
    // Accessors::ArgumentsIterator
    //

    pub unsafe fn ArgumentsIteratorGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let result = Tagged_Object::new_TaggedImpl_1_usize(
            Context::array_values_iterator(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
            )
            .base
            .base,
        );
        ReturnValue::<Value>::Set_T::<Value>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_DirectHandle_Object(DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(result, isolate)),
        );
    }

    pub unsafe fn ArgumentsIteratorGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::ArgumentsIteratorGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeArgumentsIteratorInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        let name = DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_iterator_symbol_b0d00(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        Self::MakeAccessor(isolate, name, Some(Self::ArgumentsIteratorGetter_plain), None)
    }

    //
    // Accessors::ArrayLength
    //

    pub unsafe fn ArrayLengthGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSArray>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
                >(info)),
                false,
            )
            .internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        );
        let result = JSArray::length(holder.op_arrow()).base;
        ReturnValue::<Value>::Set_T::<Value>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_DirectHandle_Object(DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(result, isolate)),
        );
    }

    pub unsafe fn ArrayLengthGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::ArrayLengthGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ArrayLengthSetter(
        name: Local<crate::include::v8_primitive::Name>,
        val: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let object = Utils::OpenDirectHandle_Object_ptr(
            Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Boolean>::Holder::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kHolderIndex },
            >(info)),
            false,
        );
        let array =
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSArray>(object, SourceLocation::CurrentIfDebug());
        let length_obj =
            Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const val) as *const Data, false);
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
                == Object::NumberValue_Tagged_Number(JSArray::length(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
            {
                ReturnValue::<Boolean>::Set_bool(
                    &mut PropertyCallbackInfo::<Boolean>::GetReturnValue::<
                        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex },
                    >(info),
                    true,
                );
            } else if PropertyCallbackInfo::<Boolean>::v8_ShouldThrowOnError_const_7bdd9::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kShouldThrowOnErrorIndex },
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info)
            {
                let factory = Isolate::factory(isolate);
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_DirectHandle_Name::<JSReceiver>(
                            factory,
                            message_template::kStrictReadOnlyProperty,
                            Utils::OpenDirectHandle_Name_ptr(
                                Local::<crate::include::v8_primitive::Name>::op_deref(&raw const name),
                                false,
                            ),
                            Object::TypeOf(isolate, DirectHandle::<Object>::new_T_669::<JSReceiver>(object)),
                            object,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            } else {
                ReturnValue::<Boolean>::Set_bool(
                    &mut PropertyCallbackInfo::<Boolean>::GetReturnValue::<
                        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex },
                    >(info),
                    false,
                );
            }
            return;
        }
        if JSArray::SetLength(isolate, array, length).v8_IsNothing_const_179c1() {
            // TODO(victorgomes): AccessorNameBooleanSetterCallback does not handle
            // exceptions.
            V8_Fatal(c"Fatal JavaScript invalid array length %u".as_ptr(), rt::va!(length));
        }
        let mut actual_new_len: u32 = 0;
        rt::check!(
            Object::ToArrayLength(
                JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                &raw mut actual_new_len
            ),
            V8_Fatal,
            c"Object::ToArrayLength(array->length(), &actual_new_len)"
        );
        // Fail if there were non-deletable elements.
        if actual_new_len != length {
            if PropertyCallbackInfo::<Boolean>::v8_ShouldThrowOnError_const_7bdd9::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kShouldThrowOnErrorIndex },
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info)
            {
                let factory = Isolate::factory(isolate);
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_T_1094_12479::<
                            internal_Union_e13b5<Smi, HeapNumber>,
                            JSArray,
                        >(
                            factory,
                            message_template::kStrictCannotDeleteProperty,
                            FactoryBase::<Factory>::NewNumberFromUint::<0>(
                                factory as *mut FactoryBase<Factory>,
                                actual_new_len.wrapping_sub(1),
                            ),
                            array,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
            } else {
                ReturnValue::<Boolean>::Set_bool(
                    &mut PropertyCallbackInfo::<Boolean>::GetReturnValue::<
                        { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex },
                    >(info),
                    false,
                );
            }
        } else {
            ReturnValue::<Boolean>::Set_bool(
                &mut PropertyCallbackInfo::<Boolean>::GetReturnValue::<
                    { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex },
                >(info),
                true,
            );
        }
    }

    pub unsafe fn ArrayLengthSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::ArrayLengthSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn MakeArrayLengthInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::MakeAccessor(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            Some(Self::ArrayLengthGetter_plain),
            Some(Self::ArrayLengthSetter_plain),
        )
    }

    //
    // Accessors::ModuleNamespaceEntry
    //

    pub unsafe fn ModuleNamespaceEntryGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSModuleNamespace>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
                >(info)),
                false,
            )
            .internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        );
        let mut result = DirectHandle::<Object>::new();
        if JSModuleNamespace::GetExport(
            holder.op_arrow(),
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Name, String_>(
                Utils::OpenDirectHandle_Name_ptr(
                    Local::<crate::include::v8_primitive::Name>::op_deref(&raw const name),
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
        .internal_ToHandle_T_const_282_87837(&raw mut result)
        {
            ReturnValue::<Value>::Set_T::<Value>(
                &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Utils::ToLocal_DirectHandle_Object(result),
            );
        }
    }

    pub unsafe fn ModuleNamespaceEntryGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::ModuleNamespaceEntryGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ModuleNamespaceEntrySetter(
        name: Local<crate::include::v8_primitive::Name>,
        val: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let factory = Isolate::factory(isolate);
        let holder = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSModuleNamespace>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Boolean>::Holder::<
                    { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kHolderIndex },
                >(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if PropertyCallbackInfo::<Boolean>::v8_ShouldThrowOnError_const_7bdd9::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kShouldThrowOnErrorIndex },
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info)
        {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_Name::<JSModuleNamespace>(
                        factory,
                        message_template::kStrictReadOnlyProperty,
                        Utils::OpenDirectHandle_Name_ptr(
                            Local::<crate::include::v8_primitive::Name>::op_deref(&raw const name),
                            false,
                        ),
                        Object::TypeOf(isolate, DirectHandle::<Object>::new_T_669::<JSModuleNamespace>(holder)),
                        holder,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        } else {
            ReturnValue::<Boolean>::Set_bool(
                &mut PropertyCallbackInfo::<Boolean>::GetReturnValue::<
                    { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex },
                >(info),
                false,
            );
        }
    }

    pub unsafe fn ModuleNamespaceEntrySetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::ModuleNamespaceEntrySetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn MakeModuleNamespaceEntryInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::MakeAccessor(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            Some(Self::ModuleNamespaceEntryGetter_plain),
            Some(Self::ModuleNamespaceEntrySetter_plain),
        )
    }

    //
    // Accessors::StringLength
    //

    pub unsafe fn StringLengthGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let value = JSPrimitiveWrapper::value(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSPrimitiveWrapper>(
                Utils::OpenDirectHandle_Object_ptr(
                    Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
                        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
                    >(info)),
                    false,
                )
                .internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
        .base;
        let length = String_::length(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(value, SourceLocation::CurrentIfDebug())
                .op_arrow(),
        ) as i32;
        ReturnValue::<Value>::Set_i32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            length,
        );
    }

    pub unsafe fn StringLengthGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::StringLengthGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeStringLengthInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::MakeAccessor(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            Some(Self::StringLengthGetter_plain),
            None,
        )
    }

    //
    // Accessors::FunctionPrototype
    //

    pub unsafe fn FunctionPrototypeGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
                >(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let result = JSFunction::GetFunctionPrototype(isolate, function);
        ReturnValue::<Value>::Set_T::<Value>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_DirectHandle_Object(result),
        );
    }

    pub unsafe fn FunctionPrototypeGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::FunctionPrototypeGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn FunctionPrototypeSetter(
        name: Local<crate::include::v8_primitive::Name>,
        val: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value = Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const val) as *const Data, false);
        let object = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Boolean>::Holder::<
                    { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kHolderIndex },
                >(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        JSFunction::SetPrototype(isolate, object, value);
        ReturnValue::<Boolean>::Set_bool(
            &mut PropertyCallbackInfo::<Boolean>::GetReturnValue::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex },
            >(info),
            true,
        );
    }

    pub unsafe fn FunctionPrototypeSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::FunctionPrototypeSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn MakeFunctionPrototypeInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::MakeAccessor(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_prototype_string_dca74(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            Some(Self::FunctionPrototypeGetter_plain),
            Some(Self::FunctionPrototypeSetter_plain),
        )
    }

    //
    // Accessors::FunctionLength
    //

    pub unsafe fn FunctionLengthGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
                >(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length = JSFunction::length(function.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        ReturnValue::<Value>::Set_u32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            length,
        );
    }

    pub unsafe fn FunctionLengthGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::FunctionLengthGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeFunctionLengthInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::MakeAccessor(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            Some(Self::FunctionLengthGetter_plain),
            Some(Self::ReconfigureToDataProperty_plain),
        )
    }

    //
    // Accessors::FunctionName
    //

    pub unsafe fn FunctionNameGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
                >(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let result =
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(JSFunction::GetName(isolate, function));
        ReturnValue::<Value>::Set_T::<Value>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_DirectHandle_Object(result),
        );
    }

    pub unsafe fn FunctionNameGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::FunctionNameGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeFunctionNameInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::MakeAccessor(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_name_string_1aaa9(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            Some(Self::FunctionNameGetter_plain),
            Some(Self::ReconfigureToDataProperty_plain),
        )
    }
}

//
// Accessors::FunctionArguments
//

pub unsafe fn ArgumentsFromDeoptInfo(frame: *mut JavaScriptFrame, inlined_frame_index: i32) -> Handle<JSObject> {
    let isolate = StackFrame::isolate(frame as *const StackFrame);
    let factory = Isolate::factory(isolate);
    rt::local!(translated_values, TranslatedState);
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
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        Object,
        JSFunction,
    >(
        TranslatedValue::GetValue(TranslatedFrame_iterator::op_arrow(&raw mut iter)),
        SourceLocation::CurrentIfDebug(),
    ));
    TranslatedFrame_iterator::op_post_inc(&raw mut iter, 0);
    // Skip the receiver.
    TranslatedFrame_iterator::op_post_inc(&raw mut iter, 0);
    argument_count = argument_count.wrapping_sub(1);
    let arguments = Factory::NewArgumentsObject(factory, function, argument_count);
    let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            factory as *mut FactoryBase<Factory>,
            argument_count as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let mut i: i32 = 0;
    while i < argument_count {
        // If we materialize any object, we should deoptimize the frame because we
        // might alias an object that was eliminated by escape analysis.
        should_deoptimize = should_deoptimize
            || TranslatedValue::IsMaterializedObject(TranslatedFrame_iterator::op_arrow(&raw mut iter));
        let value = DirectHandle::<Object>::internal_new_T_674_f08ef(TranslatedValue::GetValue(
            TranslatedFrame_iterator::op_arrow(&raw mut iter),
        ));
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i as u32,
            value.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
        TranslatedFrame_iterator::op_post_inc(&raw mut iter, 0);
        i += 1;
    }
    JSObject::set_elements(
        arguments.internal_op_arrow_const_e867b().op_arrow(),
        <internal_Tagged_c3d49<FixedArrayBase>>::internal_new_T_768_2b277::<FixedArray>(
            array.internal_op_deref_const_6bcd5(),
        ),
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
) -> Handle<JSObject> {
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
    let function =
        DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(JavaScriptFrame::function(frame), isolate);
    let arguments = Factory::NewArgumentsObject(Isolate::factory(isolate), function, length as i32);
    let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    // Copy the parameters to the arguments object.
    for i in 0..length {
        let mut value: Tagged_Object =
            CommonFrameWithJSLinkage::GetParameter(frame as *const CommonFrameWithJSLinkage, i as i32);
        if IsTheHole(value) {
            // Generators currently use holes as dummy arguments when resuming.  We
            // must not leak those.
            Tagged_Object::op_assign(
                &raw mut value,
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i,
            value,
            kDefaultMode,
        );
    }
    JSObject::set_elements(
        arguments.internal_op_arrow_const_e867b().op_arrow(),
        <internal_Tagged_c3d49<FixedArrayBase>>::internal_new_T_768_2b277::<FixedArray>(
            array.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    // For optimized functions, the frame arguments may be outdated, so we should
    // update them with the deopt info, while keeping the length and extra
    // arguments from the actual frame.
    if CodeKindCanDeoptimize(Code::kind(StackFrame::LookupCode(frame as *const StackFrame).op_arrow())) && length > 0 {
        let arguments_from_deopt_info =
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(ArgumentsFromDeoptInfo(frame, function_index));
        let elements_from_deopt_info = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                JSObject::elements(arguments_from_deopt_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let common_length =
            length.min(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                elements_from_deopt_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            )));
        for i in 0..common_length {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    elements_from_deopt_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                kDefaultMode,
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
    pub unsafe fn FunctionGetArguments(frame: *mut JavaScriptFrame, inlined_jsframe_index: i32) -> Handle<JSObject> {
        let isolate = StackFrame::isolate(frame as *const StackFrame);
        let requested_frame_fp = StackFrame::fp(frame as *const StackFrame);
        // Forward a frame iterator to the requested frame. This is needed because we
        // potentially need for advance it to the inlined arguments frame later.
        {
            rt::local!(it, JavaScriptStackFrameIterator);
            JavaScriptStackFrameIterator::ctor(it, isolate);
            while !JavaScriptStackFrameIterator::done(it) {
                'next: {
                    if StackFrame::fp(JavaScriptStackFrameIterator::frame(it) as *const StackFrame)
                        != requested_frame_fp
                    {
                        break 'next;
                    }
                    return GetFrameArguments(isolate, it, inlined_jsframe_index);
                }
                JavaScriptStackFrameIterator::Advance(it);
            }
        }
        // Requested frame not found.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[inline]
pub unsafe fn AllowAccessToFunction(
    current_context: internal_Tagged_c3d49<Context>,
    function: internal_Tagged_c3d49<JSFunction>,
) -> bool {
    NativeContext::HasSameSecurityTokenAs(
        Context::native_context(current_context.op_arrow()).op_arrow(),
        Context::native_context(JSFunction::context(function.op_arrow()).op_arrow()),
    )
}

impl Accessors {
    /// Used to implement legacy .arguments and .caller.
    ///
    /// TODO(https://crbug.com/414525205): Move these out of accessors.
    pub unsafe fn GetLegacyFunctionArguments(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
    ) -> DirectHandle<Object> {
        let null_value = DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(
            FactoryBase::<Factory>::internal_null_value_df4cf(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        // Don't return arguments from another security context.
        if !AllowAccessToFunction(Isolate::context(isolate), function.internal_op_deref_const_6bcd5()) {
            return null_value;
        }
        if !SharedFunctionInfo::native(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ) {
            // Find the top invocation of the function by traversing frames.
            {
                rt::local!(it, JavaScriptStackFrameIterator);
                JavaScriptStackFrameIterator::ctor(it, isolate);
                while !JavaScriptStackFrameIterator::done(it) {
                    {
                        let frame = JavaScriptStackFrameIterator::frame(it);
                        rt::local!(summaries, FrameSummaries);
                        ((**(frame as *const *const CommonFrameWithJSLinkage_vtable)).Summarize)(
                            summaries,
                            frame as *const CommonFrameWithJSLinkage,
                            rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
                        );
                        let _summaries = rt::guard(summaries);
                        let mut i = FrameSummaries::size(summaries).wrapping_sub(1);
                        while i >= 0 {
                            let frame_function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(
                                FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(
                                    <base_SmallVector_fb147<FrameSummary, 3>>::op_index(
                                        &raw mut (*summaries).frames,
                                        i as usize,
                                    ),
                                )),
                            );
                            // Don't cross origins boundary we are not allowed to access.
                            if !AllowAccessToFunction(
                                Isolate::context(isolate),
                                frame_function.internal_op_deref_const_6bcd5(),
                            ) {
                                return null_value;
                            }
                            if frame_function
                                .internal_op_deref_const_6bcd5()
                                .base
                                .base
                                .op_eq::<1>(function.internal_op_deref_const_6bcd5().base.base)
                            {
                                return DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(
                                    GetFrameArguments(isolate, it, i),
                                );
                            }
                            i -= 1;
                        }
                    }
                    JavaScriptStackFrameIterator::Advance(it);
                }
            }
        }
        null_value
    }
}

//
// Accessors::FunctionCaller
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameFunctionIterator {
    pub isolate_: *mut Isolate,
    pub function_: DirectHandle<JSFunction>,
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
        (*this).function_ = DirectHandle::<JSFunction>::new();
        JavaScriptStackFrameIterator::ctor(&raw mut (*this).frame_iterator_, isolate);
        FrameSummaries::ctor(&raw mut (*this).summaries_);
        (*this).inlined_frame_index_ = -1;
        Self::GetFrames(this);
    }

    /// Iterate through functions until the first occurrence of 'function'.
    /// Returns true if one is found, and false if the iterator ends before.
    #[inline]
    pub unsafe fn Find(this: *mut Self, function: DirectHandle<JSFunction>) -> bool {
        loop {
            if !Self::next(this).internal_ToHandle_T_const_282_87837(&raw mut (*this).function_) {
                return false;
            }
            if (*this).function_.is_identical_to_711::<JSFunction>(function) {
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
    pub unsafe fn FindNextNonTopLevelNativeOrUserJavaScript(this: *mut Self) -> bool {
        loop {
            if !Self::next(this).internal_ToHandle_T_const_282_87837(&raw mut (*this).function_) {
                return false;
            }
            if !(SharedFunctionInfo::is_toplevel(
                JSFunction::shared((*this).function_.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ) || (!SharedFunctionInfo::native(
                JSFunction::shared((*this).function_.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ) && !SharedFunctionInfo::IsUserJavaScript(
                JSFunction::shared((*this).function_.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ))) {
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
    pub unsafe fn MaterializeFunction(this: *mut Self) -> DirectHandle<JSFunction> {
        if (*this).inlined_frame_index_ == 0 {
            return (*this).function_;
        }
        let frame = JavaScriptStackFrameIterator::frame(&raw const (*this).frame_iterator_);
        rt::local!(translated_values, TranslatedState);
        TranslatedState::ctor_JavaScriptFrame_ptr(translated_values, frame);
        let _translated_values = rt::guard(translated_values);
        TranslatedState::Prepare(translated_values, StackFrame::fp(frame as *const StackFrame));
        let translated_frame =
            TranslatedState::GetFrameFromJSFrameIndex(translated_values, (*this).inlined_frame_index_);
        let mut iter = TranslatedFrame::begin(translated_frame);
        // First value is the function.
        let should_deoptimize =
            TranslatedValue::IsMaterializedObject(TranslatedFrame_iterator::op_arrow(&raw mut iter));
        let value = DirectHandle::<Object>::internal_new_T_674_f08ef(TranslatedValue::GetValue(
            TranslatedFrame_iterator::op_arrow(&raw mut iter),
        ));
        if should_deoptimize {
            TranslatedState::StoreMaterializedValuesAndDeopt(translated_values, frame);
        }
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(value, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> MaybeDirectHandle<JSFunction> {
        loop {
            if (*this).inlined_frame_index_ <= 0 {
                if !JavaScriptStackFrameIterator::done(&raw const (*this).frame_iterator_) {
                    JavaScriptStackFrameIterator::Advance(&raw mut (*this).frame_iterator_);
                    <base_SmallVector_fb147<FrameSummary, 3>>::base_clear_d3e4b(&raw mut (*this).summaries_.frames);
                    (*this).inlined_frame_index_ = -1;
                    Self::GetFrames(this);
                }
                if (*this).inlined_frame_index_ == -1 {
                    return MaybeDirectHandle::<JSFunction>::new();
                }
            }
            (*this).inlined_frame_index_ = (*this).inlined_frame_index_.wrapping_sub(1);
            let next_function =
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(FrameSummary_JavaScriptFrameSummary::function(
                    FrameSummary::AsJavaScript(<base_SmallVector_fb147<FrameSummary, 3>>::op_index(
                        &raw mut (*this).summaries_.frames,
                        (*this).inlined_frame_index_ as usize,
                    )),
                ));
            // Don't cross origins boundary we are not allowed to access.
            if !AllowAccessToFunction(Isolate::context((*this).isolate_), next_function.internal_op_deref_const_6bcd5())
            {
                return MaybeDirectHandle::<JSFunction>::new();
            }
            return MaybeDirectHandle::<JSFunction>::new_T_259::<JSFunction>(next_function);
        }
    }

    #[inline]
    pub unsafe fn GetFrames(this: *mut Self) {
        if JavaScriptStackFrameIterator::done(&raw const (*this).frame_iterator_) {
            return;
        }
        let frame = JavaScriptStackFrameIterator::frame(&raw const (*this).frame_iterator_);
        {
            rt::temp!(t_1, FrameSummaries);
            ((**(frame as *const *const CommonFrameWithJSLinkage_vtable)).Summarize)(
                t_1.p(),
                frame as *const CommonFrameWithJSLinkage,
                rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
            );
            FrameSummaries::op_assign(&raw mut (*this).summaries_, t_1.live());
        }
        if FrameSummaries::size(&raw const (*this).summaries_) == 0 {
            // We skip method wrappers from summaries and stack traces, because
            // they are not interesting.
            return;
        }
        (*this).inlined_frame_index_ = FrameSummaries::size(&raw const (*this).summaries_);
    }
}

pub unsafe fn FindCaller(isolate: *mut Isolate, function: DirectHandle<JSFunction>) -> MaybeDirectHandle<JSFunction> {
    rt::local!(it, FrameFunctionIterator);
    FrameFunctionIterator::ctor(it, isolate);
    let _it = rt::guard(it);
    if SharedFunctionInfo::native(
        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    ) {
        return MaybeDirectHandle::<JSFunction>::new();
    }
    // Find the function from the frames. Return null in case no frame
    // corresponding to the given function was found.
    if !FrameFunctionIterator::Find(it, function) {
        return MaybeDirectHandle::<JSFunction>::new();
    }
    // Find previously called non-toplevel function that is also a user-land
    // JavaScript function (or the entry point into native JavaScript builtins
    // in case such a builtin was the caller).
    if !FrameFunctionIterator::FindNextNonTopLevelNativeOrUserJavaScript(it) {
        return MaybeDirectHandle::<JSFunction>::new();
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
        JSFunction::shared(caller.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    )) {
        return MaybeDirectHandle::<JSFunction>::new();
    }
    // Don't cross origins boundary we are not allowed to access.
    if !AllowAccessToFunction(Isolate::context(isolate), caller.internal_op_deref_const_6bcd5()) {
        return MaybeDirectHandle::<JSFunction>::new();
    }
    MaybeDirectHandle::<JSFunction>::new_T_259::<JSFunction>(caller)
}

impl Accessors {
    pub unsafe fn GetLegacyFunctionCaller(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
    ) -> DirectHandle<Object> {
        let maybe_caller = FindCaller(isolate, function);
        let mut caller = DirectHandle::<JSFunction>::new();
        // We don't support caller access with correctness fuzzing.
        let result: DirectHandle<Object> = if !(*v8_flags.p()).correctness_fuzzer_suppressions.to_bool()
            && maybe_caller.internal_ToHandle_T_const_282_87837(&raw mut caller)
        {
            DirectHandle::<Object>::new_T_669::<JSFunction>(caller)
        } else {
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        };
        result
    }

    //
    // Accessors::BoundFunctionLength
    //

    pub unsafe fn BoundFunctionLengthGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSBoundFunction>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
                >(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let mut length: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(&JSBoundFunction::GetLength(isolate, function), &raw mut length) {
            return;
        }
        ReturnValue::<Value>::Set_u32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            length,
        );
    }

    pub unsafe fn BoundFunctionLengthGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::BoundFunctionLengthGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeBoundFunctionLengthInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::MakeAccessor(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            Some(Self::BoundFunctionLengthGetter_plain),
            Some(Self::ReconfigureToDataProperty_plain),
        )
    }

    //
    // Accessors::BoundFunctionName
    //

    pub unsafe fn BoundFunctionNameGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSBoundFunction>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
                >(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let mut result = DirectHandle::<Object>::new();
        if !JSBoundFunction::GetName(isolate, function).internal_ToHandle_T_const_35_89ab9::<Object>(&raw mut result) {
            return;
        }
        ReturnValue::<Value>::Set_T::<Value>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_DirectHandle_Object(result),
        );
    }

    pub unsafe fn BoundFunctionNameGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::BoundFunctionNameGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeBoundFunctionNameInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::MakeAccessor(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_name_string_1aaa9(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            Some(Self::BoundFunctionNameGetter_plain),
            Some(Self::ReconfigureToDataProperty_plain),
        )
    }

    //
    // Accessors::WrappedFunctionLength
    //

    pub unsafe fn WrappedFunctionLengthGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSWrappedFunction>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
                >(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let mut length: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(&JSWrappedFunction::GetLength(isolate, function), &raw mut length) {
            return;
        }
        ReturnValue::<Value>::Set_u32(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            length,
        );
    }

    pub unsafe fn WrappedFunctionLengthGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::WrappedFunctionLengthGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeWrappedFunctionLengthInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::MakeAccessor(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_length_string_e82f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            Some(Self::WrappedFunctionLengthGetter_plain),
            Some(Self::ReconfigureToDataProperty_plain),
        )
    }

    //
    // Accessors::InstantiateLazyFunction
    //

    pub unsafe fn InstantiateLazyClosureGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let holder = Utils::OpenDirectHandle_Object_ptr(
            Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            >(info)),
            false,
        );
        let property_name = Utils::OpenDirectHandle_Name_ptr(
            Local::<crate::include::v8_primitive::Name>::op_deref(&raw const name),
            false,
        );
        let mut infos = <internal_Tagged_c3d49<PrototypeSharedClosureInfo>>::new();
        if !Map::TryGetPrototypeSharedClosureInfo(
            HeapObject::map(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
            &raw mut infos,
        ) {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        let description = DirectHandle::<ObjectBoilerplateDescription>::internal_new_T_Isolate_ptr_439a9(
            PrototypeSharedClosureInfo::boilerplate_description(infos.op_arrow()),
            isolate,
        );
        let mut sfi = DirectHandle::<SharedFunctionInfo>::new();
        let mut found = false;
        let properties_count = ObjectBoilerplateDescription::boilerplate_properties_count(
            description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        for i in 0..properties_count {
            if ObjectBoilerplateDescription::name(description.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i)
                .base
                .base
                .op_eq::<1>(property_name.internal_op_deref_const_6bcd5().base.base)
            {
                let value = ObjectBoilerplateDescription::value(
                    description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    i,
                );
                sfi = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                        value,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                found = true;
                break;
            }
        }
        rt::check!(found, V8_Fatal, c"found");
        let feedback_cell = DirectHandle::<FeedbackCell>::internal_new_T_Isolate_ptr_439a9(
            <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::internal_get_u32_const_9340b(
                PrototypeSharedClosureInfo::closure_feedback_cell_array(infos.op_arrow()).op_arrow()
                    as *const TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>,
                SharedFunctionInfo::feedback_slot(sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32,
            ),
            isolate,
        );
        let value: DirectHandle<JSFunction> = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_1,
                isolate,
                sfi,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Context>(
                    PrototypeSharedClosureInfo::context(infos.op_arrow()),
                    isolate,
                ),
            );
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(
                Factory_JSFunctionBuilder::set_allocation_type(
                    Factory_JSFunctionBuilder::set_feedback_cell(t_1, feedback_cell),
                    allocation_type::kYoung,
                ),
            ))
        };
        ReturnValue::<Value>::Set_T::<Function>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_DirectHandle_JSFunction(value),
        );
    }

    pub unsafe fn InstantiateLazyClosureGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::InstantiateLazyClosureGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeInstantiateLazyClosureInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        let info = Self::MakeAccessor(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            Some(Self::InstantiateLazyClosureGetter_plain),
            None,
        );
        AccessorInfo::set_getter_side_effect_type(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            side_effect_type::kHasNoSideEffect,
        );
        AccessorInfo::set_replace_on_access(info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        info
    }

    //
    // Accessors::ValueUnavailable
    //

    pub unsafe fn ValueUnavailableGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewReferenceError_MessageTemplate_T_1091_d8bc3::<Name>(
                    Isolate::factory(isolate),
                    message_template::kAccessedUnavailableVariable,
                    Utils::OpenDirectHandle_Name_ptr(
                        Local::<crate::include::v8_primitive::Name>::op_deref(&raw const name),
                        false,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }

    pub unsafe fn ValueUnavailableGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::ValueUnavailableGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn ValueUnavailableSetter(
        name: Local<crate::include::v8_primitive::Name>,
        val: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::GetIsolate::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewReferenceError_MessageTemplate_T_1091_d8bc3::<Name>(
                    Isolate::factory(isolate),
                    message_template::kAccessedUnavailableVariable,
                    Utils::OpenDirectHandle_Name_ptr(
                        Local::<crate::include::v8_primitive::Name>::op_deref(&raw const name),
                        false,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }

    pub unsafe fn ValueUnavailableSetter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::ValueUnavailableSetter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn MakeValueUnavailableInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::MakeAccessor(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            Some(Self::ValueUnavailableGetter_plain),
            Some(Self::ValueUnavailableSetter_plain),
        )
    }

    //
    // Accessors::WrappedFunctionName
    //

    pub unsafe fn WrappedFunctionNameGetter(
        name: Local<crate::include::v8_primitive::Name>,
        info: *const PropertyCallbackInfo<Value>,
    ) {
        let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSWrappedFunction>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&PropertyCallbackInfo::<Value>::Holder::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
                >(info)),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let mut result = DirectHandle::<Object>::new();
        if !JSWrappedFunction::GetName(isolate, function).internal_ToHandle_T_const_35_89ab9::<Object>(&raw mut result)
        {
            return;
        }
        ReturnValue::<Value>::Set_T::<Value>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Utils::ToLocal_DirectHandle_Object(result),
        );
    }

    pub unsafe fn WrappedFunctionNameGetter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::WrappedFunctionNameGetter(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeWrappedFunctionNameInfo(isolate: *mut Isolate) -> DirectHandle<AccessorInfo> {
        Self::MakeAccessor(
            isolate,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_name_string_1aaa9(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            Some(Self::WrappedFunctionNameGetter_plain),
            Some(Self::ReconfigureToDataProperty_plain),
        )
    }

    //
    // Accessors::ErrorStack
    //

    pub unsafe fn ErrorStackGetter(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut formatted_stack = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let maybe_error_object = Utils::OpenDirectHandle_Object_ptr(
            Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
            >(info)),
            false,
        );
        if IsJSObject_Tagged_HeapObject(maybe_error_object.internal_op_deref_const_6bcd5().base) {
            if !ErrorUtils::GetFormattedStack(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                    maybe_error_object,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
            .internal_ToHandle_T_const_282_87837(&raw mut formatted_stack)
            {
                return;
            }
        }
        let result = Utils::ToLocal_DirectHandle_Object(formatted_stack);
        rt::check!(
            Data::IsValue(Local::<Value>::op_arrow(&raw const result) as *const Data),
            V8_Fatal,
            c"result->IsValue()"
        );
        ReturnValue::<Value>::Set_T::<Value>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            result,
        );
    }

    pub unsafe fn ErrorStackSetter(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        let maybe_error_object = Utils::OpenDirectHandle_Object_ptr(
            Local::<crate::include::v8_object::Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
            >(info)),
            false,
        );
        if IsJSObject_Tagged_HeapObject(maybe_error_object.internal_op_deref_const_6bcd5().base) {
            let value = FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0);
            ErrorUtils::SetFormattedStack(
                isolate,
                internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                    maybe_error_object,
                    SourceLocation::CurrentIfDebug(),
                ),
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(
                    Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const value) as *const Data, false),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
    }
}

// Accessors contains all predefined proxy accessors.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Accessors {
    pub _empty: u8,
}

impl Accessors {
    pub unsafe fn ReconfigureToDataProperty_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::ReconfigureToDataProperty(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub const kAccessorInfoCount: i32 = 13;

    pub const kAccessorGetterCount: i32 = 0;

    pub const kAccessorSetterCount: i32 = 5;

    pub const kAccessorCallbackCount: i32 = 2;
}
