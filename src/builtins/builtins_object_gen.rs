// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-object-gen.cc, src/builtins/builtins-object-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{
    BitField_bool_20_1, BitField_bool_21_1, BitField_bool_24_1, BitField_bool_27_1, BitField_i32_10_10,
};
use crate::src::builtins::builtins::{Builtins, Generate};
use crate::src::builtins::builtins_descriptors::{
    Builtin_ObjectAssign_InterfaceDescriptor, Builtin_ObjectAssign_InterfaceDescriptor_ParameterIndices,
    Builtin_ObjectCreate_InterfaceDescriptor, Builtin_ObjectCreate_InterfaceDescriptor_ParameterIndices,
    Builtin_ObjectEntries_InterfaceDescriptor, Builtin_ObjectEntries_InterfaceDescriptor_ParameterIndices,
    Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor,
    Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor_ParameterIndices,
    Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor,
    Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor_ParameterIndices, Builtin_ObjectHasOwn_InterfaceDescriptor,
    Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices, Builtin_ObjectIs_InterfaceDescriptor,
    Builtin_ObjectIs_InterfaceDescriptor_ParameterIndices, Builtin_ObjectKeys_InterfaceDescriptor,
    Builtin_ObjectKeys_InterfaceDescriptor_ParameterIndices, Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor,
    Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor_ParameterIndices,
    Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor,
    Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor_ParameterIndices,
    Builtin_ObjectValues_InterfaceDescriptor, Builtin_ObjectValues_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::__functional::function::__Cr_function_fn_12ddf;
use crate::src::builtins::copies::lib::__optional::optional::{
    optional_TNode_AllocationSite, optional_TNode_FixedArray, optional_TNode_HeapObject, optional_TNode_IntPtrT,
    optional_TNode_Map,
};
use crate::src::builtins::copies::lib::__utility::pair::pair_TNode_JSArray_1f9d;
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_04028, __Cr_source_location___impl_value_08ce1,
    __Cr_source_location___impl_value_09768, __Cr_source_location___impl_value_0ac04,
    __Cr_source_location___impl_value_0c023, __Cr_source_location___impl_value_0ca08,
    __Cr_source_location___impl_value_10db3, __Cr_source_location___impl_value_118b5,
    __Cr_source_location___impl_value_1954d, __Cr_source_location___impl_value_20c3c,
    __Cr_source_location___impl_value_218ee, __Cr_source_location___impl_value_27bef,
    __Cr_source_location___impl_value_29383, __Cr_source_location___impl_value_29fbb,
    __Cr_source_location___impl_value_2a33d, __Cr_source_location___impl_value_2b58e,
    __Cr_source_location___impl_value_2df93, __Cr_source_location___impl_value_350e7,
    __Cr_source_location___impl_value_3a7c3, __Cr_source_location___impl_value_3e435,
    __Cr_source_location___impl_value_40b83, __Cr_source_location___impl_value_42e04,
    __Cr_source_location___impl_value_4491d, __Cr_source_location___impl_value_472a4,
    __Cr_source_location___impl_value_477d9, __Cr_source_location___impl_value_48509,
    __Cr_source_location___impl_value_4949a, __Cr_source_location___impl_value_4b8e9,
    __Cr_source_location___impl_value_4d729, __Cr_source_location___impl_value_523b7,
    __Cr_source_location___impl_value_5551e, __Cr_source_location___impl_value_59dbf,
    __Cr_source_location___impl_value_5acb3, __Cr_source_location___impl_value_5b6d9,
    __Cr_source_location___impl_value_614a2, __Cr_source_location___impl_value_644be,
    __Cr_source_location___impl_value_6bbc3, __Cr_source_location___impl_value_723da,
    __Cr_source_location___impl_value_75309, __Cr_source_location___impl_value_75ef2,
    __Cr_source_location___impl_value_76cc0, __Cr_source_location___impl_value_7a2ef,
    __Cr_source_location___impl_value_7e0b7, __Cr_source_location___impl_value_82b26,
    __Cr_source_location___impl_value_83819, __Cr_source_location___impl_value_84d56,
    __Cr_source_location___impl_value_85b5a, __Cr_source_location___impl_value_8db8a,
    __Cr_source_location___impl_value_9070e, __Cr_source_location___impl_value_91eee,
    __Cr_source_location___impl_value_95882, __Cr_source_location___impl_value_98411,
    __Cr_source_location___impl_value_99cd7, __Cr_source_location___impl_value_9cf07,
    __Cr_source_location___impl_value_a360c, __Cr_source_location___impl_value_a3ee2,
    __Cr_source_location___impl_value_a4351, __Cr_source_location___impl_value_a53b2,
    __Cr_source_location___impl_value_a59d8, __Cr_source_location___impl_value_a6051,
    __Cr_source_location___impl_value_a64d7, __Cr_source_location___impl_value_b2587,
    __Cr_source_location___impl_value_b2d51, __Cr_source_location___impl_value_b8a8e,
    __Cr_source_location___impl_value_b9c81, __Cr_source_location___impl_value_bb91f,
    __Cr_source_location___impl_value_bf9b0, __Cr_source_location___impl_value_c0bee,
    __Cr_source_location___impl_value_c12a1, __Cr_source_location___impl_value_c6a4c,
    __Cr_source_location___impl_value_c7c9c, __Cr_source_location___impl_value_cb3ba,
    __Cr_source_location___impl_value_cb8d5, __Cr_source_location___impl_value_d3165,
    __Cr_source_location___impl_value_d74a1, __Cr_source_location___impl_value_d9de0,
    __Cr_source_location___impl_value_d9e02, __Cr_source_location___impl_value_daa65,
    __Cr_source_location___impl_value_dbebd, __Cr_source_location___impl_value_e7cc7,
    __Cr_source_location___impl_value_e9692, __Cr_source_location___impl_value_f88f7,
    __Cr_source_location___impl_value_f8f80, __Cr_source_location___impl_value_fd9ab,
    __Cr_source_location___impl_value_fe6d4, __Cr_source_location___impl_value_fecdd,
};
use crate::src::builtins::copies::lib::tuple::{tie_TNode_JSArray_bea5, tuple_d86c};
use crate::src::builtins::copies::src::base::flags::Flags_AllocationFlag_u8;
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_JSAnyNotSmi, TNode_JSReceiver, TNode_Name, TNode_NativeContext, TNode_PropertyDescriptorObject,
    TNode_ReadOnly_InternalizedString, TNode_Union_FeedbackVector_Undefined, TNode_Union_FixedArray_PropertyArray,
    TNode_Union_Undefined_JSObject, TNode_f673,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_34a6, CodeAssembler_CheckedNode_FixedArrayBase_1, CodeAssembler_CheckedNode_HeapObject_1,
    CodeAssembler_CheckedNode_JSAnyNotSmi_1, CodeAssembler_CheckedNode_JSAny_1, CodeAssembler_CheckedNode_JSReceiver_1,
    CodeAssembler_CheckedNode_MaybeObject_1, CodeAssembler_CheckedNode_Name_1, CodeAssembler_CheckedNode_Object_1,
    TypedCodeAssemblerVariable_FixedArrayBase, TypedCodeAssemblerVariable_HeapObject,
    TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_JSAnyNotSmi, TypedCodeAssemblerVariable_JSObject,
    TypedCodeAssemblerVariable_Map, TypedCodeAssemblerVariable_Name, TypedCodeAssemblerVariable_Smi,
    TypedCodeAssemblerVariable_String_, TypedCodeAssemblerVariable_Uint32T,
    TypedCodeAssemblerVariable_Union_Undefined_JSObject,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, code_stub_assembler_allocation_flag, code_stub_assembler_same_value_mode,
};
use crate::src::codegen::interface_descriptors::{
    CompareDescriptor, CompareDescriptor_ParameterIndices, Compare_BaselineDescriptor,
    Compare_BaselineDescriptor_ParameterIndices, Compare_WithFeedbackDescriptor,
    Compare_WithFeedbackDescriptor_ParameterIndices, CreateGeneratorObjectDescriptor,
    CreateGeneratorObjectDescriptor_ParameterIndices, CreateIterResultObjectDescriptor,
    CreateIterResultObjectDescriptor_ParameterIndices, HasPropertyDescriptor, HasPropertyDescriptor_ParameterIndices,
    ObjectToStringDescriptor, ObjectToStringDescriptor_ParameterIndices, OrdinaryGetOwnPropertyDescriptorDescriptor,
    OrdinaryGetOwnPropertyDescriptorDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_BoolT, TNode_Boolean, TNode_Context, TNode_FixedArray, TNode_FixedArrayBase, TNode_HeapObject,
    TNode_Int32T, TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_JSArray, TNode_JSFunction, TNode_JSObject,
    TNode_Map, TNode_MaybeObject, TNode_Object, TNode_String_, TNode_Uint32T, TNode_UintPtrT, TNode_Word32T,
    TNode_WordT,
};
use crate::src::common::globals::{branch_hint, goto_hint, kSystemPointerSizeLog2};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable,
    CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable_Object, check_bounds,
};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_b6da7;
use crate::src::copies::lib::__optional::optional::optional_TNode_Object;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_Name;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::NameDictionary;
use crate::src::objects::elements_kind::{HOLEY_ELEMENTS, PACKED_ELEMENTS};
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
use crate::src::objects::instance_type::{
    InstanceType, JS_API_OBJECT_TYPE, JS_ARGUMENTS_OBJECT_TYPE, JS_ARRAY_TYPE, JS_ASYNC_GENERATOR_OBJECT_TYPE,
    JS_DATE_TYPE, JS_ERROR_TYPE, JS_OBJECT_TYPE, JS_PRIMITIVE_WRAPPER_TYPE, JS_PROXY_TYPE, JS_REG_EXP_TYPE,
    JS_SPECIAL_API_OBJECT_TYPE,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncGeneratorObject, JSGeneratorObject};
use crate::src::objects::js_objects::{JSAccessorPropertyDescriptor, JSDataPropertyDescriptor, JSIteratorResult};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::property_details::{DONT_ENUM, PropertyDetails, kInvalidEnumCacheSentinel, property_kind};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::transitions::{SideStepTransition, TransitionArray, side_step_transition_kind};
use crate::src::objects::type_hints::STRING_ADD_CHECK_NONE;
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use std::mem::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectEntriesValuesBuiltinsAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl ObjectEntriesValuesBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }
}

pub type ObjectEntriesValuesBuiltinsAssembler_CollectType = u32;
impl ObjectEntriesValuesBuiltinsAssembler {
    pub const kEntries: ObjectEntriesValuesBuiltinsAssembler_CollectType = 0;
    pub const kValues: ObjectEntriesValuesBuiltinsAssembler_CollectType = 1;

    #[inline]
    pub unsafe fn LoadPropertyKind(this: *mut Self, details: TNode_Uint32T) -> TNode_Uint32T {
        CodeStubAssembler::DecodeWord32_BitField_PropertyKind_0_1(
            &raw mut (*this).base.base,
            TNode_Word32T::new_Uint32T(details),
        )
    }
}

impl ObjectBuiltinsAssembler {
    pub unsafe fn ReturnToStringFormat(this: *mut Self, context: TNode_Context, string: TNode_String_) {
        let lhs = CodeAssembler::StringConstant(&raw mut (*this).base.base_CodeAssembler, c"[object ".as_ptr());
        let rhs = CodeAssembler::StringConstant(&raw mut (*this).base.base_CodeAssembler, c"]".as_ptr());
        let builtin = Builtins::StringAdd(STRING_ADD_CHECK_NONE);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Object_830d(
                &raw mut (*this).base.base_CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                CodeAssembler::CallBuiltin_Object_b753(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin,
                    TNode_Object::new_Context(context),
                    lhs,
                    string,
                ),
                rhs,
            ),
        );
    }

    pub unsafe fn ConstructAccessorDescriptor(
        this: *mut Self,
        context: TNode_Context,
        getter: TNode_Object,
        setter: TNode_Object,
        enumerable: TNode_BoolT,
        configurable: TNode_BoolT,
    ) -> TNode_JSObject {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
                Context::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let js_desc = CodeStubAssembler::AllocateJSObjectFromMap(
            this as *mut CodeStubAssembler,
            map,
            optional_TNode_HeapObject::new_nullopt_t(nullopt),
            optional_TNode_FixedArray::new_nullopt_t(nullopt),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kNoSlackTracking,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(js_desc),
            JSAccessorPropertyDescriptor::kGetOffset as i32,
            getter,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(js_desc),
            JSAccessorPropertyDescriptor::kSetOffset as i32,
            setter,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Boolean(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(js_desc),
            JSAccessorPropertyDescriptor::kEnumerableOffset as i32,
            CodeStubAssembler::SelectBooleanConstant(this as *mut CodeStubAssembler, enumerable),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Boolean(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(js_desc),
            JSAccessorPropertyDescriptor::kConfigurableOffset as i32,
            CodeStubAssembler::SelectBooleanConstant(this as *mut CodeStubAssembler, configurable),
        );
        js_desc
    }

    pub unsafe fn ConstructDataDescriptor(
        this: *mut Self,
        context: TNode_Context,
        value: TNode_Object,
        writable: TNode_BoolT,
        enumerable: TNode_BoolT,
        configurable: TNode_BoolT,
    ) -> TNode_JSObject {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
                Context::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let js_desc = CodeStubAssembler::AllocateJSObjectFromMap(
            this as *mut CodeStubAssembler,
            map,
            optional_TNode_HeapObject::new_nullopt_t(nullopt),
            optional_TNode_FixedArray::new_nullopt_t(nullopt),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kNoSlackTracking,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(js_desc),
            JSDataPropertyDescriptor::kValueOffset as i32,
            value,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Boolean(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(js_desc),
            JSDataPropertyDescriptor::kWritableOffset as i32,
            CodeStubAssembler::SelectBooleanConstant(this as *mut CodeStubAssembler, writable),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Boolean(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(js_desc),
            JSDataPropertyDescriptor::kEnumerableOffset as i32,
            CodeStubAssembler::SelectBooleanConstant(this as *mut CodeStubAssembler, enumerable),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Boolean(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(js_desc),
            JSDataPropertyDescriptor::kConfigurableOffset as i32,
            CodeStubAssembler::SelectBooleanConstant(this as *mut CodeStubAssembler, configurable),
        );
        js_desc
    }
}

impl ObjectEntriesValuesBuiltinsAssembler {
    pub unsafe fn IsPropertyEnumerable(this: *mut Self, details: TNode_Uint32T) -> TNode_BoolT {
        let attributes = CodeStubAssembler::DecodeWord32_BitField_PropertyAttributes_2_3(
            &raw mut (*this).base.base,
            TNode_Word32T::new_Uint32T(details),
        );
        CodeStubAssembler::IsNotSetWord32(&raw mut (*this).base.base, TNode_Word32T::new_Uint32T(attributes), DONT_ENUM)
    }

    pub unsafe fn IsPropertyKindAccessor(this: *mut Self, kind: TNode_Uint32T) -> TNode_BoolT {
        CodeAssembler::Word32Equal_TNode_Word32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Word32T::new_Uint32T(kind),
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base.base_CodeAssembler,
                property_kind::kAccessor,
            )),
        )
    }

    pub unsafe fn IsPropertyKindData(this: *mut Self, kind: TNode_Uint32T) -> TNode_BoolT {
        CodeAssembler::Word32Equal_TNode_Word32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Word32T::new_Uint32T(kind),
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base.base_CodeAssembler,
                property_kind::kData,
            )),
        )
    }

    pub unsafe fn GetOwnValuesOrEntries(
        this: *mut Self,
        context: TNode_Context,
        maybe_object: TNode_Object,
        collect_type: ObjectEntriesValuesBuiltinsAssembler_CollectType,
    ) {
        let receiver = CodeStubAssembler::ToObject_Inline(&raw mut (*this).base.base, context, maybe_object);
        let mut if_call_runtime_with_fast_path = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_call_runtime_with_fast_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_call_runtime_with_fast_path = rt::guard(&raw mut if_call_runtime_with_fast_path);
        let mut if_call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_call_runtime,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_call_runtime = rt::guard(&raw mut if_call_runtime);
        let mut if_no_properties = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_no_properties,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_no_properties = rt::guard(&raw mut if_no_properties);
        let map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSReceiver(receiver));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSObjectMap(&raw mut (*this).base.base, map)),
            &raw mut if_call_runtime,
            goto_hint::kNone,
        );
        CodeStubAssembler::GotoIfMapHasSlowProperties(&raw mut (*this).base.base, map, &raw mut if_call_runtime);
        let object =
            CodeAssembler_CheckedNode_JSReceiver_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_JSReceiver(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        let elements = CodeStubAssembler::LoadElements(&raw mut (*this).base.base, object);
        // If the object has elements, we treat it as slow case.
        // So, we go to runtime call.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptyFixedArray(
                &raw mut (*this).base.base,
                TNode_Object::new_FixedArrayBase(elements),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dbebd.p() }),
            )),
            &raw mut if_call_runtime_with_fast_path,
            goto_hint::kNone,
        );
        let result = Self::FastGetOwnValuesOrEntries(
            this,
            context,
            object,
            &raw mut if_call_runtime_with_fast_path,
            &raw mut if_no_properties,
            collect_type,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSArray(result),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_no_properties);
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let array_map =
            CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, PACKED_ELEMENTS, native_context);
        let empty_array =
            CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__cac9a(
                &raw mut (*this).base.base,
                PACKED_ELEMENTS,
                array_map,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSArray(empty_array),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_call_runtime_with_fast_path);
        // In slow case, we simply call runtime.
        if collect_type as i32 == Self::kEntries as i32 {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_TNode_JSObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Runtime::kObjectEntries,
                    TNode_Object::new_Context(context),
                    object,
                ),
            );
        } else {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_TNode_JSObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Runtime::kObjectValues,
                    TNode_Object::new_Context(context),
                    object,
                ),
            );
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_call_runtime);
        // In slow case, we simply call runtime.
        if collect_type as i32 == Self::kEntries as i32 {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_TNode_JSReceiver(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Runtime::kObjectEntriesSkipFastPath,
                    TNode_Object::new_Context(context),
                    receiver,
                ),
            );
        } else {
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_TNode_JSReceiver(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Runtime::kObjectValuesSkipFastPath,
                    TNode_Object::new_Context(context),
                    receiver,
                ),
            );
        }
    }

    pub unsafe fn FastGetOwnValuesOrEntries(
        this: *mut Self,
        context: TNode_Context,
        object: TNode_JSObject,
        if_call_runtime_with_fast_path: *mut CodeAssemblerLabel,
        if_no_properties: *mut CodeAssemblerLabel,
        collect_type: ObjectEntriesValuesBuiltinsAssembler_CollectType,
    ) -> TNode_JSArray {
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let array_map =
            CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, PACKED_ELEMENTS, native_context);
        let map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSObject(object));
        let bit_field3 = CodeStubAssembler::LoadMapBitField3(&raw mut (*this).base.base, map);
        let mut if_has_enum_cache = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_has_enum_cache,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_has_enum_cache = rt::guard(&raw mut if_has_enum_cache);
        let mut if_not_has_enum_cache = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_has_enum_cache,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_has_enum_cache = rt::guard(&raw mut if_not_has_enum_cache);
        let mut collect_entries = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut collect_entries,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _collect_entries = rt::guard(&raw mut collect_entries);
        let object_enum_length = CodeAssembler::Signed(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWordFromWord32_BitField_i32_0_10(
                &raw mut (*this).base.base,
                TNode_Word32T::new_Uint32T(bit_field3),
            )),
        );
        let has_enum_cache = CodeAssembler::WordNotEqual(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_WordT::new_IntPtrT(object_enum_length),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                kInvalidEnumCacheSentinel as isize,
            )),
        );
        // In case, we found enum_cache in object,
        // we use it as array_length because it has same size for
        // Object.(entries/values) result array object length.
        // So object_enum_length use less memory space than
        // NumberOfOwnDescriptorsBits value.
        // And in case, if enum_cache_not_found,
        // we call runtime and initialize enum_cache for subsequent call of
        // CSA fast path.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(has_enum_cache),
            &raw mut if_has_enum_cache,
            if_call_runtime_with_fast_path,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_has_enum_cache);
        {
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(object_enum_length),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        0,
                    )),
                )),
                if_no_properties,
                goto_hint::kNone,
            );
            let values_or_entries = CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
                &mut CodeAssembler::Cast_FixedArrayBase(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::AllocateFixedArray_IntPtrT(
                        &raw mut (*this).base.base,
                        PACKED_ELEMENTS,
                        object_enum_length,
                        Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                        optional_TNode_Map::new(nullopt),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            // If in case we have enum_cache,
            // we can't detect accessor of object until loop through descriptors.
            // So if object might have accessor,
            // we will remain invalid addresses of FixedArray.
            // Because in that case, we need to jump to runtime call.
            // So the array filled by the-hole even if enum_cache exists.
            CodeStubAssembler::FillFixedArrayWithValue_IntPtrT(
                &raw mut (*this).base.base,
                PACKED_ELEMENTS,
                values_or_entries,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                object_enum_length,
                root_index::kTheHoleValue,
            );
            let mut var_result_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut var_result_index,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_result_index = rt::guard(&raw mut var_result_index);
            let mut var_descriptor_number = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut var_descriptor_number,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_descriptor_number = rt::guard(&raw mut var_descriptor_number);
            // Let desc be ? O.[[GetOwnProperty]](key).
            let descriptors = CodeStubAssembler::LoadMapDescriptors(&raw mut (*this).base.base, map);
            let mut loop_ = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                &raw mut loop_,
                &raw mut (*this).base.base.base_CodeAssembler,
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[
                        &raw mut var_descriptor_number as *mut CodeAssemblerVariable,
                        &raw mut var_result_index as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 2,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop = rt::guard(&raw mut loop_);
            let mut after_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut after_loop,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _after_loop = rt::guard(&raw mut after_loop);
            let mut next_descriptor = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next_descriptor,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_descriptor = rt::guard(&raw mut next_descriptor);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(
                        &raw const var_descriptor_number,
                    )),
                    TNode_WordT::new_IntPtrT(object_enum_length),
                )),
                &raw mut after_loop,
                &raw mut loop_,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut loop_);
            {
                let descriptor_entry = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_descriptor_number);
                let next_key = CodeStubAssembler::LoadKeyByDescriptorEntry_TNode_IntPtrT(
                    &raw mut (*this).base.base,
                    descriptors,
                    descriptor_entry,
                );
                // Skip Symbols.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsSymbol(
                        &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                        TNode_HeapObject::new_Name(next_key),
                    )),
                    &raw mut next_descriptor,
                    goto_hint::kNone,
                );
                let details = CodeStubAssembler::LoadDetailsByDescriptorEntry_TNode_IntPtrT(
                    &raw mut (*this).base.base,
                    descriptors,
                    descriptor_entry,
                );
                let kind = Self::LoadPropertyKind(this, details);
                // If property is accessor, we escape fast path and call runtime.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(Self::IsPropertyKindAccessor(this, kind)),
                    if_call_runtime_with_fast_path,
                    goto_hint::kNone,
                );
                // If desc is not undefined and desc.[[Enumerable]] is true, then skip to
                // the next descriptor.
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(Self::IsPropertyEnumerable(this, details)),
                    &raw mut next_descriptor,
                    goto_hint::kNone,
                );
                let mut var_property_value = rt::room!(TypedCodeAssemblerVariable_Object);
                TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
                    &raw mut var_property_value,
                    TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                        &raw mut (*this).base.base,
                    )),
                    &raw mut (*this).base.base.base_CodeAssembler,
                );
                let _var_property_value = rt::guard(&raw mut var_property_value);
                let descriptor_name_index = CodeStubAssembler::ToKeyIndex_DescriptorArray(
                    &raw mut (*this).base.base,
                    CodeAssembler::Unsigned_TNode_Word32T(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateIntPtrToInt32(
                            &raw mut (*this).base.base,
                            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_descriptor_number),
                        )),
                    ),
                );
                // Let value be ? Get(O, key).
                CodeStubAssembler::LoadPropertyFromFastObject(
                    &raw mut (*this).base.base,
                    TNode_HeapObject::new_JSObject(object),
                    map,
                    descriptors,
                    descriptor_name_index,
                    details,
                    &raw mut var_property_value,
                );
                // If kind is "value", append value to properties.
                let mut value = TypedCodeAssemblerVariable_Object::value(&raw const var_property_value);
                if collect_type as i32 == Self::kEntries as i32 {
                    // Let entry be CreateArrayFromList(« key, value »).
                    let mut array = TNode_JSArray::new();
                    let mut elements = TNode_FixedArrayBase::new();
                    let mut t_2: pair_TNode_JSArray_1f9d = CodeStubAssembler::AllocateUninitializedJSArrayWithElements(
                        &raw mut (*this).base.base,
                        PACKED_ELEMENTS,
                        array_map,
                        CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 2),
                        optional_TNode_AllocationSite::new(nullopt),
                        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 2),
                        Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                        JSArray::kHeaderSize,
                    );
                    tuple_d86c::op_assign_TNode_JSArray_94b3(
                        &mut tie_TNode_JSArray_bea5(&raw mut array, &raw mut elements),
                        &raw mut t_2,
                    );
                    CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
                        &raw mut (*this).base.base,
                        CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
                            &mut CodeAssembler::Cast_FixedArrayBase(
                                &raw mut (*this).base.base.base_CodeAssembler,
                                elements,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        0,
                        TNode_Object::new_Name(next_key),
                        SKIP_WRITE_BARRIER,
                        check_bounds::kAlways,
                    );
                    CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
                        &raw mut (*this).base.base,
                        CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
                            &mut CodeAssembler::Cast_FixedArrayBase(
                                &raw mut (*this).base.base.base_CodeAssembler,
                                elements,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        1,
                        value,
                        SKIP_WRITE_BARRIER,
                        check_bounds::kAlways,
                    );
                    value = TNode_Object::new_JSArray(array);
                }
                CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
                    &raw mut (*this).base.base,
                    values_or_entries,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_result_index),
                    value,
                    UPDATE_WRITE_BARRIER,
                    0,
                    check_bounds::kAlways,
                );
                CodeStubAssembler::Increment_IntPtrT(&raw mut (*this).base.base, &raw mut var_result_index, 1);
                CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut next_descriptor);
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next_descriptor);
                CodeStubAssembler::Increment_IntPtrT(&raw mut (*this).base.base, &raw mut var_descriptor_number, 1);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(
                            &raw const var_result_index,
                        )),
                        TNode_WordT::new_IntPtrT(object_enum_length),
                    )),
                    &raw mut after_loop,
                    &raw mut loop_,
                    branch_hint::kNone,
                );
            }
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut after_loop);
            Self::FinalizeValuesOrEntriesJSArray(
                this,
                context,
                values_or_entries,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_result_index),
                array_map,
                if_no_properties,
            )
        }
    }

    pub unsafe fn FinalizeValuesOrEntriesJSArray(
        this: *mut Self,
        context: TNode_Context,
        result: TNode_FixedArray,
        size: TNode_IntPtrT,
        array_map: TNode_Map,
        if_empty: *mut CodeAssemblerLabel,
    ) -> TNode_JSArray {
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(size),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    0,
                )),
            )),
            if_empty,
            goto_hint::kNone,
        );
        let array = CodeStubAssembler::AllocateJSArray_TNode_Map(
            &raw mut (*this).base.base,
            array_map,
            TNode_FixedArrayBase::new_FixedArray(result),
            CodeStubAssembler::SmiTag(&raw mut (*this).base.base, size),
            optional_TNode_AllocationSite::new(nullopt),
            JSArray::kHeaderSize,
        );
        array
    }
}

impl Generate {
    pub unsafe fn ObjectPrototypeHasOwnProperty(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ObjectPrototypeHasOwnPropertyAssembler);
        ObjectPrototypeHasOwnPropertyAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ObjectPrototypeHasOwnProperty".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            330,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ObjectPrototypeHasOwnProperty);
        ObjectPrototypeHasOwnPropertyAssembler::GenerateObjectPrototypeHasOwnPropertyImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPrototypeHasOwnPropertyAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for ObjectPrototypeHasOwnPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectPrototypeHasOwnPropertyAssembler) {
        ObjectPrototypeHasOwnPropertyAssembler::dtor(this)
    }
}

impl ObjectPrototypeHasOwnPropertyAssembler {
    pub unsafe fn GenerateObjectPrototypeHasOwnPropertyImpl(this: *mut Self) {
        let object = Self::Parameter_Object(
            this,
            Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_91eee.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_20c3c.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e9692.p() }),
        );
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_runtime,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_runtime = rt::guard(&raw mut call_runtime);
        let mut return_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_true,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_true = rt::guard(&raw mut return_true);
        let mut return_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_false,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_false = rt::guard(&raw mut return_false);
        let mut to_primitive = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut to_primitive,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _to_primitive = rt::guard(&raw mut to_primitive);
        // Smi receivers do not have own properties, just perform ToPrimitive on the
        // key.
        let mut if_objectisnotsmi = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_objectisnotsmi,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_objectisnotsmi = rt::guard(&raw mut if_objectisnotsmi);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut to_primitive,
            &raw mut if_objectisnotsmi,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_objectisnotsmi);
        let heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base.base_CodeAssembler, object, rt::EMPTY.as_ptr()),
        );
        let map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, heap_object);
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, map);
        {
            let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_index, &raw mut (*this).base.base.base_CodeAssembler);
            let _var_index = rt::guard(&raw mut var_index);
            let mut var_unique = rt::room!(TypedCodeAssemblerVariable_Name);
            TypedCodeAssemblerVariable_Name::ctor(&raw mut var_unique, &raw mut (*this).base.base.base_CodeAssembler);
            let _var_unique = rt::guard(&raw mut var_unique);
            let mut if_index = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut if_index,
                &raw mut (*this).base.base.base_CodeAssembler,
                &raw mut var_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_index = rt::guard(&raw mut if_index);
            let mut if_unique_name = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_unique_name,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_unique_name = rt::guard(&raw mut if_unique_name);
            let mut if_notunique_name = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_notunique_name,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_notunique_name = rt::guard(&raw mut if_notunique_name);
            CodeStubAssembler::TryToName(
                &raw mut (*this).base.base,
                key,
                &raw mut if_index,
                &raw mut var_index,
                &raw mut if_unique_name,
                &raw mut var_unique,
                &raw mut call_runtime,
                &raw mut if_notunique_name,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_unique_name);
            CodeStubAssembler::TryHasOwnProperty(
                &raw mut (*this).base.base,
                heap_object,
                map,
                TNode_Int32T::new_Uint16T(instance_type),
                TypedCodeAssemblerVariable_Name::value(&raw const var_unique),
                &raw mut return_true,
                &raw mut return_false,
                &raw mut call_runtime,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_index);
            CodeStubAssembler::TryLookupElement(
                &raw mut (*this).base.base,
                heap_object,
                map,
                TNode_Int32T::new_Uint16T(instance_type),
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_index),
                &raw mut return_true,
                &raw mut return_false,
                &raw mut return_false,
                &raw mut call_runtime,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_notunique_name);
            {
                let mut not_in_string_table = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut not_in_string_table,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _not_in_string_table = rt::guard(&raw mut not_in_string_table);
                CodeStubAssembler::TryInternalizeString(
                    &raw mut (*this).base.base,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        key,
                        rt::EMPTY.as_ptr(),
                    )),
                    &raw mut if_index,
                    &raw mut var_index,
                    &raw mut if_unique_name,
                    &raw mut var_unique,
                    &raw mut not_in_string_table,
                    &raw mut call_runtime,
                );
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut not_in_string_table);
                // If the string was not found in the string table, then no regular
                // object can have a property with that name, so return |false|.
                // "Special API objects" with interceptors must take the slow path.
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSpecialReceiverInstanceType(
                        &raw mut (*this).base.base,
                        TNode_Int32T::new_Uint16T(instance_type),
                    )),
                    &raw mut call_runtime,
                    &raw mut return_false,
                    branch_hint::kNone,
                );
            }
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut to_primitive);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsNumber(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                key,
            )),
            &raw mut return_false,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsName(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    key,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut return_false,
            &raw mut call_runtime,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_true);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut call_runtime);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_TNode_Object_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kObjectHasOwnProperty,
                TNode_Object::new_Context(context),
                object,
                key,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ObjectAssign(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ObjectAssignAssembler);
        ObjectAssignAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ObjectAssign".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            400,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ObjectAssign);
        ObjectAssignAssembler::GenerateObjectAssignImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAssignAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for ObjectAssignAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectAssignAssembler) { ObjectAssignAssembler::dtor(this) }
}

impl ObjectAssignAssembler {
    pub unsafe fn GenerateObjectAssignImpl(this: *mut Self) {
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(Self::UncheckedParameter_Int32T(
                this,
                Builtin_ObjectAssign_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(&raw mut args, &raw mut (*this).base.base, argc);
        let context = Self::Parameter_Context(
            this,
            Builtin_ObjectAssign_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7a2ef.p() }),
        );
        let target = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, 0));
        let mut slow_path_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut slow_path_index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _slow_path_index = rt::guard(&raw mut slow_path_index);
        // 1. Let to be ? ToObject(target).
        let mut to = CodeStubAssembler::ToObject_Inline(&raw mut (*this).base.base, context, target);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        // 2. If only one argument was passed, return to.
        let args_length = CodeStubArguments::GetLengthWithoutReceiver(&raw const args);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThanOrEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(args_length),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    1,
                )),
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        // First let's try a fastpath specifically for when the target objects is an
        // empty object literal.
        // TODO(olivf): For the cases where we could detect that the object literal
        // does not escape in the parser already, we should have a variant of this
        // builtin where the target is not yet allocated at all.
        let mut done_fast_path = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done_fast_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done_fast_path = rt::guard(&raw mut done_fast_path);
        let mut slow_path = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow_path = rt::guard(&raw mut slow_path);
        CodeStubAssembler::GotoIfForceSlowPath(&raw mut (*this).base.base, &raw mut slow_path);
        {
            let mut fall_through_slow_path = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut fall_through_slow_path,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _fall_through_slow_path = rt::guard(&raw mut fall_through_slow_path);
            // First, evaluate the first source object.
            let source = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, 1));
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNullOrUndefined(&raw mut (*this).base.base, source)),
                &raw mut done_fast_path,
                goto_hint::kNone,
            );
            let mut var_result_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut var_result_index,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_result_index = rt::guard(&raw mut var_result_index);
            let from = CodeStubAssembler::ToObject_Inline(&raw mut (*this).base.base, context, source);
            let from_map =
                CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSReceiver(from));
            // For the fast case we want the source to be a JSObject.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSObjectMap(&raw mut (*this).base.base, from_map)),
                &raw mut slow_path,
                goto_hint::kNone,
            );
            let to_map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSReceiver(to));
            // Chances that the fast cloning is possible is very low in case source
            // and target maps belong to different native contexts (the only case
            // it'd work is if the |from| object doesn't have enumerable properties)
            // or if one of them is a remote JS object.
            // TODO(olivf): Re-Evaluate this once we have a representation for "no
            // enumerable properties" state in an Object.assign sidestep transition.
            let to_meta_map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_Map(to_map));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_Map(CodeStubAssembler::LoadMap(
                        &raw mut (*this).base.base,
                        TNode_HeapObject::new_Map(from_map),
                    )),
                    TNode_0ae0::new_Map(to_meta_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f8f80.p() }),
                )),
                &raw mut slow_path,
                goto_hint::kNone,
            );
            // For the fast case we want the target to be a fresh empty object
            // literal from current context.
            // TODO(olivf): consider extending the fast path to a case when source
            // and target objects are from the same context but not necessarily from
            // current one.
            let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
            let empty_object_literal_map =
                CodeStubAssembler::LoadObjectFunctionInitialMap(&raw mut (*this).base.base, native_context);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_Map(to_map),
                    TNode_0ae0::new_Map(empty_object_literal_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4d729.p() }),
                )),
                &raw mut slow_path,
                goto_hint::kNone,
            );
            // Chances are very slim that cloning is possible if we have different
            // instance sizes.
            // TODO(olivf): Re-Evaluate this once we have a faster target map lookup
            // that does not need to go through the runtime.
            let from_inst_size = CodeStubAssembler::LoadMapInstanceSizeInWords(&raw mut (*this).base.base, from_map);
            let to_inst_size = CodeStubAssembler::LoadMapInstanceSizeInWords(&raw mut (*this).base.base, to_map);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(from_inst_size),
                    TNode_WordT::new_IntPtrT(to_inst_size),
                )),
                &raw mut slow_path,
                goto_hint::kNone,
            );
            // Both source and target should be in fastmode, not a prototype and not
            // deprecated.
            let field3_exclusion_mask: u32 =
                BitField_bool_21_1::kMask | BitField_bool_24_1::kMask | BitField_bool_20_1::kMask;
            // Ensure the target is empty and extensible and has none of the exclusion
            // bits set.
            let target_field3 = CodeStubAssembler::LoadMapBitField3(&raw mut (*this).base.base, to_map);
            let field3_descriptors_and_extensible_mask = CodeAssembler::Uint32Constant(
                &raw mut (*this).base.base.base_CodeAssembler,
                BitField_i32_10_10::kMask | BitField_bool_27_1::kMask | field3_exclusion_mask,
            );
            // If the masked field3 equals the extensible bit, then the number of
            // descriptors was 0 -- which is what we need here.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        BitField_bool_27_1::encode(true),
                    )),
                    TNode_Word32T::new_Uint32T(CodeAssembler::Word32And_TNode_Uint32T(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        target_field3,
                        field3_descriptors_and_extensible_mask,
                    )),
                )),
                &raw mut slow_path,
                goto_hint::kNone,
            );
            // Check that the source is in fastmode, not a prototype and not deprecated.
            let source_field3 = CodeStubAssembler::LoadMapBitField3(&raw mut (*this).base.base, from_map);
            let field3_exclusion_mask_const =
                CodeAssembler::Uint32Constant(&raw mut (*this).base.base.base_CodeAssembler, field3_exclusion_mask);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        0,
                    )),
                    TNode_Word32T::new_Uint32T(CodeAssembler::Word32And_TNode_Uint32T(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        source_field3,
                        field3_exclusion_mask_const,
                    )),
                )),
                &raw mut slow_path,
                goto_hint::kNone,
            );
            // TODO(olivf): We could support the case when the `to` has elements, but
            // the source doesn't. But there is a danger of then caching an invalid
            // transition when the converse happens later.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_FixedArrayBase(CodeStubAssembler::LoadElements(
                        &raw mut (*this).base.base,
                        CodeAssembler_CheckedNode_JSReceiver_1::to_TNode_JSObject_JSObject(
                            &mut CodeAssembler::Cast_JSReceiver(
                                &raw mut (*this).base.base.base_CodeAssembler,
                                to,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                    TNode_0ae0::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
                        &raw mut (*this).base.base,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_daa65.p() }),
                )),
                &raw mut slow_path,
                goto_hint::kNone,
            );
            // Ensure the properties field is not used to store a hash.
            let properties =
                TNode_Object::new_275c(TorqueGeneratedExportedMacrosAssembler::LoadJSReceiverPropertiesOrHash(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    to,
                ));
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode_MaybeObject::new_Object(properties),
                )),
                &raw mut slow_path,
                goto_hint::kNone,
            );
            let mut continue_fast_path = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut continue_fast_path,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _continue_fast_path = rt::guard(&raw mut continue_fast_path);
            let mut runtime_map_lookup = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut runtime_map_lookup,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _runtime_map_lookup = rt::guard(&raw mut runtime_map_lookup);
            let mut clone_map = rt::room!(TypedCodeAssemblerVariable_Map);
            TypedCodeAssemblerVariable_Map::ctor(&raw mut clone_map, &raw mut (*this).base.base.base_CodeAssembler);
            let _clone_map = rt::guard(&raw mut clone_map);
            // First check if we have a transition array.
            let maybe_transitions = CodeStubAssembler::LoadMaybeWeakObjectField(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_Map(from_map),
                offset_of!(Map, transitions_or_prototype_info_) as i32,
            );
            let maybe_transitions2 = CodeStubAssembler::GetHeapObjectIfStrong(
                &raw mut (*this).base.base,
                maybe_transitions,
                &raw mut runtime_map_lookup,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsTransitionArrayMap(
                    &raw mut (*this).base.base,
                    TNode_Object::new_Map(CodeStubAssembler::LoadMap(&raw mut (*this).base.base, maybe_transitions2)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_350e7.p() }),
                )),
                &raw mut runtime_map_lookup,
                goto_hint::kNone,
            );
            let transitions = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_WeakFixedArray_WeakFixedArray(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    maybe_transitions2,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let side_step_transitions =
                CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::LoadWeakFixedArrayElement(
                        &raw mut (*this).base.base,
                        transitions,
                        CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            TransitionArray::kSideStepTransitionsIndex as isize,
                        ),
                        0,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode_MaybeObject::new_Object(side_step_transitions),
                )),
                &raw mut runtime_map_lookup,
                goto_hint::kNone,
            );
            let maybe_target_map = CodeStubAssembler::LoadWeakFixedArrayElement(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_WeakFixedArray_WeakFixedArray(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        side_step_transitions,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    SideStepTransition::index_of(side_step_transition_kind::kObjectAssign) as isize,
                ),
                0,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_MaybeObject(maybe_target_map),
                    TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        SideStepTransition::Unreachable,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a53b2.p() }),
                )),
                &raw mut slow_path,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_MaybeObject(maybe_target_map),
                    TNode_0ae0::new_Smi(CodeAssembler::SmiConstant_Tagged_Smi(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        SideStepTransition::Empty,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a59d8.p() }),
                )),
                &raw mut runtime_map_lookup,
                goto_hint::kNone,
            );
            let target_map =
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                        &raw mut (*this).base.base,
                        maybe_target_map,
                        &raw mut runtime_map_lookup,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDeprecatedMap(&raw mut (*this).base.base, target_map)),
                &raw mut runtime_map_lookup,
                goto_hint::kNone,
            );
            let maybe_validity_cell = CodeStubAssembler::LoadWeakFixedArrayElement(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_WeakFixedArray_WeakFixedArray(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        side_step_transitions,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    SideStepTransition::index_of(side_step_transition_kind::kObjectAssignValidityCell) as isize,
                ),
                0,
            );
            let validity_cell =
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Cell_Cell(&mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                        &raw mut (*this).base.base,
                        maybe_validity_cell,
                        &raw mut runtime_map_lookup,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_3a36(TorqueGeneratedExportedMacrosAssembler::LoadCellMaybeValue(
                        &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                        validity_cell,
                    )),
                    TNode_0ae0::new_MaybeObject(CodeStubAssembler::PrototypeChainInvalidConstant(
                        &raw mut (*this).base.base,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_29fbb.p() }),
                )),
                &raw mut runtime_map_lookup,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_Map::op_assign(&raw mut clone_map, target_map);
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut continue_fast_path);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut runtime_map_lookup);
            let maybe_clone_map =
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::CallRuntime_Object_00a5(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        Runtime::kObjectAssignTryFastcase,
                        TNode_Object::new_Context(context),
                        from,
                        to,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_HeapObject(maybe_clone_map),
                    TNode_0ae0::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                        &raw mut (*this).base.base,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_723da.p() }),
                )),
                &raw mut slow_path,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_HeapObject(maybe_clone_map),
                    TNode_0ae0::new_ReadOnly_True(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d3165.p() }),
                )),
                &raw mut done_fast_path,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_Map::op_assign(
                &raw mut clone_map,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    maybe_clone_map,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut continue_fast_path);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut continue_fast_path);
            CodeStubAssembler::internal_FastCloneJSObject_Lambda_TNode_HeapObject_TNode_Map_TNode_Map_Lambda_ref_55fa3(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_JSReceiver(from),
                from_map,
                TypedCodeAssemblerVariable_Map::value(&raw const clone_map),
                &ObjectAssignAssembler_GenerateObjectAssignImpl_Lambda_591 {
                    this_: this,
                    to: &raw mut to,
                    clone_map: &raw mut clone_map,
                },
                false,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut done_fast_path);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut done_fast_path);
            // If the fast path above succeeded we must skip assigning the first source
            // object in the generic implementation below.
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut slow_path_index,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 2),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThan(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(args_length),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        2,
                    )),
                )),
                &raw mut slow_path,
                &raw mut done,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut slow_path);
        // 3. Let sources be the List of argument values starting with the
        //    second argument.
        // 4. For each element nextSource of sources, in ascending index order,
        {
            rt::large_temp!(t_1, __Cr_function_fn_12ddf);
            __Cr_function_fn_12ddf::__Cr_ctor_Lambda_void_Lambda_647_0acd5(
                t_1.p(),
                ObjectAssignAssembler_GenerateObjectAssignImpl_Lambda_616 { this_: this, context, to },
            );
            CodeStubArguments::ForEach(
                &raw const args,
                t_1.live(),
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const slow_path_index),
                TNode_IntPtrT::new(),
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut done);
        CodeStubArguments::PopAndReturn(&raw mut args, TNode_JSAny::new_JSReceiver(to));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ObjectAssign_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_ObjectAssign_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAssignAssembler_GenerateObjectAssignImpl_Lambda_591 {
    pub this_: *mut ObjectAssignAssembler,
    pub to: *mut TNode_JSReceiver,
    pub clone_map: *mut TypedCodeAssemblerVariable_Map,
}

impl ObjectAssignAssembler_GenerateObjectAssignImpl_Lambda_591 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        map: TNode_Map,
        properties: TNode_Union_FixedArray_PropertyArray,
        elements: TNode_FixedArray,
    ) -> TNode_JSReceiver {
        CodeStubAssembler::StoreMap(
            &raw mut (*(*this).this_).base.base,
            TNode_HeapObject::new_JSReceiver(*(*this).to),
            TypedCodeAssemblerVariable_Map::value((*this).clone_map),
        );
        TorqueGeneratedExportedMacrosAssembler::StoreJSReceiverPropertiesOrHash(
            &raw mut (*(*this).this_).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            *(*this).to,
            TNode_f673::new_Union_FixedArray_PropertyArray(properties),
        );
        TorqueGeneratedExportedMacrosAssembler::StoreJSObjectElements(
            &raw mut (*(*this).this_).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            CodeAssembler_CheckedNode_JSReceiver_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_JSReceiver(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                *(*this).to,
                rt::EMPTY.as_ptr(),
            )),
            TNode_FixedArrayBase::new_FixedArray(elements),
        );
        *(*this).to
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAssignAssembler_GenerateObjectAssignImpl_Lambda_616 {
    pub this_: *mut ObjectAssignAssembler,
    pub context: TNode_Context,
    pub to: TNode_JSReceiver,
}

impl ObjectAssignAssembler_GenerateObjectAssignImpl_Lambda_616 {
    #[inline]
    pub unsafe fn call(this: *const Self, next_source: TNode_Object) {
        CodeAssembler::CallBuiltin_Object_bcf7(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            builtin::SetDataProperties,
            TNode_Object::new_Context((*this).context),
            (*this).to,
            next_source,
        );
    }
}

impl Generate {
    pub unsafe fn ObjectKeys(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ObjectKeysAssembler);
        ObjectKeysAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ObjectKeys".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            629,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ObjectKeys);
        ObjectKeysAssembler::GenerateObjectKeysImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectKeysAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for ObjectKeysAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectKeysAssembler) { ObjectKeysAssembler::dtor(this) }
}

impl ObjectKeysAssembler {
    pub unsafe fn GenerateObjectKeysImpl(this: *mut Self) {
        let object = Self::Parameter_Object(
            this,
            Builtin_ObjectKeys_InterfaceDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b8a8e.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_ObjectKeys_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9070e.p() }),
        );
        let mut var_length = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_length, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_length = rt::guard(&raw mut var_length);
        let mut var_elements = rt::room!(TypedCodeAssemblerVariable_FixedArrayBase);
        TypedCodeAssemblerVariable_FixedArrayBase::ctor(
            &raw mut var_elements,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_elements = rt::guard(&raw mut var_elements);
        let mut if_empty = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_empty,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_empty = rt::guard(&raw mut if_empty);
        let mut if_empty_elements = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_empty_elements,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_empty_elements = rt::guard(&raw mut if_empty_elements);
        let mut if_fast = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_fast,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast = rt::guard(&raw mut if_fast);
        let mut if_slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_slow,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_slow = rt::guard(&raw mut if_slow);
        let mut if_join = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_join,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_join = rt::guard(&raw mut if_join);
        // Check if the {object} has a usable enum cache.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut if_slow,
            goto_hint::kNone,
        );
        let object_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        let object_bit_field3 = CodeStubAssembler::LoadMapBitField3(&raw mut (*this).base.base, object_map);
        let object_enum_length = CodeStubAssembler::DecodeWordFromWord32_BitField_i32_0_10(
            &raw mut (*this).base.base,
            TNode_Word32T::new_Uint32T(object_bit_field3),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(object_enum_length),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    kInvalidEnumCacheSentinel as isize,
                )),
            )),
            &raw mut if_slow,
            goto_hint::kNone,
        );
        let object_elements = CodeStubAssembler::LoadElements(
            &raw mut (*this).base.base,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptyFixedArray(
                &raw mut (*this).base.base,
                TNode_Object::new_FixedArrayBase(object_elements),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5551e.p() }),
            )),
            &raw mut if_empty_elements,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptySlowElementDictionary(
                &raw mut (*this).base.base,
                TNode_Object::new_FixedArrayBase(object_elements),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_29383.p() }),
            )),
            &raw mut if_empty_elements,
            &raw mut if_slow,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_empty_elements);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(object_enum_length),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    0,
                )),
            )),
            &raw mut if_empty,
            &raw mut if_fast,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_fast);
        // The {object} has a usable enum cache, use that.
        let object_descriptors = CodeStubAssembler::LoadMapDescriptors(&raw mut (*this).base.base, object_map);
        let object_enum_cache = CodeStubAssembler::LoadObjectField_EnumCache(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_DescriptorArray(object_descriptors),
            offset_of!(DescriptorArray, enum_cache_) as i32,
        );
        let object_enum_keys = CodeStubAssembler::LoadObjectField_FixedArrayBase(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_EnumCache(object_enum_cache),
            offset_of!(EnumCache, keys_) as i32,
        );
        // Allocate a JSArray and copy the elements from the {object_enum_keys}.
        let mut array = TNode_JSArray::new();
        let mut elements = TNode_FixedArrayBase::new();
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let array_map =
            CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, PACKED_ELEMENTS, native_context);
        let object_enum_length_intptr = CodeAssembler::Signed(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(object_enum_length),
        );
        let array_length = CodeStubAssembler::SmiTag(&raw mut (*this).base.base, object_enum_length_intptr);
        let mut t_2: pair_TNode_JSArray_1f9d = CodeStubAssembler::AllocateUninitializedJSArrayWithElements(
            &raw mut (*this).base.base,
            PACKED_ELEMENTS,
            array_map,
            array_length,
            optional_TNode_AllocationSite::new(nullopt),
            object_enum_length_intptr,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            JSArray::kHeaderSize,
        );
        tuple_d86c::op_assign_TNode_JSArray_94b3(
            &mut tie_TNode_JSArray_bea5(&raw mut array, &raw mut elements),
            &raw mut t_2,
        );
        CodeStubAssembler::CopyFixedArrayElements_IntPtrT(
            &raw mut (*this).base.base,
            PACKED_ELEMENTS,
            object_enum_keys,
            elements,
            object_enum_length_intptr,
            SKIP_WRITE_BARRIER,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSArray(array),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_empty);
        // The {object} doesn't have any enumerable keys.
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut var_length,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
        );
        TypedCodeAssemblerVariable_FixedArrayBase::op_assign(
            &raw mut var_elements,
            TNode_FixedArrayBase::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut if_join);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_slow);
        // Let the runtime compute the elements.
        let mut elements =
            CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArray_FixedArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_TNode_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Runtime::kObjectKeys,
                    TNode_Object::new_Context(context),
                    object,
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut var_length,
            CodeStubAssembler::Convert_Smi_Uint32T(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadObjectField_Uint32T(
                    &raw mut (*this).base.base,
                    TNode_HeapObject::new_FixedArray(elements),
                    offset_of!(FixedArray, base.base.length_) as i32,
                ),
            ),
        );
        TypedCodeAssemblerVariable_FixedArrayBase::op_assign(
            &raw mut var_elements,
            TNode_FixedArrayBase::new_FixedArray(elements),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut if_join);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_join);
        // Wrap the elements into a proper JSArray and return that.
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let array_map =
            CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, PACKED_ELEMENTS, native_context);
        let mut array = CodeStubAssembler::AllocateJSArray_TNode_Map(
            &raw mut (*this).base.base,
            array_map,
            TypedCodeAssemblerVariable_FixedArrayBase::value(&raw const var_elements),
            TypedCodeAssemblerVariable_Smi::value(&raw const var_length),
            optional_TNode_AllocationSite::new(nullopt),
            JSArray::kHeaderSize,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSArray(array),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ObjectKeys_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ObjectKeys_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ObjectHasOwn(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ObjectHasOwnAssembler);
        ObjectHasOwnAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ObjectHasOwn".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            720,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ObjectHasOwn);
        ObjectHasOwnAssembler::GenerateObjectHasOwnImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHasOwnAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for ObjectHasOwnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectHasOwnAssembler) { ObjectHasOwnAssembler::dtor(this) }
}

impl ObjectHasOwnAssembler {
    pub unsafe fn GenerateObjectHasOwnImpl(this: *mut Self) {
        let target = Self::Parameter_Object(
            this,
            Builtin_ObjectHasOwn_InterfaceDescriptor::kJSTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e7cc7.p() }),
        );
        let new_target = Self::Parameter_Object(
            this,
            Builtin_ObjectHasOwn_InterfaceDescriptor::kJSNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b2587.p() }),
        );
        let object = Self::Parameter_Object(
            this,
            Builtin_ObjectHasOwn_InterfaceDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7e0b7.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            Builtin_ObjectHasOwn_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_42e04.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_ObjectHasOwn_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_477d9.p() }),
        );
        // ToObject can only fail when object is undefined or null.
        let mut undefined_or_null = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut undefined_or_null,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _undefined_or_null = rt::guard(&raw mut undefined_or_null);
        let mut not_undefined_nor_null = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut not_undefined_nor_null,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_undefined_nor_null = rt::guard(&raw mut not_undefined_nor_null);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNullOrUndefined(&raw mut (*this).base.base, object)),
            &raw mut undefined_or_null,
            &raw mut not_undefined_nor_null,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut undefined_or_null);
        CodeStubAssembler::ThrowTypeError(
            &raw mut (*this).base.base,
            context,
            message_template::kUndefinedOrNullToObject,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut not_undefined_nor_null);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallJSBuiltin_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::ObjectPrototypeHasOwnProperty,
                context,
                target,
                optional_TNode_Object::__Cr_new_TNode_Object_ref_0_TNode_Object_ref_389_12cda(new_target),
                object,
                key,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ObjectGetOwnPropertyNames(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ObjectGetOwnPropertyNamesAssembler);
        ObjectGetOwnPropertyNamesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ObjectGetOwnPropertyNames".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            750,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ObjectGetOwnPropertyNames);
        ObjectGetOwnPropertyNamesAssembler::GenerateObjectGetOwnPropertyNamesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectGetOwnPropertyNamesAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for ObjectGetOwnPropertyNamesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectGetOwnPropertyNamesAssembler) { ObjectGetOwnPropertyNamesAssembler::dtor(this) }
}

impl ObjectGetOwnPropertyNamesAssembler {
    pub unsafe fn GenerateObjectGetOwnPropertyNamesImpl(this: *mut Self) {
        let object = Self::Parameter_Object(
            this,
            Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_95882.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d9de0.p() }),
        );
        let mut var_length = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_length, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_length = rt::guard(&raw mut var_length);
        let mut var_elements = rt::room!(TypedCodeAssemblerVariable_FixedArrayBase);
        TypedCodeAssemblerVariable_FixedArrayBase::ctor(
            &raw mut var_elements,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_elements = rt::guard(&raw mut var_elements);
        let mut if_empty = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_empty,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_empty = rt::guard(&raw mut if_empty);
        let mut if_empty_elements = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_empty_elements,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_empty_elements = rt::guard(&raw mut if_empty_elements);
        let mut if_fast = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_fast,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast = rt::guard(&raw mut if_fast);
        let mut try_fast = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_fast,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _try_fast = rt::guard(&raw mut try_fast);
        let mut if_slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_slow,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_slow = rt::guard(&raw mut if_slow);
        let mut if_join = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_join,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_join = rt::guard(&raw mut if_join);
        // Take the slow path if the {object} IsCustomElementsReceiverInstanceType or
        // has any elements.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut if_slow,
            goto_hint::kNone,
        );
        let object_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, object_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCustomElementsReceiverInstanceType(
                &raw mut (*this).base.base,
                TNode_Int32T::new_Uint16T(instance_type),
            )),
            &raw mut if_slow,
            goto_hint::kNone,
        );
        let object_elements = CodeStubAssembler::LoadElements(
            &raw mut (*this).base.base,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptyFixedArray(
                &raw mut (*this).base.base,
                TNode_Object::new_FixedArrayBase(object_elements),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2df93.p() }),
            )),
            &raw mut if_empty_elements,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsEmptySlowElementDictionary(
                &raw mut (*this).base.base,
                TNode_Object::new_FixedArrayBase(object_elements),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_523b7.p() }),
            )),
            &raw mut if_empty_elements,
            &raw mut if_slow,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_empty_elements);
        let object_bit_field3 = CodeStubAssembler::LoadMapBitField3(&raw mut (*this).base.base, object_map);
        let object_enum_length = CodeStubAssembler::DecodeWordFromWord32_BitField_i32_0_10(
            &raw mut (*this).base.base,
            TNode_Word32T::new_Uint32T(object_bit_field3),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(object_enum_length),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    kInvalidEnumCacheSentinel as isize,
                )),
            )),
            &raw mut try_fast,
            goto_hint::kNone,
        );
        // Check whether all own properties are enumerable.
        let number_descriptors = CodeStubAssembler::DecodeWordFromWord32_BitField_i32_10_10(
            &raw mut (*this).base.base,
            TNode_Word32T::new_Uint32T(object_bit_field3),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(object_enum_length),
                TNode_WordT::new_UintPtrT(number_descriptors),
            )),
            &raw mut if_slow,
            goto_hint::kNone,
        );
        // Check whether there are enumerable properties.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(object_enum_length),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    0,
                )),
            )),
            &raw mut if_empty,
            &raw mut if_fast,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_fast);
        // The {object} has a usable enum cache and all own properties are
        // enumerable, use that.
        let object_descriptors = CodeStubAssembler::LoadMapDescriptors(&raw mut (*this).base.base, object_map);
        let object_enum_cache = CodeStubAssembler::LoadObjectField_EnumCache(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_DescriptorArray(object_descriptors),
            offset_of!(DescriptorArray, enum_cache_) as i32,
        );
        let object_enum_keys = CodeStubAssembler::LoadObjectField_FixedArrayBase(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_EnumCache(object_enum_cache),
            offset_of!(EnumCache, keys_) as i32,
        );
        // Allocate a JSArray and copy the elements from the {object_enum_keys}.
        let mut array = TNode_JSArray::new();
        let mut elements = TNode_FixedArrayBase::new();
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let array_map =
            CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, PACKED_ELEMENTS, native_context);
        let object_enum_length_intptr = CodeAssembler::Signed(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(object_enum_length),
        );
        let array_length = CodeStubAssembler::SmiTag(&raw mut (*this).base.base, object_enum_length_intptr);
        let mut t_2: pair_TNode_JSArray_1f9d = CodeStubAssembler::AllocateUninitializedJSArrayWithElements(
            &raw mut (*this).base.base,
            PACKED_ELEMENTS,
            array_map,
            array_length,
            optional_TNode_AllocationSite::new(nullopt),
            object_enum_length_intptr,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            JSArray::kHeaderSize,
        );
        tuple_d86c::op_assign_TNode_JSArray_94b3(
            &mut tie_TNode_JSArray_bea5(&raw mut array, &raw mut elements),
            &raw mut t_2,
        );
        CodeStubAssembler::CopyFixedArrayElements_IntPtrT(
            &raw mut (*this).base.base,
            PACKED_ELEMENTS,
            object_enum_keys,
            elements,
            object_enum_length_intptr,
            SKIP_WRITE_BARRIER,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSArray(array),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut try_fast);
        // Let the runtime compute the elements and try initializing enum cache.
        let mut elements =
            CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArray_FixedArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_TNode_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Runtime::kObjectGetOwnPropertyNamesTryFast,
                    TNode_Object::new_Context(context),
                    object,
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut var_length,
            CodeStubAssembler::Convert_Smi_Uint32T(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadObjectField_Uint32T(
                    &raw mut (*this).base.base,
                    TNode_HeapObject::new_FixedArray(elements),
                    offset_of!(FixedArray, base.base.length_) as i32,
                ),
            ),
        );
        TypedCodeAssemblerVariable_FixedArrayBase::op_assign(
            &raw mut var_elements,
            TNode_FixedArrayBase::new_FixedArray(elements),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut if_join);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_empty);
        // The {object} doesn't have any enumerable keys.
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut var_length,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
        );
        TypedCodeAssemblerVariable_FixedArrayBase::op_assign(
            &raw mut var_elements,
            TNode_FixedArrayBase::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut if_join);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_slow);
        // Let the runtime compute the elements.
        let mut elements =
            CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArray_FixedArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_TNode_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Runtime::kObjectGetOwnPropertyNames,
                    TNode_Object::new_Context(context),
                    object,
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut var_length,
            CodeStubAssembler::Convert_Smi_Uint32T(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadObjectField_Uint32T(
                    &raw mut (*this).base.base,
                    TNode_HeapObject::new_FixedArray(elements),
                    offset_of!(FixedArray, base.base.length_) as i32,
                ),
            ),
        );
        TypedCodeAssemblerVariable_FixedArrayBase::op_assign(
            &raw mut var_elements,
            TNode_FixedArrayBase::new_FixedArray(elements),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut if_join);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_join);
        // Wrap the elements into a proper JSArray and return that.
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let array_map =
            CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, PACKED_ELEMENTS, native_context);
        let mut array = CodeStubAssembler::AllocateJSArray_TNode_Map(
            &raw mut (*this).base.base,
            array_map,
            TypedCodeAssemblerVariable_FixedArrayBase::value(&raw const var_elements),
            TypedCodeAssemblerVariable_Smi::value(&raw const var_length),
            optional_TNode_AllocationSite::new(nullopt),
            JSArray::kHeaderSize,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSArray(array),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ObjectValues(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ObjectValuesAssembler);
        ObjectValuesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ObjectValues".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            861,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base.base, builtin::ObjectValues);
        ObjectValuesAssembler::GenerateObjectValuesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectValuesAssembler {
    pub base: ObjectEntriesValuesBuiltinsAssembler,
}

impl rt::Destroy for ObjectValuesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectValuesAssembler) { ObjectValuesAssembler::dtor(this) }
}

impl ObjectValuesAssembler {
    pub unsafe fn GenerateObjectValuesImpl(this: *mut Self) {
        let object = Self::UncheckedParameter_JSObject(this, Builtin_ObjectValues_InterfaceDescriptor::kObject);
        let context = Self::UncheckedParameter_Context(this, Builtin_ObjectValues_InterfaceDescriptor::kContext);
        ObjectEntriesValuesBuiltinsAssembler::GetOwnValuesOrEntries(
            this as *mut ObjectEntriesValuesBuiltinsAssembler,
            context,
            TNode_Object::new_JSObject(object),
            ObjectEntriesValuesBuiltinsAssembler::kValues,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectEntriesValuesBuiltinsAssembler::ctor(this as *mut ObjectEntriesValuesBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Context(
        this: *mut Self,
        index: Builtin_ObjectValues_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Context {
        CodeAssembler::UncheckedParameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_JSObject(
        this: *mut Self,
        index: Builtin_ObjectValues_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_JSObject {
        CodeAssembler::UncheckedParameter_JSObject(&raw mut (*this).base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ObjectEntriesValuesBuiltinsAssembler::dtor(this as *mut ObjectEntriesValuesBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn ObjectEntries(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ObjectEntriesAssembler);
        ObjectEntriesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ObjectEntries".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            867,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base.base, builtin::ObjectEntries);
        ObjectEntriesAssembler::GenerateObjectEntriesImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectEntriesAssembler {
    pub base: ObjectEntriesValuesBuiltinsAssembler,
}

impl rt::Destroy for ObjectEntriesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectEntriesAssembler) { ObjectEntriesAssembler::dtor(this) }
}

impl ObjectEntriesAssembler {
    pub unsafe fn GenerateObjectEntriesImpl(this: *mut Self) {
        let object = Self::UncheckedParameter_JSObject(this, Builtin_ObjectEntries_InterfaceDescriptor::kObject);
        let context = Self::UncheckedParameter_Context(this, Builtin_ObjectEntries_InterfaceDescriptor::kContext);
        ObjectEntriesValuesBuiltinsAssembler::GetOwnValuesOrEntries(
            this as *mut ObjectEntriesValuesBuiltinsAssembler,
            context,
            TNode_Object::new_JSObject(object),
            ObjectEntriesValuesBuiltinsAssembler::kEntries,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectEntriesValuesBuiltinsAssembler::ctor(this as *mut ObjectEntriesValuesBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Context(
        this: *mut Self,
        index: Builtin_ObjectEntries_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Context {
        CodeAssembler::UncheckedParameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_JSObject(
        this: *mut Self,
        index: Builtin_ObjectEntries_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_JSObject {
        CodeAssembler::UncheckedParameter_JSObject(&raw mut (*this).base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ObjectEntriesValuesBuiltinsAssembler::dtor(this as *mut ObjectEntriesValuesBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn ObjectPrototypeIsPrototypeOf(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ObjectPrototypeIsPrototypeOfAssembler);
        ObjectPrototypeIsPrototypeOfAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ObjectPrototypeIsPrototypeOf".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            874,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ObjectPrototypeIsPrototypeOf);
        ObjectPrototypeIsPrototypeOfAssembler::GenerateObjectPrototypeIsPrototypeOfImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPrototypeIsPrototypeOfAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for ObjectPrototypeIsPrototypeOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectPrototypeIsPrototypeOfAssembler) {
        ObjectPrototypeIsPrototypeOfAssembler::dtor(this)
    }
}

impl ObjectPrototypeIsPrototypeOfAssembler {
    pub unsafe fn GenerateObjectPrototypeIsPrototypeOfImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_76cc0.p() }),
        );
        let value = Self::Parameter_Object(
            this,
            Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5b6d9.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3e435.p() }),
        );
        let mut if_receiverisnullorundefined = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_receiverisnullorundefined,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_receiverisnullorundefined = rt::guard(&raw mut if_receiverisnullorundefined);
        let mut if_valueisnotreceiver = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_valueisnotreceiver,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_valueisnotreceiver = rt::guard(&raw mut if_valueisnotreceiver);
        // We only check whether {value} is a Smi here, so that the
        // prototype chain walk below can safely access the {value}s
        // map. We don't rule out Primitive {value}s, since all of
        // them have null as their prototype, so the chain walk below
        // immediately aborts and returns false anyways.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_Object(value),
            )),
            &raw mut if_valueisnotreceiver,
            goto_hint::kNone,
        );
        let value_heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base.base_CodeAssembler, value, rt::EMPTY.as_ptr()),
        );
        // Check if {receiver} is either null or undefined and in that case,
        // invoke the ToObject builtin, which raises the appropriate error.
        // Otherwise we don't need to invoke ToObject, since {receiver} is
        // either already a JSReceiver, in which case ToObject is a no-op,
        // or it's a Primitive and ToObject would allocate a fresh
        // JSPrimitiveWrapper wrapper, which wouldn't be identical to any existing
        // JSReceiver found in the prototype chain of {value}, hence it will return
        // false no matter if we search for the Primitive {receiver} or
        // a newly allocated JSPrimitiveWrapper wrapper for {receiver}.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                &raw mut (*this).base.base,
                receiver,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_472a4.p() }),
            )),
            &raw mut if_receiverisnullorundefined,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                receiver,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_614a2.p() }),
            )),
            &raw mut if_receiverisnullorundefined,
            goto_hint::kNone,
        );
        // Loop through the prototype chain looking for the {receiver}.
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeStubAssembler::HasInPrototypeChain(
                &raw mut (*this).base.base,
                context,
                value_heap_object,
                receiver,
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_receiverisnullorundefined);
        // If {value} is a primitive HeapObject, we need to return
        // false instead of throwing an exception per order of the
        // steps in the specification, so check that first here.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::JSAnyIsNotPrimitive(
                &raw mut (*this).base.base,
                value_heap_object,
            )),
            &raw mut if_valueisnotreceiver,
            goto_hint::kNone,
        );
        // Simulate the ToObject invocation on {receiver}.
        CodeStubAssembler::ToObject(&raw mut (*this).base.base, context, receiver);
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_valueisnotreceiver);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ObjectToString(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ObjectToStringAssembler);
        ObjectToStringAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ObjectToString".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            923,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ObjectToString);
        ObjectToStringAssembler::GenerateObjectToStringImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for ObjectToStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectToStringAssembler) { ObjectToStringAssembler::dtor(this) }
}

impl ObjectToStringAssembler {
    pub unsafe fn GenerateObjectToStringImpl(this: *mut Self) {
        let mut var_default = rt::room!(TypedCodeAssemblerVariable_String_);
        TypedCodeAssemblerVariable_String_::ctor(&raw mut var_default, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_default = rt::guard(&raw mut var_default);
        let mut var_holder = rt::room!(TypedCodeAssemblerVariable_JSAnyNotSmi);
        TypedCodeAssemblerVariable_JSAnyNotSmi::ctor(
            &raw mut var_holder,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_holder = rt::guard(&raw mut var_holder);
        let mut var_holder_map = rt::room!(TypedCodeAssemblerVariable_Map);
        TypedCodeAssemblerVariable_Map::ctor(&raw mut var_holder_map, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_holder_map = rt::guard(&raw mut var_holder_map);
        let mut checkstringtag = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut checkstringtag,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _checkstringtag = rt::guard(&raw mut checkstringtag);
        let mut if_arguments = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_arguments,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_arguments = rt::guard(&raw mut if_arguments);
        let mut if_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_array = rt::guard(&raw mut if_array);
        let mut if_boolean = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_boolean,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_boolean = rt::guard(&raw mut if_boolean);
        let mut if_date = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_date,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_date = rt::guard(&raw mut if_date);
        let mut if_error = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_error,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_error = rt::guard(&raw mut if_error);
        let mut if_function = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_function,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_function = rt::guard(&raw mut if_function);
        let mut if_number = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_number,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_number = rt::guard(&raw mut if_number);
        let mut if_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_object,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_object = rt::guard(&raw mut if_object);
        let mut if_primitive = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_primitive,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_primitive = rt::guard(&raw mut if_primitive);
        let mut if_proxy = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut if_proxy,
            &raw mut (*this).base.base.base_CodeAssembler,
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[
                    &raw mut var_holder as *mut CodeAssemblerVariable,
                    &raw mut var_holder_map as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kDeferred,
        );
        let _if_proxy = rt::guard(&raw mut if_proxy);
        let mut if_regexp = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_regexp,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_regexp = rt::guard(&raw mut if_regexp);
        let mut if_string = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_string,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_string = rt::guard(&raw mut if_string);
        let mut if_symbol = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_symbol,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_symbol = rt::guard(&raw mut if_symbol);
        let mut if_value = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_value,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_value = rt::guard(&raw mut if_value);
        let mut if_bigint = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_bigint,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_bigint = rt::guard(&raw mut if_bigint);
        let receiver = Self::Parameter_JSAny(
            this,
            ObjectToStringDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2a33d.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            ObjectToStringDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a4351.p() }),
        );
        // This is arranged to check the likely cases first.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_JSAny(receiver),
            )),
            &raw mut if_number,
            goto_hint::kNone,
        );
        let mut receiver_heap_object = CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(
            &mut CodeAssembler::Cast_JSAny(&raw mut (*this).base.base.base_CodeAssembler, receiver, rt::EMPTY.as_ptr()),
        );
        let mut receiver_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSAnyNotSmi(receiver_heap_object),
        );
        TypedCodeAssemblerVariable_JSAnyNotSmi::op_assign(&raw mut var_holder, receiver_heap_object);
        TypedCodeAssemblerVariable_Map::op_assign(&raw mut var_holder_map, receiver_map);
        let receiver_instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, receiver_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPrimitiveInstanceType(
                &raw mut (*this).base.base,
                TNode_Int32T::new_Uint16T(receiver_instance_type),
            )),
            &raw mut if_primitive,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsFunctionInstanceType(
                &raw mut (*this).base.base,
                TNode_Int32T::new_Uint16T(receiver_instance_type),
            )),
            &raw mut if_function,
            goto_hint::kNone,
        );
        let kJumpTable: [ObjectToStringAssembler_GenerateObjectToStringImpl_Struct; 10] = [
            ObjectToStringAssembler_GenerateObjectToStringImpl_Struct {
                value: JS_OBJECT_TYPE,
                label: &raw mut if_object,
            },
            ObjectToStringAssembler_GenerateObjectToStringImpl_Struct {
                value: JS_ARRAY_TYPE,
                label: &raw mut if_array,
            },
            ObjectToStringAssembler_GenerateObjectToStringImpl_Struct {
                value: JS_REG_EXP_TYPE,
                label: &raw mut if_regexp,
            },
            ObjectToStringAssembler_GenerateObjectToStringImpl_Struct {
                value: JS_ARGUMENTS_OBJECT_TYPE,
                label: &raw mut if_arguments,
            },
            ObjectToStringAssembler_GenerateObjectToStringImpl_Struct { value: JS_DATE_TYPE, label: &raw mut if_date },
            ObjectToStringAssembler_GenerateObjectToStringImpl_Struct {
                value: JS_API_OBJECT_TYPE,
                label: &raw mut if_object,
            },
            ObjectToStringAssembler_GenerateObjectToStringImpl_Struct {
                value: JS_SPECIAL_API_OBJECT_TYPE,
                label: &raw mut if_object,
            },
            ObjectToStringAssembler_GenerateObjectToStringImpl_Struct {
                value: JS_PROXY_TYPE,
                label: &raw mut if_proxy,
            },
            ObjectToStringAssembler_GenerateObjectToStringImpl_Struct {
                value: JS_ERROR_TYPE,
                label: &raw mut if_error,
            },
            ObjectToStringAssembler_GenerateObjectToStringImpl_Struct {
                value: JS_PRIMITIVE_WRAPPER_TYPE,
                label: &raw mut if_value,
            },
        ];
        let kNumCases: usize = size_of::<[i8; 10]>();
        rt::large!(case_labels, [*mut CodeAssemblerLabel; 10]);
        rt::large!(case_values, [i32; 10]);
        for i in 0..kNumCases {
            *(case_labels as *mut *mut CodeAssemblerLabel).add(i) =
                (*(&raw const kJumpTable as *const ObjectToStringAssembler_GenerateObjectToStringImpl_Struct).add(i))
                    .label;
            *(case_values as *mut i32).add(i) =
                (*(&raw const kJumpTable as *const ObjectToStringAssembler_GenerateObjectToStringImpl_Struct).add(i))
                    .value as i32;
        }
        CodeAssembler::Switch(
            &raw mut (*this).base.base.base_CodeAssembler,
            receiver_instance_type.to_Node_ptr(),
            &raw mut if_object,
            case_values as *const i32,
            case_labels as *mut *mut CodeAssemblerLabel,
            size_of::<[i8; 10]>(),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_arguments);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_default,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::ArgumentsToStringConstant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_array);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_default,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::ArrayToStringConstant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_boolean);
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let boolean_constructor =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::BOOLEAN_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let boolean_initial_map = CodeAssembler_CheckedNode_34a6::to_TNode_Map_Map(&mut CodeAssembler::Cast_a388(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(&raw mut (*this).base.base, boolean_constructor),
            rt::EMPTY.as_ptr(),
        ));
        let boolean_prototype = CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, boolean_initial_map);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_default,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::BooleanToStringConstant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable_JSAnyNotSmi::op_assign(
            &raw mut var_holder,
            TNode_JSAnyNotSmi::new_JSPrototype(boolean_prototype),
        );
        TypedCodeAssemblerVariable_Map::op_assign(
            &raw mut var_holder_map,
            CodeStubAssembler::LoadMap(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_JSPrototype(boolean_prototype),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_date);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_default,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::DateToStringConstant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_error);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_default,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::ErrorToStringConstant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_function);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_default,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::FunctionToStringConstant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_number);
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let number_constructor =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::NUMBER_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let number_initial_map = CodeAssembler_CheckedNode_34a6::to_TNode_Map_Map(&mut CodeAssembler::Cast_a388(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(&raw mut (*this).base.base, number_constructor),
            rt::EMPTY.as_ptr(),
        ));
        let number_prototype = CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, number_initial_map);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_default,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::NumberToStringConstant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable_JSAnyNotSmi::op_assign(
            &raw mut var_holder,
            TNode_JSAnyNotSmi::new_JSPrototype(number_prototype),
        );
        TypedCodeAssemblerVariable_Map::op_assign(
            &raw mut var_holder_map,
            CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSPrototype(number_prototype)),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_object);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_default,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::ObjectToStringConstant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_primitive);
        {
            let mut return_undefined = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut return_undefined,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _return_undefined = rt::guard(&raw mut return_undefined);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsStringInstanceType(
                    &raw mut (*this).base.base,
                    TNode_Int32T::new_Uint16T(receiver_instance_type),
                )),
                &raw mut if_string,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBigIntInstanceType(
                    &raw mut (*this).base.base,
                    TNode_Int32T::new_Uint16T(receiver_instance_type),
                )),
                &raw mut if_bigint,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBooleanMap(
                    &raw mut (*this).base.base,
                    TNode_Object::new_Map(receiver_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a64d7.p() }),
                )),
                &raw mut if_boolean,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsHeapNumberMap(
                    &raw mut (*this).base.base,
                    TNode_Object::new_Map(receiver_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_644be.p() }),
                )),
                &raw mut if_number,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSymbolMap(
                    &raw mut (*this).base.base,
                    TNode_Object::new_Map(receiver_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_84d56.p() }),
                )),
                &raw mut if_symbol,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                    &raw mut (*this).base.base,
                    TNode_Object::new_JSAny(receiver),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fd9ab.p() }),
                )),
                &raw mut return_undefined,
                goto_hint::kNone,
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Object::new_ReadOnly_InternalizedString(CodeStubAssembler::NullToStringConstant(
                    &raw mut (*this).base.base,
                )),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_undefined);
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Object::new_ReadOnly_InternalizedString(CodeStubAssembler::UndefinedToStringConstant(
                    &raw mut (*this).base.base,
                )),
            );
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_regexp);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_default,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::RegexpToStringConstant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_string);
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let string_constructor =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::STRING_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let string_initial_map = CodeAssembler_CheckedNode_34a6::to_TNode_Map_Map(&mut CodeAssembler::Cast_a388(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(&raw mut (*this).base.base, string_constructor),
            rt::EMPTY.as_ptr(),
        ));
        let string_prototype = CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, string_initial_map);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_default,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::StringToStringConstant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable_JSAnyNotSmi::op_assign(
            &raw mut var_holder,
            TNode_JSAnyNotSmi::new_JSPrototype(string_prototype),
        );
        TypedCodeAssemblerVariable_Map::op_assign(
            &raw mut var_holder_map,
            CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSPrototype(string_prototype)),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_symbol);
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let symbol_constructor =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::SYMBOL_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let symbol_initial_map = CodeAssembler_CheckedNode_34a6::to_TNode_Map_Map(&mut CodeAssembler::Cast_a388(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(&raw mut (*this).base.base, symbol_constructor),
            rt::EMPTY.as_ptr(),
        ));
        let symbol_prototype = CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, symbol_initial_map);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_default,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::ObjectToStringConstant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable_JSAnyNotSmi::op_assign(
            &raw mut var_holder,
            TNode_JSAnyNotSmi::new_JSPrototype(symbol_prototype),
        );
        TypedCodeAssemblerVariable_Map::op_assign(
            &raw mut var_holder_map,
            CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSPrototype(symbol_prototype)),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_bigint);
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let bigint_constructor =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::BIGINT_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let bigint_initial_map = CodeAssembler_CheckedNode_34a6::to_TNode_Map_Map(&mut CodeAssembler::Cast_a388(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(&raw mut (*this).base.base, bigint_constructor),
            rt::EMPTY.as_ptr(),
        ));
        let bigint_prototype = CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, bigint_initial_map);
        TypedCodeAssemblerVariable_String_::op_assign(
            &raw mut var_default,
            TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::ObjectToStringConstant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable_JSAnyNotSmi::op_assign(
            &raw mut var_holder,
            TNode_JSAnyNotSmi::new_JSPrototype(bigint_prototype),
        );
        TypedCodeAssemblerVariable_Map::op_assign(
            &raw mut var_holder_map,
            CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSPrototype(bigint_prototype)),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_value);
        {
            let mut if_value_is_number = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_value_is_number,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_value_is_number = rt::guard(&raw mut if_value_is_number);
            let mut if_value_is_boolean = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_value_is_boolean,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_value_is_boolean = rt::guard(&raw mut if_value_is_boolean);
            let mut if_value_is_symbol = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_value_is_symbol,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_value_is_symbol = rt::guard(&raw mut if_value_is_symbol);
            let mut if_value_is_bigint = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_value_is_bigint,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_value_is_bigint = rt::guard(&raw mut if_value_is_bigint);
            let mut if_value_is_string = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_value_is_string,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_value_is_string = rt::guard(&raw mut if_value_is_string);
            let receiver_value = CodeStubAssembler::LoadJSPrimitiveWrapperValue(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_JSPrimitiveWrapper_JSPrimitiveWrapper(
                    &mut CodeAssembler::Cast_JSAnyNotSmi(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        receiver_heap_object,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            // We need to start with the object to see if the value was a subclass
            // which might have interesting properties.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode_MaybeObject::new_Object(receiver_value),
                )),
                &raw mut if_value_is_number,
                goto_hint::kNone,
            );
            let receiver_value_map = CodeStubAssembler::LoadMap(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    receiver_value,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsHeapNumberMap(
                    &raw mut (*this).base.base,
                    TNode_Object::new_Map(receiver_value_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fe6d4.p() }),
                )),
                &raw mut if_value_is_number,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBooleanMap(
                    &raw mut (*this).base.base,
                    TNode_Object::new_Map(receiver_value_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_83819.p() }),
                )),
                &raw mut if_value_is_boolean,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSymbolMap(
                    &raw mut (*this).base.base,
                    TNode_Object::new_Map(receiver_value_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c12a1.p() }),
                )),
                &raw mut if_value_is_symbol,
                goto_hint::kNone,
            );
            let receiver_value_instance_type =
                CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, receiver_value_map);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBigIntInstanceType(
                    &raw mut (*this).base.base,
                    TNode_Int32T::new_Uint16T(receiver_value_instance_type),
                )),
                &raw mut if_value_is_bigint,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut if_value_is_string);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_value_is_number);
            TypedCodeAssemblerVariable_String_::op_assign(
                &raw mut var_default,
                TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::NumberToStringConstant(
                    &raw mut (*this).base.base,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_value_is_boolean);
            TypedCodeAssemblerVariable_String_::op_assign(
                &raw mut var_default,
                TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::BooleanToStringConstant(
                    &raw mut (*this).base.base,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_value_is_string);
            TypedCodeAssemblerVariable_String_::op_assign(
                &raw mut var_default,
                TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::StringToStringConstant(
                    &raw mut (*this).base.base,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_value_is_bigint);
            TypedCodeAssemblerVariable_String_::op_assign(
                &raw mut var_default,
                TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::ObjectToStringConstant(
                    &raw mut (*this).base.base,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_value_is_symbol);
            TypedCodeAssemblerVariable_String_::op_assign(
                &raw mut var_default,
                TNode_String_::new_ReadOnly_InternalizedString(CodeStubAssembler::ObjectToStringConstant(
                    &raw mut (*this).base.base,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut checkstringtag);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut checkstringtag);
        {
            let mut return_default = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut return_default,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _return_default = rt::guard(&raw mut return_default);
            let tag = TNode_Object::new_JSAny(CodeStubAssembler::GetInterestingProperty_TNode_JSAny(
                &raw mut (*this).base.base,
                context,
                receiver,
                &raw mut var_holder,
                &raw mut var_holder_map,
                TNode_Name::new_ReadOnly_Symbol(CodeStubAssembler::ToStringTagSymbolConstant(
                    &raw mut (*this).base.base,
                )),
                &raw mut return_default,
            ));
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode_MaybeObject::new_Object(tag),
                )),
                &raw mut return_default,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsString(
                    &raw mut (*this).base.base,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            tag,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                &raw mut return_default,
                goto_hint::kNone,
            );
            ObjectBuiltinsAssembler::ReturnToStringFormat(
                this as *mut ObjectBuiltinsAssembler,
                context,
                CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    tag,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_default);
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Object::new_String_(TypedCodeAssemblerVariable_String_::value(&raw const var_default)),
            );
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_proxy);
        {
            receiver_heap_object = TypedCodeAssemblerVariable_JSAnyNotSmi::value(&raw const var_holder);
            receiver_map = TypedCodeAssemblerVariable_Map::value(&raw const var_holder_map);
            // Check if the proxy has been revoked.
            let mut throw_proxy_handler_revoked = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut throw_proxy_handler_revoked,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _throw_proxy_handler_revoked = rt::guard(&raw mut throw_proxy_handler_revoked);
            let handler =
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::LoadObjectField(
                        &raw mut (*this).base.base,
                        TNode_HeapObject::new_JSAnyNotSmi(receiver_heap_object),
                        offset_of!(JSProxy, handler_) as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::JSAnyIsNotPrimitive(&raw mut (*this).base.base, handler)),
                &raw mut throw_proxy_handler_revoked,
                goto_hint::kNone,
            );
            // If {receiver_heap_object} is a proxy for a JSArray, we default to
            // "[object Array]", otherwise we default to "[object Object]" or "[object
            // Function]" here, depending on whether the {receiver_heap_object} is
            // callable. The order matters here, i.e. we need to execute the
            // %ArrayIsArray check before the [[Get]] below, as the exception is
            // observable.
            let receiver_is_array = CodeAssembler::CallRuntime_Object_TNode_JSAnyNotSmi(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kArrayIsArray,
                TNode_Object::new_Context(context),
                receiver_heap_object,
            );
            let builtin_tag: TNode_String_ = {
                rt::large_temp!(t_1, __Cr_function_fn_b6da7);
                rt::large_temp!(t_2, __Cr_function_fn_b6da7);
                CodeStubAssembler::Select_String_(
                    &raw mut (*this).base.base,
                    CodeStubAssembler::IsTrue(
                        &raw mut (*this).base.base,
                        receiver_is_array,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_4491d.p(),
                        }),
                    ),
                    {
                        __Cr_function_fn_b6da7::__Cr_ctor_Lambda_void_Lambda_647_6ccdd(
                            t_1.p(),
                            ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1191 { this_: this },
                        );
                        t_1.live()
                    },
                    {
                        __Cr_function_fn_b6da7::__Cr_ctor_Lambda_void_Lambda_647_5ee72(
                            t_2.p(),
                            ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1192 {
                                this_: this,
                                receiver_map,
                            },
                        );
                        t_2.live()
                    },
                    branch_hint::kNone,
                )
            };
            let mut var_tag = rt::room!(TypedCodeAssemblerVariable_Object);
            TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
                &raw mut var_tag,
                TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                    &raw mut (*this).base.base,
                    context,
                    TNode_JSAny::new_JSAnyNotSmi(receiver_heap_object),
                    Handle_Name::new_Symbol(FactoryBase_Factory::to_string_tag_symbol(Isolate::factory(
                        CodeAssembler::isolate(&raw const (*this).base.base.base_CodeAssembler),
                    )
                        as *mut FactoryBase_Factory)),
                )),
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_tag = rt::guard(&raw mut var_tag);
            let mut if_tagisnotstring = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_tagisnotstring,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_tagisnotstring = rt::guard(&raw mut if_tagisnotstring);
            let mut if_tagisstring = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_tagisstring,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_tagisstring = rt::guard(&raw mut if_tagisstring);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(&raw const var_tag)),
                )),
                &raw mut if_tagisnotstring,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsString(
                    &raw mut (*this).base.base,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            TypedCodeAssemblerVariable_Object::value(&raw const var_tag),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                &raw mut if_tagisstring,
                &raw mut if_tagisnotstring,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_tagisnotstring);
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut var_tag, TNode_Object::new_String_(builtin_tag));
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut if_tagisstring);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_tagisstring);
            ObjectBuiltinsAssembler::ReturnToStringFormat(
                this as *mut ObjectBuiltinsAssembler,
                context,
                CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_Object::value(&raw const var_tag),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut throw_proxy_handler_revoked);
            CodeStubAssembler::ThrowTypeError(
                &raw mut (*this).base.base,
                context,
                message_template::kProxyRevoked,
                c"Object.prototype.toString".as_ptr(),
                std::ptr::null::<i8>(),
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ObjectToStringDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: ObjectToStringDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssembler_GenerateObjectToStringImpl_Struct {
    pub value: InstanceType,
    pub label: *mut CodeAssemblerLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1191 {
    pub this_: *mut ObjectToStringAssembler,
}

impl ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1191 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_ReadOnly_InternalizedString {
        CodeStubAssembler::ArrayStringConstant(&raw mut (*(*this).this_).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1192 {
    pub this_: *mut ObjectToStringAssembler,
    pub receiver_map: TNode_Map,
}

impl ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_1192 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_String_ {
        rt::large_temp!(t_1, __Cr_function_fn_b6da7);
        rt::large_temp!(t_2, __Cr_function_fn_b6da7);
        CodeStubAssembler::Select_String_(
            &raw mut (*(*this).this_).base.base,
            CodeStubAssembler::IsCallableMap(&raw mut (*(*this).this_).base.base, (*this).receiver_map),
            {
                __Cr_function_fn_b6da7::__Cr_ctor_Lambda_void_Lambda_647_b7c9a(
                    t_1.p(),
                    ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1195 { this_: (*this).this_ },
                );
                t_1.live()
            },
            {
                __Cr_function_fn_b6da7::__Cr_ctor_Lambda_void_Lambda_647_e1dfe(
                    t_2.p(),
                    ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1196 { this_: (*this).this_ },
                );
                t_2.live()
            },
            branch_hint::kNone,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1195 {
    pub this_: *mut ObjectToStringAssembler,
}

impl ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1195 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_ReadOnly_InternalizedString {
        CodeStubAssembler::FunctionStringConstant(&raw mut (*(*this).this_).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1196 {
    pub this_: *mut ObjectToStringAssembler,
}

impl ObjectToStringAssembler_GenerateObjectToStringImpl_Lambda_call_Lambda_1196 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_ReadOnly_InternalizedString {
        CodeStubAssembler::ObjectStringConstant(&raw mut (*(*this).this_).base.base)
    }
}

impl Generate {
    pub unsafe fn ObjectCreate(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ObjectCreateAssembler);
        ObjectCreateAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ObjectCreate".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1224,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ObjectCreate);
        ObjectCreateAssembler::GenerateObjectCreateImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectCreateAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for ObjectCreateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectCreateAssembler) { ObjectCreateAssembler::dtor(this) }
}

impl ObjectCreateAssembler {
    pub unsafe fn GenerateObjectCreateImpl(this: *mut Self) {
        let kPrototypeArg: i32 = 0;
        let kPropertiesArg: i32 = 1;
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(Self::UncheckedParameter_Int32T(
                this,
                Builtin_ObjectCreate_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(&raw mut args, &raw mut (*this).base.base, argc);
        let prototype =
            TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, kPrototypeArg));
        let properties =
            TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, kPropertiesArg));
        let native_context = Self::Parameter_NativeContext(
            this,
            Builtin_ObjectCreate_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0ca08.p() }),
        );
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_runtime,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _call_runtime = rt::guard(&raw mut call_runtime);
        let mut prototype_valid = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut prototype_valid,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _prototype_valid = rt::guard(&raw mut prototype_valid);
        let mut no_properties = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut no_properties,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _no_properties = rt::guard(&raw mut no_properties);
        CodeAssembler::Comment(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Argument 1 check: prototype".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_99cd7.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                &raw mut (*this).base.base,
                prototype,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a360c.p() }),
            )),
            &raw mut prototype_valid,
            goto_hint::kNone,
        );
        CodeStubAssembler::BranchIfJSReceiver(
            &raw mut (*this).base.base,
            prototype,
            &raw mut prototype_valid,
            &raw mut call_runtime,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut prototype_valid);
        CodeAssembler::Comment(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Argument 2 check: properties".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f88f7.p() }),
            ),
        );
        // Check that we have a simple object
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_Object(properties),
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        // Undefined implies no properties.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                properties,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4949a.p() }),
            )),
            &raw mut no_properties,
            goto_hint::kNone,
        );
        let properties_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                properties,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSpecialReceiverMap(
                &raw mut (*this).base.base,
                properties_map,
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        // Stay on the fast path only if there are no elements.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode_0ae0::new_FixedArrayBase(CodeStubAssembler::LoadElements(
                    &raw mut (*this).base.base,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        properties,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                TNode_0ae0::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
                    &raw mut (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cb8d5.p() }),
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        // Handle dictionary objects or fast objects with properties in runtime.
        let bit_field3 = CodeStubAssembler::LoadMapBitField3(&raw mut (*this).base.base, properties_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_21_1(
                &raw mut (*this).base.base,
                TNode_Word32T::new_Uint32T(bit_field3),
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_i32_10_10(
                &raw mut (*this).base.base,
                TNode_Word32T::new_Uint32T(bit_field3),
            )),
            &raw mut call_runtime,
            &raw mut no_properties,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut no_properties);
        {
            let mut map = rt::room!(TypedCodeAssemblerVariable_Map);
            TypedCodeAssemblerVariable_Map::ctor(&raw mut map, &raw mut (*this).base.base.base_CodeAssembler);
            let _map = rt::guard(&raw mut map);
            let mut new_properties = rt::room!(TypedCodeAssemblerVariable_HeapObject);
            TypedCodeAssemblerVariable_HeapObject::ctor(
                &raw mut new_properties,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _new_properties = rt::guard(&raw mut new_properties);
            let mut null_proto = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut null_proto,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _null_proto = rt::guard(&raw mut null_proto);
            let mut non_null_proto = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut non_null_proto,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _non_null_proto = rt::guard(&raw mut non_null_proto);
            let mut instantiate_map = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut instantiate_map,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _instantiate_map = rt::guard(&raw mut instantiate_map);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                    &raw mut (*this).base.base,
                    prototype,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bf9b0.p() }),
                )),
                &raw mut null_proto,
                &raw mut non_null_proto,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut null_proto);
            TypedCodeAssemblerVariable_Map::op_assign(
                &raw mut map,
                CodeStubAssembler::LoadSlowObjectWithNullPrototypeMap(&raw mut (*this).base.base, native_context),
            );
            TypedCodeAssemblerVariable_HeapObject::op_assign(
                &raw mut new_properties,
                TNode_HeapObject::new_NameDictionary(CodeStubAssembler::AllocatePropertyDictionary(
                    &raw mut (*this).base.base,
                    NameDictionary::kInitialCapacity,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut instantiate_map);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut non_null_proto);
            TypedCodeAssemblerVariable_HeapObject::op_assign(
                &raw mut new_properties,
                TNode_HeapObject::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
                    &raw mut (*this).base.base,
                )),
            );
            let object_function =
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                        &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                        TNode_Context::new_NativeContext(native_context),
                        Context::OBJECT_FUNCTION_INDEX as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            TypedCodeAssemblerVariable_Map::op_assign(
                &raw mut map,
                CodeAssembler_CheckedNode_34a6::to_TNode_Map_Map(&mut CodeAssembler::Cast_a388(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(&raw mut (*this).base.base, object_function),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_Object(prototype),
                    TNode_0ae0::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(
                        &raw mut (*this).base.base,
                        TypedCodeAssemblerVariable_Map::value(&raw const map),
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_27bef.p() }),
                )),
                &raw mut instantiate_map,
                goto_hint::kNone,
            );
            let prototype_map = CodeStubAssembler::LoadMap(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    prototype,
                    rt::EMPTY.as_ptr(),
                )),
            );
            // Try loading the prototype info.
            let prototype_info = TorqueGeneratedExportedMacrosAssembler::LoadMapPrototypeInfo(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                prototype_map,
                &raw mut call_runtime,
            );
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"Load ObjectCreateMap from PrototypeInfo".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9cf07.p() }),
                ),
            );
            let derived_maps =
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::LoadObjectField(
                        &raw mut (*this).base.base,
                        TNode_HeapObject::new_PrototypeInfo(prototype_info),
                        offset_of!(PrototypeInfo, derived_maps_) as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            // In case it exists, derived maps is a weak array list where the first
            // element is the object create map.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode_0ae0::new_HeapObject(derived_maps),
                    TNode_0ae0::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                        &raw mut (*this).base.base,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_75309.p() }),
                )),
                &raw mut call_runtime,
                goto_hint::kNone,
            );
            let maybe_map = CodeAssembler::UncheckedCast_MaybeObject_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField_TNode_IntPtrT(
                    &raw mut (*this).base.base,
                    derived_maps,
                    CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        WeakArrayList::kHeaderSize as isize,
                    ),
                ),
            );
            TypedCodeAssemblerVariable_Map::op_assign(
                &raw mut map,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak_CodeAssemblerLabel_ptr(
                        &raw mut (*this).base.base,
                        maybe_map,
                        &raw mut call_runtime,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            // Only use the cached map in PrototypeInfo if the prototype belongs to
            // the same native context, matching Map::GetObjectCreateMap.
            let mut is_same_context = TNode_BoolT::new();
            let constructor =
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadMapConstructorOrBackPointerOrNativeContext(
                        &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                        TypedCodeAssemblerVariable_Map::value(&raw const map),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            // Given that we already have both object_function and the initial map,
            // this is a faster version of BelongsToSameNativeContextAs.
            is_same_context = CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode_0ae0::new_JSFunction(constructor),
                TNode_0ae0::new_JSFunction(object_function),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_48509.p() }),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(is_same_context),
                &raw mut call_runtime,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut instantiate_map);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut instantiate_map);
            let instance = CodeStubAssembler::AllocateJSObjectFromMap(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable_Map::value(&raw const map),
                optional_TNode_HeapObject::new_TNode_HeapObject_0(TypedCodeAssemblerVariable_HeapObject::value(
                    &raw const new_properties,
                )),
                optional_TNode_FixedArray::new_nullopt_t(nullopt),
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                CodeStubAssembler::kNoSlackTracking,
            );
            CodeStubArguments::PopAndReturn(&raw mut args, TNode_JSAny::new_JSObject(instance));
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut call_runtime);
        let result = CodeAssembler::CallRuntime_JSAny_TNode_Object_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kObjectCreate,
            TNode_Object::new_NativeContext(native_context),
            prototype,
            properties,
        );
        CodeStubArguments::PopAndReturn(&raw mut args, result);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_NativeContext(
        this: *mut Self,
        index: Builtin_ObjectCreate_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_NativeContext {
        CodeAssembler::Parameter_NativeContext(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_ObjectCreate_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ObjectIs(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ObjectIsAssembler);
        ObjectIsAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ObjectIs".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1340,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ObjectIs);
        ObjectIsAssembler::GenerateObjectIsImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectIsAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for ObjectIsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectIsAssembler) { ObjectIsAssembler::dtor(this) }
}

impl ObjectIsAssembler {
    pub unsafe fn GenerateObjectIsImpl(this: *mut Self) {
        let left = Self::Parameter_Object(
            this,
            Builtin_ObjectIs_InterfaceDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_218ee.p() }),
        );
        let right = Self::Parameter_Object(
            this,
            Builtin_ObjectIs_InterfaceDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8db8a.p() }),
        );
        let mut return_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_true,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_true = rt::guard(&raw mut return_true);
        let mut return_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_false,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_false = rt::guard(&raw mut return_false);
        CodeStubAssembler::BranchIfSameValue(
            &raw mut (*this).base.base,
            left,
            right,
            &raw mut return_true,
            &raw mut return_false,
            code_stub_assembler_same_value_mode::kFull,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_true);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ObjectIs_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn CreateIterResultObject(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CreateIterResultObjectAssembler);
        CreateIterResultObjectAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateIterResultObject".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1354,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CreateIterResultObject);
        CreateIterResultObjectAssembler::GenerateCreateIterResultObjectImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateIterResultObjectAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for CreateIterResultObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateIterResultObjectAssembler) { CreateIterResultObjectAssembler::dtor(this) }
}

impl CreateIterResultObjectAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCreateIterResultObjectImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            CreateIterResultObjectDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_08ce1.p() }),
        );
        let done = Self::Parameter_Boolean(
            this,
            CreateIterResultObjectDescriptor::kDone,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_40b83.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            CreateIterResultObjectDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5acb3.p() }),
        );
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
                Context::ITERATOR_RESULT_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let result = CodeStubAssembler::AllocateJSObjectFromMap(
            &raw mut (*this).base.base,
            map,
            optional_TNode_HeapObject::new_nullopt_t(nullopt),
            optional_TNode_FixedArray::new_nullopt_t(nullopt),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kNoSlackTracking,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSObject(result),
            JSIteratorResult::kValueOffset as i32,
            value,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Boolean(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSObject(result),
            JSIteratorResult::kDoneOffset as i32,
            done,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSObject(result),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Boolean(
        this: *mut Self,
        index: CreateIterResultObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Boolean {
        CodeAssembler::Parameter_Boolean(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CreateIterResultObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CreateIterResultObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn HasProperty(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(HasPropertyAssembler);
        HasPropertyAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"HasProperty".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1371,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::HasProperty);
        HasPropertyAssembler::GenerateHasPropertyImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasPropertyAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for HasPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut HasPropertyAssembler) { HasPropertyAssembler::dtor(this) }
}

impl HasPropertyAssembler {
    pub unsafe fn GenerateHasPropertyImpl(this: *mut Self) {
        let key = Self::Parameter_Object(
            this,
            HasPropertyDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cb3ba.p() }),
        );
        let object = Self::Parameter_JSAny(
            this,
            HasPropertyDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_85b5a.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            HasPropertyDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_82b26.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeStubAssembler::HasProperty(
                &raw mut (*this).base.base,
                context,
                object,
                key,
                CodeStubAssembler::kHasProperty,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: HasPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: HasPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: HasPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn InstanceOf(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(InstanceOfAssembler);
        InstanceOfAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"InstanceOf".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1379,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::InstanceOf);
        InstanceOfAssembler::GenerateInstanceOfImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceOfAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for InstanceOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstanceOfAssembler) { InstanceOfAssembler::dtor(this) }
}

impl InstanceOfAssembler {
    pub unsafe fn GenerateInstanceOfImpl(this: *mut Self) {
        let object = Self::Parameter_Object(
            this,
            CompareDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c0bee.p() }),
        );
        let callable = Self::Parameter_JSAny(
            this,
            CompareDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a3ee2.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            CompareDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_118b5.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeStubAssembler::InstanceOf(
                &raw mut (*this).base.base,
                object,
                callable,
                context,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CompareDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CompareDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CompareDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn InstanceOf_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(InstanceOf_WithFeedbackAssembler);
        InstanceOf_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"InstanceOf_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1387,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::InstanceOf_WithFeedback);
        InstanceOf_WithFeedbackAssembler::GenerateInstanceOf_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceOf_WithFeedbackAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for InstanceOf_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstanceOf_WithFeedbackAssembler) { InstanceOf_WithFeedbackAssembler::dtor(this) }
}

impl InstanceOf_WithFeedbackAssembler {
    pub unsafe fn GenerateInstanceOf_WithFeedbackImpl(this: *mut Self) {
        let object = Self::Parameter_Object(
            this,
            Compare_WithFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0c023.p() }),
        );
        let callable = Self::Parameter_JSAny(
            this,
            Compare_WithFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d74a1.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Compare_WithFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c7c9c.p() }),
        );
        let feedback_vector = Self::Parameter_Union_FeedbackVector_Undefined(
            this,
            Compare_WithFeedbackDescriptor::kFeedbackVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_09768.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, Compare_WithFeedbackDescriptor::kSlot);
        TorqueGeneratedExportedMacrosAssembler::CollectInstanceOfFeedback(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            callable,
            context,
            feedback_vector,
            slot,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeStubAssembler::InstanceOf(
                &raw mut (*this).base.base,
                object,
                callable,
                context,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Compare_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Union_FeedbackVector_Undefined(
        this: *mut Self,
        index: Compare_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Union_FeedbackVector_Undefined {
        CodeAssembler::Parameter_Union_FeedbackVector_Undefined(
            &raw mut (*this).base.base.base_CodeAssembler,
            index,
            loc,
        )
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Compare_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn InstanceOf_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(InstanceOf_BaselineAssembler);
        InstanceOf_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"InstanceOf_Baseline".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1399,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::InstanceOf_Baseline);
        InstanceOf_BaselineAssembler::GenerateInstanceOf_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceOf_BaselineAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for InstanceOf_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstanceOf_BaselineAssembler) { InstanceOf_BaselineAssembler::dtor(this) }
}

impl InstanceOf_BaselineAssembler {
    pub unsafe fn GenerateInstanceOf_BaselineImpl(this: *mut Self) {
        let object = Self::Parameter_Object(
            this,
            Compare_BaselineDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_75ef2.p() }),
        );
        let callable = Self::Parameter_JSAny(
            this,
            Compare_BaselineDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fecdd.p() }),
        );
        let context = CodeStubAssembler::LoadContextFromBaseline(&raw mut (*this).base.base);
        let feedback_vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(&raw mut (*this).base.base);
        let slot = Self::UncheckedParameter_UintPtrT(this, Compare_BaselineDescriptor::kSlot);
        TorqueGeneratedExportedMacrosAssembler::CollectInstanceOfFeedback(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            callable,
            context,
            TNode_Union_FeedbackVector_Undefined::new_FeedbackVector(feedback_vector),
            slot,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeStubAssembler::InstanceOf(
                &raw mut (*this).base.base,
                object,
                callable,
                context,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_BaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Compare_BaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_BaselineDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn OrdinaryHasInstance(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(OrdinaryHasInstanceAssembler);
        OrdinaryHasInstanceAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"OrdinaryHasInstance".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1411,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::OrdinaryHasInstance);
        OrdinaryHasInstanceAssembler::GenerateOrdinaryHasInstanceImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrdinaryHasInstanceAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for OrdinaryHasInstanceAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OrdinaryHasInstanceAssembler) { OrdinaryHasInstanceAssembler::dtor(this) }
}

impl OrdinaryHasInstanceAssembler {
    pub unsafe fn GenerateOrdinaryHasInstanceImpl(this: *mut Self) {
        let constructor = Self::Parameter_Object(
            this,
            CompareDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_98411.p() }),
        );
        let object = Self::Parameter_Object(
            this,
            CompareDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a6051.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            CompareDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bb91f.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeStubAssembler::OrdinaryHasInstance(
                &raw mut (*this).base.base,
                context,
                constructor,
                object,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CompareDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CompareDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn CreateGeneratorObject(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CreateGeneratorObjectAssembler);
        CreateGeneratorObjectAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateGeneratorObject".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1419,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CreateGeneratorObject);
        CreateGeneratorObjectAssembler::GenerateCreateGeneratorObjectImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateGeneratorObjectAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for CreateGeneratorObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateGeneratorObjectAssembler) { CreateGeneratorObjectAssembler::dtor(this) }
}

impl CreateGeneratorObjectAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCreateGeneratorObjectImpl(this: *mut Self) {
        let closure = Self::Parameter_JSFunction(
            this,
            CreateGeneratorObjectDescriptor::kClosure,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3a7c3.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            CreateGeneratorObjectDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1954d.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            CreateGeneratorObjectDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b9c81.p() }),
        );
        // Get the initial map from the function, jumping to the runtime if we don't
        // have one.
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut runtime,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _runtime = rt::guard(&raw mut runtime);
        CodeStubAssembler::GotoIfForceSlowPath(&raw mut (*this).base.base, &raw mut runtime);
        let map = CodeStubAssembler::LoadJSFunctionInitialMap(&raw mut (*this).base.base, closure, &raw mut runtime);
        let shared = CodeStubAssembler::LoadObjectField_SharedFunctionInfo(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSFunction(closure),
            offset_of!(JSFunction, shared_function_info_) as i32,
        );
        // TODO(40931165): load bytecode array from function's dispatch table entry
        // when available instead of shared function info.
        let bytecode_array = CodeStubAssembler::LoadSharedFunctionInfoBytecodeArray(&raw mut (*this).base.base, shared);
        let parameter_count = CodeAssembler::Signed(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeStubAssembler::LoadBytecodeArrayParameterCountWithoutReceiver(
                    &raw mut (*this).base.base,
                    bytecode_array,
                )),
            )),
        );
        let frame_size = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(CodeStubAssembler::LoadObjectField_Int32T(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_BytecodeArray(bytecode_array),
                offset_of!(BytecodeArray, frame_size_) as i32,
            )),
        );
        let length = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::WordSar_TNode_IntPtrT_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                frame_size,
                TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    kSystemPointerSizeLog2 as isize,
                )),
            ),
            parameter_count,
        );
        let parameters_and_registers = CodeStubAssembler::AllocateFixedArray_IntPtrT(
            &raw mut (*this).base.base,
            HOLEY_ELEMENTS,
            length,
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            optional_TNode_Map::new(nullopt),
        );
        CodeStubAssembler::FillFixedArrayWithValue_IntPtrT_TNode_FixedArrayBase(
            &raw mut (*this).base.base,
            HOLEY_ELEMENTS,
            parameters_and_registers,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            length,
            root_index::kUndefinedValue,
        );
        // TODO(cbruni): support start_offset to avoid double initialization.
        let result = CodeStubAssembler::AllocateJSObjectFromMap(
            &raw mut (*this).base.base,
            map,
            optional_TNode_HeapObject::new_nullopt_t(nullopt),
            optional_TNode_FixedArray::new_nullopt_t(nullopt),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kWithSlackTracking,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_JSFunction(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSObject(result),
            offset_of!(JSGeneratorObject, function_) as i32,
            closure,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Context(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSObject(result),
            offset_of!(JSGeneratorObject, context_) as i32,
            context,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSObject(result),
            offset_of!(JSGeneratorObject, receiver_) as i32,
            receiver,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_FixedArrayBase(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSObject(result),
            offset_of!(JSGeneratorObject, parameters_and_registers_) as i32,
            parameters_and_registers,
        );
        let resume_mode = CodeAssembler::SmiConstant_ResumeMode(
            &raw mut (*this).base.base.base_CodeAssembler,
            JSGeneratorObject::kNext,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSObject(result),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
            resume_mode,
        );
        let executing = CodeAssembler::SmiConstant(
            &raw mut (*this).base.base.base_CodeAssembler,
            JSGeneratorObject::kGeneratorExecuting,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSObject(result),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            executing,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base,
                TNode_Int32T::new_Uint16T(CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, map)),
                JS_ASYNC_GENERATOR_OBJECT_TYPE as i32,
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSObject(result),
            offset_of!(JSAsyncGeneratorObject, is_awaiting_) as i32,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut done);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSObject(result),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut runtime);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_cd5a(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kCreateJSGeneratorObject,
                TNode_Object::new_Context(context),
                closure,
                receiver,
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CreateGeneratorObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: CreateGeneratorObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSFunction {
        CodeAssembler::Parameter_JSFunction(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CreateGeneratorObjectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn OrdinaryGetOwnPropertyDescriptor(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(OrdinaryGetOwnPropertyDescriptorAssembler);
        OrdinaryGetOwnPropertyDescriptorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"OrdinaryGetOwnPropertyDescriptor".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1488,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::OrdinaryGetOwnPropertyDescriptor);
        OrdinaryGetOwnPropertyDescriptorAssembler::GenerateOrdinaryGetOwnPropertyDescriptorImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrdinaryGetOwnPropertyDescriptorAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for OrdinaryGetOwnPropertyDescriptorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OrdinaryGetOwnPropertyDescriptorAssembler) {
        OrdinaryGetOwnPropertyDescriptorAssembler::dtor(this)
    }
}

impl OrdinaryGetOwnPropertyDescriptorAssembler {
    pub unsafe fn GenerateOrdinaryGetOwnPropertyDescriptorImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            OrdinaryGetOwnPropertyDescriptorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0ac04.p() }),
        );
        let object = Self::Parameter_JSReceiver(
            this,
            OrdinaryGetOwnPropertyDescriptorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2b58e.p() }),
        );
        let name = Self::Parameter_Name(
            this,
            OrdinaryGetOwnPropertyDescriptorDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_04028.p() }),
        );
        let mut if_notunique_name = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_notunique_name,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_notunique_name = rt::guard(&raw mut if_notunique_name);
        let mut if_iskeyunique = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_iskeyunique,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_iskeyunique = rt::guard(&raw mut if_iskeyunique);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut if_keyisindex = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_keyisindex,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_keyisindex = rt::guard(&raw mut if_keyisindex);
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_runtime,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_runtime = rt::guard(&raw mut call_runtime);
        let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut var_index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_index = rt::guard(&raw mut var_index);
        let mut var_name = rt::room!(TypedCodeAssemblerVariable_Name);
        TypedCodeAssemblerVariable_Name::ctor_TNode_Name(
            &raw mut var_name,
            name,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_name = rt::guard(&raw mut var_name);
        let mut result = rt::room!(TypedCodeAssemblerVariable_HeapObject);
        TypedCodeAssemblerVariable_HeapObject::ctor_TNode_HeapObject(
            &raw mut result,
            TNode_HeapObject::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _result = rt::guard(&raw mut result);
        CodeStubAssembler::TryToName(
            &raw mut (*this).base.base,
            TNode_Object::new_Name(name),
            &raw mut if_keyisindex,
            &raw mut var_index,
            &raw mut if_iskeyunique,
            &raw mut var_name,
            &raw mut call_runtime,
            &raw mut if_notunique_name,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_notunique_name);
        {
            let mut not_in_string_table = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut not_in_string_table,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _not_in_string_table = rt::guard(&raw mut not_in_string_table);
            // If the string was not found in the string table, then no regular
            // object can have a property with that name, so return |undefined|.
            CodeStubAssembler::TryInternalizeString(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Name_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Name(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    name,
                    rt::EMPTY.as_ptr(),
                )),
                &raw mut if_keyisindex,
                &raw mut var_index,
                &raw mut if_iskeyunique,
                &raw mut var_name,
                &raw mut done,
                &raw mut call_runtime,
            );
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_iskeyunique);
        {
            let mut if_found_value = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_found_value,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_found_value = rt::guard(&raw mut if_found_value);
            let mut if_not_found = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_not_found,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_not_found = rt::guard(&raw mut if_not_found);
            let mut var_value = rt::room!(TypedCodeAssemblerVariable_Object);
            TypedCodeAssemblerVariable_Object::ctor(&raw mut var_value, &raw mut (*this).base.base.base_CodeAssembler);
            let _var_value = rt::guard(&raw mut var_value);
            let mut var_details = rt::room!(TypedCodeAssemblerVariable_Uint32T);
            TypedCodeAssemblerVariable_Uint32T::ctor(
                &raw mut var_details,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_details = rt::guard(&raw mut var_details);
            let mut var_raw_value = rt::room!(TypedCodeAssemblerVariable_Object);
            TypedCodeAssemblerVariable_Object::ctor(
                &raw mut var_raw_value,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_raw_value = rt::guard(&raw mut var_raw_value);
            let map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSReceiver(object));
            let instance_type =
                TNode_Int32T::new_Uint16T(CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, map));
            CodeStubAssembler::TryGetOwnProperty_TypedCodeAssemblerVariable_Uint32T_ptr(
                &raw mut (*this).base.base,
                context,
                TNode_JSAny::new_JSReceiver(object),
                object,
                map,
                instance_type,
                TypedCodeAssemblerVariable_Name::value(&raw const var_name),
                &raw mut if_found_value,
                &raw mut var_value,
                &raw mut var_details,
                &raw mut var_raw_value,
                &raw mut done,
                &raw mut call_runtime,
                CodeStubAssembler::kReturnAccessorPair,
                CodeStubAssembler::kExpectingAnyReceiver,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_found_value);
            // 4. Return FromPropertyDetails(desc).
            TypedCodeAssemblerVariable_HeapObject::op_assign(
                &raw mut result,
                TNode_HeapObject::new_PropertyDescriptorObject(CodeStubAssembler::AllocatePropertyDescriptorObject(
                    &raw mut (*this).base.base,
                    context,
                )),
            );
            CodeStubAssembler::InitializePropertyDescriptorObject(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_PropertyDescriptorObject_PropertyDescriptorObject(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_HeapObject::value(&raw const result),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                TypedCodeAssemblerVariable_Object::value(&raw const var_value),
                TypedCodeAssemblerVariable_Uint32T::value(&raw const var_details),
                &raw mut call_runtime,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut done);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut done);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_HeapObject(TypedCodeAssemblerVariable_HeapObject::value(&raw const result)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_keyisindex);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut call_runtime);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut call_runtime);
        CodeAssembler::TailCallRuntime_TNode_JSReceiver_TNode_Name(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kGetOwnPropertyDescriptorObject,
            TNode_Object::new_Context(context),
            object,
            TypedCodeAssemblerVariable_Name::value(&raw const var_name),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: OrdinaryGetOwnPropertyDescriptorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSReceiver(
        this: *mut Self,
        index: OrdinaryGetOwnPropertyDescriptorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSReceiver {
        CodeAssembler::Parameter_JSReceiver(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Name(
        this: *mut Self,
        index: OrdinaryGetOwnPropertyDescriptorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Name {
        CodeAssembler::Parameter_Name(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ObjectGetOwnPropertyDescriptor(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ObjectGetOwnPropertyDescriptorAssembler);
        ObjectGetOwnPropertyDescriptorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ObjectGetOwnPropertyDescriptor".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1550,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ObjectGetOwnPropertyDescriptor);
        ObjectGetOwnPropertyDescriptorAssembler::GenerateObjectGetOwnPropertyDescriptorImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectGetOwnPropertyDescriptorAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl rt::Destroy for ObjectGetOwnPropertyDescriptorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectGetOwnPropertyDescriptorAssembler) {
        ObjectGetOwnPropertyDescriptorAssembler::dtor(this)
    }
}

impl ObjectGetOwnPropertyDescriptorAssembler {
    pub unsafe fn GenerateObjectGetOwnPropertyDescriptorImpl(this: *mut Self) {
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6bbc3.p() }),
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, &raw mut (*this).base.base, argc);
        let object_input = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, 0));
        let mut key = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, 1));
        // 1. Let obj be ? ToObject(O).
        let object = CodeStubAssembler::ToObject_Inline(&raw mut (*this).base.base, context, object_input);
        // 2. Let key be ? ToPropertyKey(P).
        key = CodeAssembler::CallBuiltin_Object_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::ToName,
            TNode_Object::new_Context(context),
            key,
        );
        // 3. Let desc be ? obj.[[GetOwnProperty]](key).
        let desc = CodeAssembler::CallBuiltin_Object_bcf7(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::GetOwnPropertyDescriptor,
            TNode_Object::new_Context(context),
            object,
            key,
        );
        // 4. Return FromPropertyDescriptor(desc).
        let result =
            ObjectBuiltinsAssembler::FromPropertyDescriptor(this as *mut ObjectBuiltinsAssembler, context, desc);
        CodeStubArguments::PopAndReturn(&raw mut args, TNode_JSAny::new_Union_Undefined_JSObject(result));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::ctor(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectBuiltinsAssembler::dtor(this as *mut ObjectBuiltinsAssembler); }
}

impl ObjectBuiltinsAssembler {
    // TODO(v8:11167) remove remove |context| and |object| parameters once
    // OrderedNameDictionary supported.
    pub unsafe fn AddToDictionaryIf(
        this: *mut Self,
        condition: TNode_BoolT,
        context: TNode_Context,
        object: TNode_Object,
        name_dictionary: TNode_HeapObject,
        name: Handle_Name,
        value: TNode_Object,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(condition),
            &raw mut done,
            goto_hint::kNone,
        );
        CodeStubAssembler::AddToDictionary_NameDictionary(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    name_dictionary,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            CodeAssembler::HeapConstantNoHole_Name(&raw mut (*this).base.base_CodeAssembler, name),
            value,
            bailout,
            optional_TNode_IntPtrT::new(nullopt),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
    }

    pub unsafe fn FromPropertyDescriptor_TNode_PropertyDescriptorObject(
        this: *mut Self,
        context: TNode_Context,
        desc: TNode_PropertyDescriptorObject,
    ) -> TNode_JSObject {
        let mut js_descriptor = rt::room!(TypedCodeAssemblerVariable_JSObject);
        TypedCodeAssemblerVariable_JSObject::ctor(&raw mut js_descriptor, &raw mut (*this).base.base_CodeAssembler);
        let _js_descriptor = rt::guard(&raw mut js_descriptor);
        let flags = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_PropertyDescriptorObject(desc),
            offset_of!(PropertyDescriptorObject, flags_) as i32,
        );
        let has_flags = CodeAssembler::Word32And_TNode_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            flags,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, PropertyDescriptorObject::kHasMask),
        );
        let mut if_accessor_desc = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_accessor_desc,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_accessor_desc = rt::guard(&raw mut if_accessor_desc);
        let mut if_data_desc = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_data_desc,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_data_desc = rt::guard(&raw mut if_data_desc);
        let mut if_generic_desc = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_generic_desc,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_generic_desc = rt::guard(&raw mut if_generic_desc);
        let mut return_desc = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_desc,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_desc = rt::guard(&raw mut return_desc);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(has_flags),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    PropertyDescriptorObject::kRegularAccessorPropertyBits,
                )),
            )),
            &raw mut if_accessor_desc,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(has_flags),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    PropertyDescriptorObject::kRegularDataPropertyBits,
                )),
            )),
            &raw mut if_data_desc,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_generic_desc);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_accessor_desc);
        TypedCodeAssemblerVariable_JSObject::op_assign(
            &raw mut js_descriptor,
            Self::ConstructAccessorDescriptor(
                this,
                context,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_PropertyDescriptorObject(desc),
                    offset_of!(PropertyDescriptorObject, get_) as i32,
                ),
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_PropertyDescriptorObject(desc),
                    offset_of!(PropertyDescriptorObject, set_) as i32,
                ),
                CodeStubAssembler::IsSetWord32_BitField_bool_0_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(flags),
                ),
                CodeStubAssembler::IsSetWord32_BitField_bool_2_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(flags),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_desc);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_data_desc);
        TypedCodeAssemblerVariable_JSObject::op_assign(
            &raw mut js_descriptor,
            Self::ConstructDataDescriptor(
                this,
                context,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_PropertyDescriptorObject(desc),
                    offset_of!(PropertyDescriptorObject, value_) as i32,
                ),
                CodeStubAssembler::IsSetWord32_BitField_bool_4_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(flags),
                ),
                CodeStubAssembler::IsSetWord32_BitField_bool_0_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(flags),
                ),
                CodeStubAssembler::IsSetWord32_BitField_bool_2_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(flags),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_desc);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_generic_desc);
        {
            let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
            let map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
            // We want to preallocate the slots for value, writable, get, set,
            // enumerable and configurable - a total of 6
            let properties = TNode_HeapObject::new_NameDictionary(CodeStubAssembler::AllocatePropertyDictionary(
                this as *mut CodeStubAssembler,
                6,
            ));
            let js_desc = CodeStubAssembler::AllocateJSObjectFromMap(
                this as *mut CodeStubAssembler,
                map,
                optional_TNode_HeapObject::new_TNode_HeapObject_ref_0(properties),
                optional_TNode_FixedArray::new_nullopt_t(nullopt),
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                CodeStubAssembler::kNoSlackTracking,
            );
            let mut bailout = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut bailout,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _bailout = rt::guard(&raw mut bailout);
            let factory = Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler));
            let value = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_PropertyDescriptorObject(desc),
                offset_of!(PropertyDescriptorObject, value_) as i32,
            );
            Self::AddToDictionaryIf(
                this,
                CodeStubAssembler::IsNotTheHole(
                    this as *mut CodeStubAssembler,
                    value,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c6a4c.p() }),
                ),
                context,
                TNode_Object::new_JSObject(js_desc),
                properties,
                Handle_Name::new_InternalizedString(FactoryBase_Factory::value_string(
                    factory as *mut FactoryBase_Factory,
                )),
                value,
                &raw mut bailout,
            );
            Self::AddToDictionaryIf(
                this,
                CodeStubAssembler::IsSetWord32_BitField_bool_5_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(flags),
                ),
                context,
                TNode_Object::new_JSObject(js_desc),
                properties,
                Handle_Name::new_InternalizedString(FactoryBase_Factory::writable_string(
                    factory as *mut FactoryBase_Factory,
                )),
                TNode_Object::new_Boolean(CodeStubAssembler::SelectBooleanConstant(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::IsSetWord32_BitField_bool_4_1(
                        this as *mut CodeStubAssembler,
                        TNode_Word32T::new_Int32T(flags),
                    ),
                )),
                &raw mut bailout,
            );
            let get = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_PropertyDescriptorObject(desc),
                offset_of!(PropertyDescriptorObject, get_) as i32,
            );
            Self::AddToDictionaryIf(
                this,
                CodeStubAssembler::IsNotTheHole(
                    this as *mut CodeStubAssembler,
                    get,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b2d51.p() }),
                ),
                context,
                TNode_Object::new_JSObject(js_desc),
                properties,
                Handle_Name::new_InternalizedString(FactoryBase_Factory::get_string(
                    factory as *mut FactoryBase_Factory,
                )),
                get,
                &raw mut bailout,
            );
            let set = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_PropertyDescriptorObject(desc),
                offset_of!(PropertyDescriptorObject, set_) as i32,
            );
            Self::AddToDictionaryIf(
                this,
                CodeStubAssembler::IsNotTheHole(
                    this as *mut CodeStubAssembler,
                    set,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d9e02.p() }),
                ),
                context,
                TNode_Object::new_JSObject(js_desc),
                properties,
                Handle_Name::new_InternalizedString(FactoryBase_Factory::set_string(
                    factory as *mut FactoryBase_Factory,
                )),
                set,
                &raw mut bailout,
            );
            Self::AddToDictionaryIf(
                this,
                CodeStubAssembler::IsSetWord32_BitField_bool_1_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(flags),
                ),
                context,
                TNode_Object::new_JSObject(js_desc),
                properties,
                Handle_Name::new_InternalizedString(FactoryBase_Factory::enumerable_string(
                    factory as *mut FactoryBase_Factory,
                )),
                TNode_Object::new_Boolean(CodeStubAssembler::SelectBooleanConstant(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::IsSetWord32_BitField_bool_0_1(
                        this as *mut CodeStubAssembler,
                        TNode_Word32T::new_Int32T(flags),
                    ),
                )),
                &raw mut bailout,
            );
            Self::AddToDictionaryIf(
                this,
                CodeStubAssembler::IsSetWord32_BitField_bool_3_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(flags),
                ),
                context,
                TNode_Object::new_JSObject(js_desc),
                properties,
                Handle_Name::new_InternalizedString(FactoryBase_Factory::configurable_string(
                    factory as *mut FactoryBase_Factory,
                )),
                TNode_Object::new_Boolean(CodeStubAssembler::SelectBooleanConstant(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::IsSetWord32_BitField_bool_2_1(
                        this as *mut CodeStubAssembler,
                        TNode_Word32T::new_Int32T(flags),
                    ),
                )),
                &raw mut bailout,
            );
            TypedCodeAssemblerVariable_JSObject::op_assign(&raw mut js_descriptor, js_desc);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_desc);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut bailout);
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_desc);
        TypedCodeAssemblerVariable_JSObject::value(&raw const js_descriptor)
    }

    pub unsafe fn FromPropertyDescriptor(
        this: *mut Self,
        context: TNode_Context,
        desc: TNode_Object,
    ) -> TNode_Union_Undefined_JSObject {
        if CodeAssembler::IsUndefinedConstant(&raw mut (*this).base.base_CodeAssembler, desc) {
            return TNode_Union_Undefined_JSObject::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            ));
        }
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut result = rt::room!(TypedCodeAssemblerVariable_Union_Undefined_JSObject);
        TypedCodeAssemblerVariable_Union_Undefined_JSObject::ctor(
            &raw mut result,
            TNode_Union_Undefined_JSObject::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            )),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _result = rt::guard(&raw mut result);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                desc,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_59dbf.p() }),
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        let property_descriptor =
            CodeAssembler_CheckedNode_Object_1::to_TNode_PropertyDescriptorObject_PropertyDescriptorObject(
                &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, desc, rt::EMPTY.as_ptr()),
            );
        TypedCodeAssemblerVariable_Union_Undefined_JSObject::op_assign(
            &raw mut result,
            TNode_Union_Undefined_JSObject::new_JSObject(Self::FromPropertyDescriptor_TNode_PropertyDescriptorObject(
                this,
                context,
                property_descriptor,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        TypedCodeAssemblerVariable_Union_Undefined_JSObject::value(&raw const result)
    }

    pub unsafe fn FromPropertyDetails(
        this: *mut Self,
        context: TNode_Context,
        raw_value: TNode_Object,
        details: TNode_Word32T,
        if_bailout: *mut CodeAssemblerLabel,
    ) -> TNode_JSObject {
        let mut js_descriptor = rt::room!(TypedCodeAssemblerVariable_JSObject);
        TypedCodeAssemblerVariable_JSObject::ctor(&raw mut js_descriptor, &raw mut (*this).base.base_CodeAssembler);
        let _js_descriptor = rt::guard(&raw mut js_descriptor);
        let mut if_accessor_desc = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_accessor_desc,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_accessor_desc = rt::guard(&raw mut if_accessor_desc);
        let mut if_data_desc = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_data_desc,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_data_desc = rt::guard(&raw mut if_data_desc);
        let mut return_desc = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_desc,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_desc = rt::guard(&raw mut return_desc);
        CodeStubAssembler::BranchIfAccessorPair(
            this as *mut CodeStubAssembler,
            raw_value,
            &raw mut if_accessor_desc,
            &raw mut if_data_desc,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_accessor_desc);
        let accessor_pair_value = CodeAssembler_CheckedNode_Object_1::to_TNode_AccessorPair_AccessorPair(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, raw_value, rt::EMPTY.as_ptr()),
        );
        let getter =
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadAccessorPairGetter(this as *mut CodeStubAssembler, accessor_pair_value),
                rt::EMPTY.as_ptr(),
            ));
        let setter =
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadAccessorPairSetter(this as *mut CodeStubAssembler, accessor_pair_value),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable_JSObject::op_assign(
            &raw mut js_descriptor,
            Self::ConstructAccessorDescriptor(
                this,
                context,
                TNode_Object::new_HeapObject(Self::GetAccessorOrUndefined(this, getter, if_bailout)),
                TNode_Object::new_HeapObject(Self::GetAccessorOrUndefined(this, setter, if_bailout)),
                CodeStubAssembler::IsNotSetWord32(
                    this as *mut CodeStubAssembler,
                    details,
                    PropertyDetails::kAttributesDontEnumMask as u32,
                ),
                CodeStubAssembler::IsNotSetWord32(
                    this as *mut CodeStubAssembler,
                    details,
                    PropertyDetails::kAttributesDontDeleteMask as u32,
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_desc);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_data_desc);
        TypedCodeAssemblerVariable_JSObject::op_assign(
            &raw mut js_descriptor,
            Self::ConstructDataDescriptor(
                this,
                context,
                raw_value,
                CodeStubAssembler::IsNotSetWord32(
                    this as *mut CodeStubAssembler,
                    details,
                    PropertyDetails::kAttributesReadOnlyMask as u32,
                ),
                CodeStubAssembler::IsNotSetWord32(
                    this as *mut CodeStubAssembler,
                    details,
                    PropertyDetails::kAttributesDontEnumMask as u32,
                ),
                CodeStubAssembler::IsNotSetWord32(
                    this as *mut CodeStubAssembler,
                    details,
                    PropertyDetails::kAttributesDontDeleteMask as u32,
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_desc);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_desc);
        TypedCodeAssemblerVariable_JSObject::value(&raw const js_descriptor)
    }

    pub unsafe fn GetAccessorOrUndefined(
        this: *mut Self,
        accessor: TNode_HeapObject,
        if_bailout: *mut CodeAssemblerLabel,
    ) -> TNode_HeapObject {
        let mut bind_undefined = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut bind_undefined,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _bind_undefined = rt::guard(&raw mut bind_undefined);
        let mut return_result = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_result,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_result = rt::guard(&raw mut return_result);
        let mut result = rt::room!(TypedCodeAssemblerVariable_HeapObject);
        TypedCodeAssemblerVariable_HeapObject::ctor(&raw mut result, &raw mut (*this).base.base_CodeAssembler);
        let _result = rt::guard(&raw mut result);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(accessor),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4b8e9.p() }),
            )),
            &raw mut bind_undefined,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_HeapObject::op_assign(&raw mut result, accessor);
        let map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, accessor);
        // TODO(ishell): probe template instantiations cache.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsFunctionTemplateInfoMap(
                this as *mut CodeStubAssembler,
                TNode_Object::new_Map(map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_10db3.p() }),
            )),
            if_bailout,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut bind_undefined);
        TypedCodeAssemblerVariable_HeapObject::op_assign(
            &raw mut result,
            TNode_HeapObject::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_result);
        TypedCodeAssemblerVariable_HeapObject::value(&raw const result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ObjectBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectBuiltinsAssembler) { ObjectBuiltinsAssembler::dtor(this) }
}

impl ObjectBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }
}
