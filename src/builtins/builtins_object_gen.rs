// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-object-gen.cc, src/builtins/builtins-object-gen.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_104, function_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::tuple::{TupleFixedArrayBaseTNodeRef, tie};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_27, BitFieldBool0U32, BitFieldBool1U32,
    BitFieldBool20, BitFieldBool21, BitFieldBool24, BitFieldBool27, BitFieldBool2U32, BitFieldBool3U32,
    BitFieldBool4U32, BitFieldBool5U32, BitFieldI32_0_10, BitFieldI32_10_10, BitFieldPropertyAttributes,
    BitFieldPropertyKind,
};
use crate::src::base::flags::Flags;
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins::{Builtins, Generate};
use crate::src::builtins::builtins_array_gen::Call_2;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_110,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_111,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_26,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_55,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_56,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_57,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_58,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1064_VALUE, SOURCE_LOCATION_IMPL_1073_VALUE, SOURCE_LOCATION_IMPL_1139_VALUE,
    SOURCE_LOCATION_IMPL_1155_VALUE, SOURCE_LOCATION_IMPL_115_VALUE, SOURCE_LOCATION_IMPL_116_VALUE,
    SOURCE_LOCATION_IMPL_1185_VALUE, SOURCE_LOCATION_IMPL_1199_VALUE, SOURCE_LOCATION_IMPL_1225_VALUE,
    SOURCE_LOCATION_IMPL_1235_VALUE, SOURCE_LOCATION_IMPL_1236_VALUE, SOURCE_LOCATION_IMPL_1250_VALUE,
    SOURCE_LOCATION_IMPL_1265_VALUE, SOURCE_LOCATION_IMPL_1281_VALUE, SOURCE_LOCATION_IMPL_1295_VALUE,
    SOURCE_LOCATION_IMPL_1296_VALUE, SOURCE_LOCATION_IMPL_1301_VALUE, SOURCE_LOCATION_IMPL_1322_VALUE,
    SOURCE_LOCATION_IMPL_1334_VALUE, SOURCE_LOCATION_IMPL_1381_VALUE, SOURCE_LOCATION_IMPL_1387_VALUE,
    SOURCE_LOCATION_IMPL_1401_VALUE, SOURCE_LOCATION_IMPL_1424_VALUE, SOURCE_LOCATION_IMPL_1454_VALUE,
    SOURCE_LOCATION_IMPL_1462_VALUE, SOURCE_LOCATION_IMPL_1465_VALUE, SOURCE_LOCATION_IMPL_1478_VALUE,
    SOURCE_LOCATION_IMPL_1507_VALUE, SOURCE_LOCATION_IMPL_1538_VALUE, SOURCE_LOCATION_IMPL_153_VALUE,
    SOURCE_LOCATION_IMPL_1546_VALUE, SOURCE_LOCATION_IMPL_1549_VALUE, SOURCE_LOCATION_IMPL_1564_VALUE,
    SOURCE_LOCATION_IMPL_1614_VALUE, SOURCE_LOCATION_IMPL_1617_VALUE, SOURCE_LOCATION_IMPL_1627_VALUE,
    SOURCE_LOCATION_IMPL_1628_VALUE, SOURCE_LOCATION_IMPL_1665_VALUE, SOURCE_LOCATION_IMPL_1670_VALUE,
    SOURCE_LOCATION_IMPL_1710_VALUE, SOURCE_LOCATION_IMPL_1747_VALUE, SOURCE_LOCATION_IMPL_177_VALUE,
    SOURCE_LOCATION_IMPL_1812_VALUE, SOURCE_LOCATION_IMPL_1845_VALUE, SOURCE_LOCATION_IMPL_1863_VALUE,
    SOURCE_LOCATION_IMPL_1940_VALUE, SOURCE_LOCATION_IMPL_1944_VALUE, SOURCE_LOCATION_IMPL_1958_VALUE,
    SOURCE_LOCATION_IMPL_195_VALUE, SOURCE_LOCATION_IMPL_1971_VALUE, SOURCE_LOCATION_IMPL_1977_VALUE,
    SOURCE_LOCATION_IMPL_2002_VALUE, SOURCE_LOCATION_IMPL_209_VALUE, SOURCE_LOCATION_IMPL_21_VALUE,
    SOURCE_LOCATION_IMPL_274_VALUE, SOURCE_LOCATION_IMPL_343_VALUE, SOURCE_LOCATION_IMPL_351_VALUE,
    SOURCE_LOCATION_IMPL_359_VALUE, SOURCE_LOCATION_IMPL_4_VALUE, SOURCE_LOCATION_IMPL_56_VALUE,
    SOURCE_LOCATION_IMPL_574_VALUE, SOURCE_LOCATION_IMPL_636_VALUE, SOURCE_LOCATION_IMPL_641_VALUE,
    SOURCE_LOCATION_IMPL_68_VALUE, SOURCE_LOCATION_IMPL_697_VALUE, SOURCE_LOCATION_IMPL_72_VALUE,
    SOURCE_LOCATION_IMPL_735_VALUE, SOURCE_LOCATION_IMPL_740_VALUE, SOURCE_LOCATION_IMPL_743_VALUE,
    SOURCE_LOCATION_IMPL_74_VALUE, SOURCE_LOCATION_IMPL_757_VALUE, SOURCE_LOCATION_IMPL_759_VALUE,
    SOURCE_LOCATION_IMPL_771_VALUE, SOURCE_LOCATION_IMPL_782_VALUE, SOURCE_LOCATION_IMPL_796_VALUE,
    SOURCE_LOCATION_IMPL_808_VALUE, SOURCE_LOCATION_IMPL_833_VALUE, SOURCE_LOCATION_IMPL_84_VALUE,
    SOURCE_LOCATION_IMPL_850_VALUE, SOURCE_LOCATION_IMPL_907_VALUE, SOURCE_LOCATION_IMPL_922_VALUE,
    SOURCE_LOCATION_IMPL_947_VALUE, SOURCE_LOCATION_IMPL_973_VALUE, SOURCE_LOCATION_IMPL_975_VALUE,
    SOURCE_LOCATION_IMPL_987_VALUE, SOURCE_LOCATION_IMPL_988_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE, PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_JS_ANY_NOT_SMI,
    PHI_MACHINE_REPRESENTATION_OF_JS_OBJECT, PHI_MACHINE_REPRESENTATION_OF_MAP, PHI_MACHINE_REPRESENTATION_OF_NAME,
    PHI_MACHINE_REPRESENTATION_OF_SMI, PHI_MACHINE_REPRESENTATION_OF_UNDEFINED,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubArguments, CodeStubAssembler, ExpectedReceiverMode, GetOwnPropertyMode,
    HasPropertyLookupMode, SameValueMode, SlackTrackingMode,
};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2};
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_28, ArrayIncludesHoleyDoublesDescriptorParameterIndices_29,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_39, ArrayIncludesHoleyDoublesDescriptorParameterIndices_45,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_61, CompareBaselineDescriptorParameterIndices,
    CompareDescriptorParameterIndices, CompareWithFeedbackDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3,
    MachineRepresentationOf, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_STRING, TNode, TNodeFeedbackVector, TNodeFixedArrayPropertyArray,
    TNodeUndefinedJSObject, Uint32T, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{BranchHint, GotoHint, SYSTEM_POINTER_SIZE_LOG2};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType,
    CodeAssemblerState, CodeAssemblerVariable, MessageWithSourceLocation, Parameter, TypedCodeAssemblerVariable,
    TypedCodeAssemblerVariableJSObject, cast_2, cast_4,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::NameDictionary;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncGeneratorObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::js_objects::{
    JSAccessorPropertyDescriptor, JSDataPropertyDescriptor, JSIteratorResult, JSObject, JSReceiver,
};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::property_details::{DONT_ENUM, INVALID_ENUM_CACHE_SENTINEL, PropertyDetails, PropertyKind};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::transitions::{SideStepTransition, SideStepTransitionKind, TransitionArray};
use crate::src::objects::type_hints::StringAddFlags;
use crate::src::objects::union::{
    Union, UnionBigInt_2, UnionHeapNumberBigInt, UnionHeapObject, UnionMapTheHole, UnionObject,
    UnionPropertyArrayFixedArrayBase,
};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;

// -----------------------------------------------------------------------------
// ES6 section 19.1 Object Objects

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl ObjectBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for ObjectBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectBuiltinsAssembler) { ObjectBuiltinsAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectEntriesValuesBuiltinsAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl ObjectEntriesValuesBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CollectType {
    Entries,
    Values,
}

impl ObjectEntriesValuesBuiltinsAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn load_property_kind(this: *mut Self, details: TNode<Uint32T>) -> TNode<Uint32T> {
        CodeStubAssembler::decode_word32::<{ BIT_FIELD_SHIFT_0 }, { BitFieldPropertyKind::MASK_PROPERTY_KIND }>(
            &raw mut (*this).base.base,
            TNode::<Word32T>::from_t_node_uint32_t(details),
        )
    }
}

impl ObjectBuiltinsAssembler {
    pub unsafe fn return_to_string_format(this: *mut Self, context: TNode<Context>, string: TNode<String>) {
        let lhs = CodeAssembler::string_constant(&raw mut (*this).base.base_code_assembler, c"[object ".as_ptr());
        let rhs = CodeAssembler::string_constant(&raw mut (*this).base.base_code_assembler, c"]".as_ptr());
        let builtin = Builtins::StringAdd(StringAddFlags::STRING_ADD_CHECK_NONE);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_builtin::<Object, String, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin,
                TNode::<Object>::from_t_node_context(context),
                CodeAssembler::call_builtin::<String, String, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin,
                    TNode::<Object>::from_t_node_context(context),
                    lhs,
                    string,
                ),
                rhs,
            ),
        );
    }

    pub unsafe fn construct_accessor_descriptor(
        this: *mut Self,
        context: TNode<Context>,
        getter: TNode<Object>,
        setter: TNode<Object>,
        enumerable: TNode<BoolT>,
        configurable: TNode<BoolT>,
    ) -> TNode<JSObject> {
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let map = <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(native_context),
                ContextField::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let js_desc = CodeStubAssembler::allocate_js_object_from_map(
            this as *mut CodeStubAssembler,
            map,
            optional::<TNode<HeapObject>>::from_nullopt_t(NULLOPT),
            optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(js_desc),
            JSAccessorPropertyDescriptor::GET_OFFSET as i32,
            getter,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(js_desc),
            JSAccessorPropertyDescriptor::SET_OFFSET as i32,
            setter,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Boolean,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(js_desc),
            JSAccessorPropertyDescriptor::ENUMERABLE_OFFSET as i32,
            CodeStubAssembler::select_boolean_constant(this as *mut CodeStubAssembler, enumerable),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Boolean,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(js_desc),
            JSAccessorPropertyDescriptor::CONFIGURABLE_OFFSET as i32,
            CodeStubAssembler::select_boolean_constant(this as *mut CodeStubAssembler, configurable),
        );
        js_desc
    }

    pub unsafe fn construct_data_descriptor(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        writable: TNode<BoolT>,
        enumerable: TNode<BoolT>,
        configurable: TNode<BoolT>,
    ) -> TNode<JSObject> {
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let map = <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(native_context),
                ContextField::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let js_desc = CodeStubAssembler::allocate_js_object_from_map(
            this as *mut CodeStubAssembler,
            map,
            optional::<TNode<HeapObject>>::from_nullopt_t(NULLOPT),
            optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(js_desc),
            JSDataPropertyDescriptor::VALUE_OFFSET as i32,
            value,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Boolean,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(js_desc),
            JSDataPropertyDescriptor::WRITABLE_OFFSET as i32,
            CodeStubAssembler::select_boolean_constant(this as *mut CodeStubAssembler, writable),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Boolean,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(js_desc),
            JSDataPropertyDescriptor::ENUMERABLE_OFFSET as i32,
            CodeStubAssembler::select_boolean_constant(this as *mut CodeStubAssembler, enumerable),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Boolean,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(js_desc),
            JSDataPropertyDescriptor::CONFIGURABLE_OFFSET as i32,
            CodeStubAssembler::select_boolean_constant(this as *mut CodeStubAssembler, configurable),
        );
        js_desc
    }
}

impl ObjectEntriesValuesBuiltinsAssembler {
    pub unsafe fn is_property_enumerable(this: *mut Self, details: TNode<Uint32T>) -> TNode<BoolT> {
        let attributes = CodeStubAssembler::decode_word32::<
            { BIT_FIELD_SHIFT_2 },
            { BitFieldPropertyAttributes::MASK_PROPERTY_ATTRIBUTES },
        >(&raw mut (*this).base.base, TNode::<Word32T>::from_t_node_uint32_t(details));
        CodeStubAssembler::is_not_set_word32(
            &raw mut (*this).base.base,
            TNode::<Word32T>::from_t_node_uint32_t(attributes),
            DONT_ENUM,
        )
    }

    pub unsafe fn is_property_kind_accessor(this: *mut Self, kind: TNode<Uint32T>) -> TNode<BoolT> {
        CodeAssembler::word32_equal_word32_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint32_t(kind),
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base.base_code_assembler,
                PropertyKind::Accessor as i32,
            )),
        )
    }

    pub unsafe fn is_property_kind_data(this: *mut Self, kind: TNode<Uint32T>) -> TNode<BoolT> {
        CodeAssembler::word32_equal_word32_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint32_t(kind),
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base.base_code_assembler,
                PropertyKind::Data as i32,
            )),
        )
    }

    pub unsafe fn get_own_values_or_entries(
        this: *mut Self,
        context: TNode<Context>,
        maybe_object: TNode<Object>,
        collect_type: CollectType,
    ) {
        let receiver = CodeStubAssembler::to_object_inline(&raw mut (*this).base.base, context, maybe_object);
        rt::object!(
            if_call_runtime_with_fast_path = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_no_properties = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_receiver(receiver),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_object_map(&raw mut (*this).base.base, map)),
            if_call_runtime,
            GotoHint::None,
        );
        CodeStubAssembler::goto_if_map_has_slow_properties(&raw mut (*this).base.base, map, if_call_runtime);
        let object =
            <CodeAssemblerCheckedNode<JSReceiver, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                JSReceiver,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        let elements = CodeStubAssembler::load_elements(&raw mut (*this).base.base, object);
        // If the object has elements, we treat it as slow case.
        // So, we go to runtime call.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_fixed_array(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_fixed_array_base(elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1250_VALUE.p() }),
            )),
            if_call_runtime_with_fast_path,
            GotoHint::None,
        );
        let result = Self::fast_get_own_values_or_entries(
            this,
            context,
            object,
            if_call_runtime_with_fast_path,
            if_no_properties,
            collect_type,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array(result),
        );
        bind_2!(this, if_no_properties);
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            native_context,
        );
        let empty_array = CodeStubAssembler::allocate_js_array_int_ptr_t(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            array_map,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array(empty_array),
        );
        bind_2!(this, if_call_runtime_with_fast_path);
        // In slow case, we simply call runtime.
        if matches!(collect_type, CollectType::Entries) {
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_object_function_id::<JSObject, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectEntries,
                    TNode::<Object>::from_t_node_context(context),
                    object,
                ),
            );
        } else {
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_object_function_id::<JSObject, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectValues,
                    TNode::<Object>::from_t_node_context(context),
                    object,
                ),
            );
        }
        bind_2!(this, if_call_runtime);
        // In slow case, we simply call runtime.
        if matches!(collect_type, CollectType::Entries) {
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_object_function_id::<JSReceiver, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectEntriesSkipFastPath,
                    TNode::<Object>::from_t_node_context(context),
                    receiver,
                ),
            );
        } else {
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_object_function_id::<JSReceiver, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectValuesSkipFastPath,
                    TNode::<Object>::from_t_node_context(context),
                    receiver,
                ),
            );
        }
    }

    pub unsafe fn fast_get_own_values_or_entries(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<JSObject>,
        if_call_runtime_with_fast_path: *mut CodeAssemblerLabel,
        if_no_properties: *mut CodeAssemblerLabel,
        collect_type: CollectType,
    ) -> TNode<JSArray> {
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            native_context,
        );
        let map =
            CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::<HeapObject>::from_t_node_js_object(object));
        let bit_field3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, map);
        rt::object!(
            if_has_enum_cache = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_not_has_enum_cache = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            collect_entries = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let object_enum_length = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word_from_word32::<
                i32,
                0,
                10,
                u32,
                { BIT_FIELD_SHIFT_0 },
                { BitFieldI32_0_10::MASK_I32 },
            >(
                &raw mut (*this).base.base,
                TNode::<Word32T>::from_t_node_uint32_t(bit_field3),
            )),
        );
        let has_enum_cache = CodeAssembler::word_not_equal(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<WordT>::from_t_node_int_ptr_t(object_enum_length),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base.base_code_assembler,
                INVALID_ENUM_CACHE_SENTINEL as isize,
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
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(has_enum_cache),
            if_has_enum_cache,
            if_call_runtime_with_fast_path,
            BranchHint::None,
        );
        bind_2!(this, if_has_enum_cache);
        {
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(object_enum_length),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        0,
                    )),
                )),
                if_no_properties,
                GotoHint::None,
            );
            let values_or_entries = <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(
                &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::allocate_fixed_array_int_ptr_t(
                        &raw mut (*this).base.base,
                        ElementsKind::PACKED_ELEMENTS,
                        object_enum_length,
                        <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                        optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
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
            CodeStubAssembler::fill_fixed_array_with_value(
                &raw mut (*this).base.base,
                ElementsKind::PACKED_ELEMENTS,
                values_or_entries,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                object_enum_length,
                RootIndex::TheHoleValue,
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_result_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                    &raw mut (*this).base.base.base_code_assembler
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_descriptor_number = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                    &raw mut (*this).base.base.base_code_assembler
                )
            );
            // Let desc be ? O.[[GetOwnProperty]](key).
            let descriptors = CodeStubAssembler::load_map_descriptors(&raw mut (*this).base.base, map);
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_vars(
                    &raw mut (*this).base.base.base_code_assembler,
                    initializer_list::<*mut CodeAssemblerVariable> {
                        __begin: &[
                            var_descriptor_number as *mut CodeAssemblerVariable,
                            var_result_index as *mut CodeAssemblerVariable
                        ] as *const [*mut CodeAssemblerVariable; 2]
                            as *const *mut CodeAssemblerVariable,
                        __size: 2
                    },
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                after_loop = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                next_descriptor = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(
                        var_descriptor_number,
                    )),
                    TNode::<WordT>::from_t_node_int_ptr_t(object_enum_length),
                )),
                after_loop,
                loop_,
                BranchHint::None,
            );
            // We dont use build_fast_loop.
            // Instead, we use hand-written loop
            // because of we need to use 'continue' functionality.
            bind_2!(this, loop_);
            {
                // Currently, we will not invoke getters,
                // so, map will not be changed.
                let descriptor_entry = TypedCodeAssemblerVariable::<IntPtrT>::value(var_descriptor_number);
                let next_key = CodeStubAssembler::load_key_by_descriptor_entry(
                    &raw mut (*this).base.base,
                    descriptors,
                    descriptor_entry,
                );
                // Skip Symbols.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsSymbol(
                        &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                        TNode::<HeapObject>::from_t_node_name(next_key),
                    )),
                    next_descriptor,
                    GotoHint::None,
                );
                let details = CodeStubAssembler::load_details_by_descriptor_entry(
                    &raw mut (*this).base.base,
                    descriptors,
                    descriptor_entry,
                );
                let kind = Self::load_property_kind(this, details);
                // If property is accessor, we escape fast path and call runtime.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(Self::is_property_kind_accessor(this, kind)),
                    if_call_runtime_with_fast_path,
                    GotoHint::None,
                );
                // If desc is not undefined and desc.[[Enumerable]] is true, then skip to
                // the next descriptor.
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(Self::is_property_enumerable(this, details)),
                    next_descriptor,
                    GotoHint::None,
                );
                rt::object!(
                    TypedCodeAssemblerVariable<Object>,
                    var_property_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                        { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                    >(
                        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                            &raw mut (*this).base.base
                        )),
                        &raw mut (*this).base.base.base_code_assembler
                    )
                );
                let descriptor_name_index =
                    CodeStubAssembler::to_key_index::<DescriptorArray, { DescriptorArray::ENTRY_SIZE }>(
                        &raw mut (*this).base.base,
                        CodeAssembler::unsigned(
                            &raw mut (*this).base.base.base_code_assembler,
                            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                                &raw mut (*this).base.base,
                                TypedCodeAssemblerVariable::<IntPtrT>::value(var_descriptor_number),
                            )),
                        ),
                    );
                // Let value be ? Get(O, key).
                CodeStubAssembler::load_property_from_fast_object_t_node(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_js_object(object),
                    map,
                    descriptors,
                    descriptor_name_index,
                    details,
                    var_property_value,
                );
                // If kind is "value", append value to properties.
                let mut value = TypedCodeAssemblerVariable::<Object>::value(var_property_value);
                if matches!(collect_type, CollectType::Entries) {
                    // Let entry be create_array_from_list(« key, value »).
                    let mut array = TNode::<JSArray>::new();
                    let mut elements = TNode::<FixedArrayBase>::new();
                    let mut t = CodeStubAssembler::allocate_uninitialized_js_array_with_elements(
                        &raw mut (*this).base.base,
                        ElementsKind::PACKED_ELEMENTS,
                        array_map,
                        CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 2),
                        optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
                        CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 2),
                        <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                        JSArray::HEADER_SIZE,
                    );
                    TupleFixedArrayBaseTNodeRef::assign_pair(
                        &mut tie::<*mut TNode<JSArray>, *mut TNode<FixedArrayBase>>(&raw mut array, &raw mut elements),
                        &raw mut t,
                    );
                    CodeStubAssembler::store_fixed_array_element_object(
                        &raw mut (*this).base.base,
                        <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(
                            &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                                &raw mut (*this).base.base.base_code_assembler,
                                elements,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        0,
                        TNode::<Object>::from_t_node_name(next_key),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                        CheckBounds::Always,
                    );
                    CodeStubAssembler::store_fixed_array_element_object(
                        &raw mut (*this).base.base,
                        <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(
                            &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                                &raw mut (*this).base.base.base_code_assembler,
                                elements,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        1,
                        value,
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                        CheckBounds::Always,
                    );
                    value = TNode::<Object>::from_t_node_js_array(array);
                }
                CodeStubAssembler::store_fixed_array_element_t_node_object::<IntPtrT>(
                    &raw mut (*this).base.base,
                    values_or_entries,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_result_index),
                    value,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    0,
                    CheckBounds::Always,
                );
                CodeStubAssembler::increment::<IntPtrT>(&raw mut (*this).base.base, var_result_index, 1);
                CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, next_descriptor);
                bind_2!(this, next_descriptor);
                CodeStubAssembler::increment::<IntPtrT>(&raw mut (*this).base.base, var_descriptor_number, 1);
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                        &raw mut (*this).base.base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(
                            var_result_index,
                        )),
                        TNode::<WordT>::from_t_node_int_ptr_t(object_enum_length),
                    )),
                    after_loop,
                    loop_,
                    BranchHint::None,
                );
            }
            bind_2!(this, after_loop);
            Self::finalize_values_or_entries_js_array(
                this,
                context,
                values_or_entries,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_result_index),
                array_map,
                if_no_properties,
            )
        }
    }

    pub unsafe fn finalize_values_or_entries_js_array(
        this: *mut Self,
        context: TNode<Context>,
        result: TNode<FixedArray>,
        size: TNode<IntPtrT>,
        array_map: TNode<Map>,
        if_empty: *mut CodeAssemblerLabel,
    ) -> TNode<JSArray> {
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(size),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    0,
                )),
            )),
            if_empty,
            GotoHint::None,
        );
        let array = CodeStubAssembler::allocate_js_array_map(
            &raw mut (*this).base.base,
            array_map,
            TNode::<FixedArrayBase>::from_t_node_fixed_array(result),
            CodeStubAssembler::smi_tag(&raw mut (*this).base.base, size),
            optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
            JSArray::HEADER_SIZE,
        );
        array
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
    pub unsafe fn ObjectPrototypeHasOwnProperty(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
        rt::object!(assembler = ObjectPrototypeHasOwnPropertyAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ObjectPrototypeHasOwnProperty".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            330,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ObjectPrototypeHasOwnProperty);
        ObjectPrototypeHasOwnPropertyAssembler::generate_object_prototype_has_own_property_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPrototypeHasOwnPropertyAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl ObjectPrototypeHasOwnPropertyAssembler {
    pub unsafe fn generate_object_prototype_has_own_property_impl(this: *mut Self) {
        let object = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1710_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_973_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1424_VALUE.p() }),
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_true = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_false = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            to_primitive = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Smi receivers do not have own properties, just perform to_primitive on the
        // key.
        rt::object!(
            if_objectisnotsmi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(object),
            )),
            to_primitive,
            if_objectisnotsmi,
            BranchHint::None,
        );
        bind_2!(this, if_objectisnotsmi);
        let heap_object = cast_4!(this, object);
        let map = CodeStubAssembler::load_map(&raw mut (*this).base.base, heap_object);
        let instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, map);
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base.base_code_assembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Name>,
                var_unique = TypedCodeAssemblerVariable::<Name>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_NAME as u8 },
                >(&raw mut (*this).base.base.base_code_assembler)
            );
            rt::object!(
                if_index = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base.base_code_assembler,
                    var_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_unique_name = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_notunique_name = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeStubAssembler::try_to_name(
                &raw mut (*this).base.base,
                key,
                if_index,
                var_index,
                if_unique_name,
                var_unique,
                call_runtime,
                if_notunique_name,
            );
            bind_2!(this, if_unique_name);
            CodeStubAssembler::try_has_own_property(
                &raw mut (*this).base.base,
                heap_object,
                map,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                TypedCodeAssemblerVariable::<Name>::value(var_unique),
                return_true,
                return_false,
                call_runtime,
            );
            bind_2!(this, if_index);
            CodeStubAssembler::try_lookup_element(
                &raw mut (*this).base.base,
                heap_object,
                map,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
                return_true,
                return_false,
                return_false,
                call_runtime,
            );
            bind_2!(this, if_notunique_name);
            {
                rt::object!(
                    not_in_string_table = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeStubAssembler::try_internalize_string(
                    &raw mut (*this).base.base,
                    <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base.base_code_assembler,
                            key,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    if_index,
                    var_index,
                    if_unique_name,
                    var_unique,
                    not_in_string_table,
                    call_runtime,
                );
                bind_2!(this, not_in_string_table);
                // If the string was not found in the string table, then no regular
                // object can have a property with that name, so return |false|.
                // "Special API objects" with interceptors must take the slow path.
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_special_receiver_instance_type(
                        &raw mut (*this).base.base,
                        TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                    )),
                    call_runtime,
                    return_false,
                    BranchHint::None,
                );
            }
        }
        bind_2!(this, to_primitive);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsNumber(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                key,
            )),
            return_false,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_name(&raw mut (*this).base.base, cast_4!(this, key))),
            return_false,
            call_runtime,
            BranchHint::None,
        );
        bind_2!(this, return_true);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(&raw mut (*this).base.base)),
        );
        bind_2!(this, return_false);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(&raw mut (*this).base.base)),
        );
        bind_2!(this, call_runtime);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_runtime_function_id_3::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::ObjectHasOwnProperty,
                TNode::<Object>::from_t_node_context(context),
                object,
                key,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ObjectPrototypeHasOwnPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectPrototypeHasOwnPropertyAssembler) {
        ObjectPrototypeHasOwnPropertyAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.assign
    pub unsafe fn ObjectAssign(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-object.assign
        rt::object!(assembler = ObjectAssignAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ObjectAssign".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            400,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ObjectAssign);
        ObjectAssignAssembler::generate_object_assign_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAssignAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl ObjectAssignAssembler {
    pub unsafe fn generate_object_assign_impl(this: *mut Self) {
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109::JSActualArgumentsCount,
            )),
        );
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base, argc));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_782_VALUE.p() }),
        );
        let target = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, 0));
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            slow_path_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 1),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        // 1. Let to be ? ToObject(target).
        let mut to = CodeStubAssembler::to_object_inline(&raw mut (*this).base.base, context, target);
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // 2. If only one argument was passed, return to.
        let args_length = CodeStubArguments::get_length_without_receiver(args);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than_or_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(args_length),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    1,
                )),
            )),
            done,
            GotoHint::None,
        );
        // First let's try a fastpath specifically for when the target objects is an
        // empty object literal.
        // TODO(olivf): For the cases where we could detect that the object literal
        // does not escape in the parser already, we should have a variant of this
        // builtin where the target is not yet allocated at all.
        rt::object!(
            done_fast_path = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            slow_path = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::goto_if_force_slow_path(&raw mut (*this).base.base, slow_path);
        {
            rt::object!(
                fall_through_slow_path = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // First, evaluate the first source object.
            let source =
                TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, 1));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null_or_undefined(
                    &raw mut (*this).base.base,
                    source,
                )),
                done_fast_path,
                GotoHint::None,
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_result_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                    &raw mut (*this).base.base.base_code_assembler
                )
            );
            let from = CodeStubAssembler::to_object_inline(&raw mut (*this).base.base, context, source);
            let from_map = CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_receiver(from),
            );
            // For the fast case we want the source to be a JSObject.
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_object_map(
                    &raw mut (*this).base.base,
                    from_map,
                )),
                slow_path,
                GotoHint::None,
            );
            let to_map = CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_receiver(to),
            );
            // Chances that the fast cloning is possible is very low in case source
            // and target maps belong to different native contexts (the only case
            // it'd work is if the |from| object doesn't have enumerable properties)
            // or if one of them is a remote JS object.
            // TODO(olivf): Re-Evaluate this once we have a representation for "no
            // enumerable properties" state in an Object.assign sidestep transition.
            let to_meta_map =
                CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::<HeapObject>::from_t_node_map(to_map));
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_map(CodeStubAssembler::load_map(
                        &raw mut (*this).base.base,
                        TNode::<HeapObject>::from_t_node_map(from_map),
                    )),
                    TNode::<UnionObject>::from_t_node_map(to_meta_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1845_VALUE.p() }),
                )),
                slow_path,
                GotoHint::None,
            );
            // For the fast case we want the target to be a fresh empty object
            // literal from current context.
            // TODO(olivf): consider extending the fast path to a case when source
            // and target objects are from the same context but not necessarily from
            // current one.
            let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
            let empty_object_literal_map =
                CodeStubAssembler::load_object_function_initial_map(&raw mut (*this).base.base, native_context);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_map(to_map),
                    TNode::<UnionObject>::from_t_node_map(empty_object_literal_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_907_VALUE.p() }),
                )),
                slow_path,
                GotoHint::None,
            );
            // Double-check that the meta map is not contextless.
            // Chances are very slim that cloning is possible if we have different
            // instance sizes.
            // TODO(olivf): Re-Evaluate this once we have a faster target map lookup
            // that does not need to go through the runtime.
            let from_inst_size =
                CodeStubAssembler::load_map_instance_size_in_words(&raw mut (*this).base.base, from_map);
            let to_inst_size = CodeStubAssembler::load_map_instance_size_in_words(&raw mut (*this).base.base, to_map);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(from_inst_size),
                    TNode::<WordT>::from_t_node_int_ptr_t(to_inst_size),
                )),
                slow_path,
                GotoHint::None,
            );
            // Both source and target should be in fastmode, not a prototype and not
            // deprecated.
            let field3_exclusion_mask =
                BitFieldBool21::MASK_BOOL | BitFieldBool24::MASK_BOOL | BitFieldBool20::MASK_BOOL;
            // Ensure the target is empty and extensible and has none of the exclusion
            // bits set.
            let target_field3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, to_map);
            let field3_descriptors_and_extensible_mask = CodeAssembler::uint32_constant(
                &raw mut (*this).base.base.base_code_assembler,
                BitFieldI32_10_10::MASK_I32
                    | BitFieldBool27::MASK_BOOL
                    | (BitFieldBool21::MASK_BOOL | BitFieldBool24::MASK_BOOL | BitFieldBool20::MASK_BOOL),
            );
            // If the masked field3 equals the extensible bit, then the number of
            // descriptors was 0 -- which is what we need here.
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        BitFieldBool27::encode_bool::<{ BIT_FIELD_SHIFT_27 }>(true),
                    )),
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::word32_and_uint32_t(
                        &raw mut (*this).base.base.base_code_assembler,
                        target_field3,
                        field3_descriptors_and_extensible_mask,
                    )),
                )),
                slow_path,
                GotoHint::None,
            );
            // Check that the source is in fastmode, not a prototype and not deprecated.
            let source_field3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, from_map);
            let field3_exclusion_mask_const =
                CodeAssembler::uint32_constant(&raw mut (*this).base.base.base_code_assembler, field3_exclusion_mask);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        0,
                    )),
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::word32_and_uint32_t(
                        &raw mut (*this).base.base.base_code_assembler,
                        source_field3,
                        field3_exclusion_mask_const,
                    )),
                )),
                slow_path,
                GotoHint::None,
            );
            // TODO(olivf): We could support the case when the `to` has elements, but
            // the source doesn't. But there is a danger of then caching an invalid
            // transition when the converse happens later.
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_fixed_array_base(CodeStubAssembler::load_elements(
                        &raw mut (*this).base.base,
                        <CodeAssemblerCheckedNode<JSReceiver, true>>::to_js_object_t_node(
                            &mut CodeAssembler::cast_t_node::<JSReceiver>(
                                &raw mut (*this).base.base.base_code_assembler,
                                to,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                    TNode::<UnionObject>::from_t_node_fixed_array_read_only(
                        CodeStubAssembler::empty_fixed_array_constant(&raw mut (*this).base.base),
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_796_VALUE.p() }),
                )),
                slow_path,
                GotoHint::None,
            );
            // Ensure the properties field is not used to store a hash.
            let properties = TNode::<Object>::from_t_node_fixed_array_base_union(
                TorqueGeneratedExportedMacrosAssembler::LoadJSReceiverPropertiesOrHash(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    to,
                ),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_object(properties),
                )),
                slow_path,
                GotoHint::None,
            );
            rt::object!(
                continue_fast_path = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                runtime_map_lookup = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            // Check if our particular source->target combination is fast clonable.
            // E.g., this ensures that we only have fast properties and in general that
            // the binary layout is compatible for `fast_clone_js_object`.
            // If such a clone map exists then it can be found in the transition array
            // with object_assign_clone_transition_symbol as a key. If this transition
            // slot is cleared, then the map is not clonable. If the key is missing
            // from the transitions we rely on the runtime function
            // ObjectAssignTryFastcase that does the actual computation.
            rt::object!(
                TypedCodeAssemblerVariable<Map>,
                clone_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                    &raw mut (*this).base.base.base_code_assembler
                )
            );
            // First check if we have a transition array.
            let maybe_transitions = CodeStubAssembler::load_maybe_weak_object_field(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_map(from_map),
                offset_of!(Map, transitions_or_prototype_info) as i32,
            );
            let maybe_transitions2 = CodeStubAssembler::get_heap_object_if_strong(
                &raw mut (*this).base.base,
                maybe_transitions,
                runtime_map_lookup,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_transition_array_map(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                        &raw mut (*this).base.base,
                        maybe_transitions2,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1301_VALUE.p() }),
                )),
                runtime_map_lookup,
                GotoHint::None,
            );
            let transitions = <CodeAssemblerCheckedNode<HeapObject, true>>::to_weak_fixed_array_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base.base_code_assembler,
                    maybe_transitions2,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let side_step_transitions =
                <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                    UnionHeapObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::load_weak_fixed_array_element(
                        &raw mut (*this).base.base,
                        transitions,
                        CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base.base_code_assembler,
                            TransitionArray::SIDE_STEP_TRANSITIONS_INDEX as isize,
                        ),
                        0,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_object(side_step_transitions),
                )),
                runtime_map_lookup,
                GotoHint::None,
            );
            let maybe_target_map = CodeStubAssembler::load_weak_fixed_array_element(
                &raw mut (*this).base.base,
                <CodeAssemblerCheckedNode<Object, true>>::to_weak_fixed_array_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base.base_code_assembler,
                        side_step_transitions,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    SideStepTransition::index_of(SideStepTransitionKind::ObjectAssign) as isize,
                ),
                0,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_maybe_object(maybe_target_map),
                    TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                        &raw mut (*this).base.base.base_code_assembler,
                        SideStepTransition::UNREACHABLE,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_74_VALUE.p() }),
                )),
                slow_path,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_maybe_object(maybe_target_map),
                    TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                        &raw mut (*this).base.base.base_code_assembler,
                        SideStepTransition::EMPTY,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_771_VALUE.p() }),
                )),
                runtime_map_lookup,
                GotoHint::None,
            );
            let target_map =
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                        &raw mut (*this).base.base,
                        maybe_target_map,
                        runtime_map_lookup,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                    &raw mut (*this).base.base,
                    target_map,
                )),
                runtime_map_lookup,
                GotoHint::None,
            );
            let maybe_validity_cell = CodeStubAssembler::load_weak_fixed_array_element(
                &raw mut (*this).base.base,
                <CodeAssemblerCheckedNode<Object, true>>::to_weak_fixed_array_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base.base_code_assembler,
                        side_step_transitions,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    SideStepTransition::index_of(SideStepTransitionKind::ObjectAssignValidityCell) as isize,
                ),
                0,
            );
            let validity_cell =
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_cell_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                        &raw mut (*this).base.base,
                        maybe_validity_cell,
                        runtime_map_lookup,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_heap_object_union_heap_object(
                        TorqueGeneratedExportedMacrosAssembler::LoadCellMaybeValue(
                            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                            validity_cell,
                        ),
                    ),
                    TNode::<UnionObject>::from_t_node_maybe_object(
                        CodeStubAssembler::prototype_chain_invalid_constant(&raw mut (*this).base.base),
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1281_VALUE.p() }),
                )),
                runtime_map_lookup,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<Map>::assign(clone_map, target_map);
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, continue_fast_path);
            bind_2!(this, runtime_map_lookup);
            let maybe_clone_map = cast_4!(
                this,
                CodeAssembler::call_runtime_function_id::<JSReceiver, JSReceiver, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectAssignTryFastcase,
                    TNode::<Object>::from_t_node_context(context),
                    from,
                    to
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_heap_object(maybe_clone_map),
                    TNode::<UnionObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                        &raw mut (*this).base.base,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1295_VALUE.p() }),
                )),
                slow_path,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_heap_object(maybe_clone_map),
                    TNode::<UnionObject>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                        &raw mut (*this).base.base,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1665_VALUE.p() }),
                )),
                done_fast_path,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<Map>::assign(
                clone_map,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    maybe_clone_map,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, continue_fast_path);
            bind_2!(this, continue_fast_path);
            // target_is_new
            CodeStubAssembler::fast_clone_js_object_generate_object_assign_impl_closure(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_receiver(from),
                from_map,
                TypedCodeAssemblerVariable::<Map>::value(clone_map),
                &ObjectAssignAssemblerGenerateObjectAssignImplClosure { this_: this, to: &raw mut to, clone_map },
                false,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done_fast_path);
            bind_2!(this, done_fast_path);
            // If the fast path above succeeded we must skip assigning the first source
            // object in the generic implementation below.
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                slow_path_index,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 2),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(args_length),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        2,
                    )),
                )),
                slow_path,
                done,
                BranchHint::None,
            );
        }
        bind_2!(this, slow_path);
        // 3. Let sources be the List of argument values starting with the
        //    second argument.
        // 4. For each element nextSource of sources, in ascending index order,
        {
            rt::temp!(t, function_104);
            function_104::construct::<ObjectAssignAssemblerGenerateObjectAssignImplClosure_2>(
                t.p(),
                ObjectAssignAssemblerGenerateObjectAssignImplClosure_2 { this_: this, context, to },
            );
            CodeStubArguments::for_each(
                args,
                t.live(),
                TypedCodeAssemblerVariable::<IntPtrT>::value(slow_path_index),
                TNode::<IntPtrT>::new(),
            );
        }
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        // 5. Return to.
        bind_2!(this, done);
        CodeStubArguments::pop_and_return(args, TNode::<UnionHeapNumberBigInt>::from_t_node_js_receiver(to));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAssignAssemblerGenerateObjectAssignImplClosure {
    pub this_: *mut ObjectAssignAssembler,
    pub to: *mut TNode<JSReceiver>,
    pub clone_map: *mut TypedCodeAssemblerVariable<Map>,
}

impl ObjectAssignAssemblerGenerateObjectAssignImplClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        map: TNode<Map>,
        properties: TNodeFixedArrayPropertyArray,
        elements: TNode<FixedArray>,
    ) -> TNode<JSReceiver> {
        CodeStubAssembler::store_map(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::from_t_node_js_receiver(*(*this).to),
            TypedCodeAssemblerVariable::<Map>::value((*this).clone_map),
        );
        TorqueGeneratedExportedMacrosAssembler::StoreJSReceiverPropertiesOrHash(
            &raw mut (*(*this).this_).base.base.base_torque_generated_exported_macros_assembler,
            *(*this).to,
            TNode::<UnionPropertyArrayFixedArrayBase>::from_t_node_fixed_array_union_fixed_array(properties),
        );
        TorqueGeneratedExportedMacrosAssembler::StoreJSObjectElements(
            &raw mut (*(*this).this_).base.base.base_torque_generated_exported_macros_assembler,
            <CodeAssemblerCheckedNode<JSReceiver, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                JSReceiver,
            >(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                *(*this).to,
                rt::EMPTY.as_ptr(),
            )),
            TNode::<FixedArrayBase>::from_t_node_fixed_array(elements),
        );
        *(*this).to
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAssignAssemblerGenerateObjectAssignImplClosure_2 {
    pub this_: *mut ObjectAssignAssembler,
    pub context: TNode<Context>,
    pub to: TNode<JSReceiver>,
}

impl ObjectAssignAssemblerGenerateObjectAssignImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, next_source: TNode<Object>) {
        CodeAssembler::call_builtin::<JSReceiver, Object, Object>(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            builtin::SetDataProperties,
            TNode::<Object>::from_t_node_context((*this).context),
            (*this).to,
            next_source,
        );
    }
}

impl ObjectAssignAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-object.assign
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-object.assign
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-object.assign
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ObjectAssignAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectAssignAssembler) { ObjectAssignAssembler::destroy(this) }
}

impl Call_2<TNode<Object>> for ObjectAssignAssemblerGenerateObjectAssignImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, next_source: TNode<Object>) {
        ObjectAssignAssemblerGenerateObjectAssignImplClosure_2::call(this, next_source)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.keys
    pub unsafe fn ObjectKeys(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-object.keys
        rt::object!(assembler = ObjectKeysAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ObjectKeys".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            629,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ObjectKeys);
        ObjectKeysAssembler::generate_object_keys_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectKeysAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl ObjectKeysAssembler {
    pub unsafe fn generate_object_keys_impl(this: *mut Self) {
        let object = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_57::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1863_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_57::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_84_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_length = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArrayBase>,
            var_elements = TypedCodeAssemblerVariable::<FixedArrayBase>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            if_empty = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_empty_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_fast = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_join = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Check if the {object} has a usable enum cache.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(object),
            )),
            if_slow,
            GotoHint::None,
        );
        let object_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, cast_4!(this, object));
        let object_bit_field3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, object_map);
        let object_enum_length =
            CodeStubAssembler::decode_word_from_word32::<
                i32,
                0,
                10,
                u32,
                { BIT_FIELD_SHIFT_0 },
                { BitFieldI32_0_10::MASK_I32 },
            >(&raw mut (*this).base.base, TNode::<Word32T>::from_t_node_uint32_t(object_bit_field3));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(object_enum_length),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    INVALID_ENUM_CACHE_SENTINEL as isize,
                )),
            )),
            if_slow,
            GotoHint::None,
        );
        // Ensure that the {object} doesn't have any elements.
        let object_elements = CodeStubAssembler::load_elements(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_fixed_array(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_fixed_array_base(object_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_947_VALUE.p() }),
            )),
            if_empty_elements,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_slow_element_dictionary(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_fixed_array_base(object_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1747_VALUE.p() }),
            )),
            if_empty_elements,
            if_slow,
            BranchHint::None,
        );
        // Check whether there are enumerable properties.
        bind_2!(this, if_empty_elements);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(object_enum_length),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    0,
                )),
            )),
            if_empty,
            if_fast,
            BranchHint::None,
        );
        // TODO(solanes): These if_xxx here and below seem to be quite similar for
        // ObjectKeys and for ObjectGetOwnPropertyNames. In particular, if_fast seem
        // to be the exact same.
        bind_2!(this, if_fast);
        // The {object} has a usable enum cache, use that.
        let object_descriptors = CodeStubAssembler::load_map_descriptors(&raw mut (*this).base.base, object_map);
        let object_enum_cache = CodeStubAssembler::load_object_field_enum_cache(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_descriptor_array(object_descriptors),
            offset_of!(DescriptorArray, enum_cache) as i32,
        );
        let object_enum_keys = CodeStubAssembler::load_object_field_fixed_array_base(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_enum_cache(object_enum_cache),
            offset_of!(EnumCache, keys) as i32,
        );
        // Allocate a JSArray and copy the elements from the {object_enum_keys}.
        let mut array = TNode::<JSArray>::new();
        let mut elements = TNode::<FixedArrayBase>::new();
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            native_context,
        );
        let object_enum_length_intptr = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(object_enum_length),
        );
        let array_length = CodeStubAssembler::smi_tag(&raw mut (*this).base.base, object_enum_length_intptr);
        let mut t = CodeStubAssembler::allocate_uninitialized_js_array_with_elements(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            array_map,
            array_length,
            optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
            object_enum_length_intptr,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            JSArray::HEADER_SIZE,
        );
        TupleFixedArrayBaseTNodeRef::assign_pair(
            &mut tie::<*mut TNode<JSArray>, *mut TNode<FixedArrayBase>>(&raw mut array, &raw mut elements),
            &raw mut t,
        );
        CodeStubAssembler::copy_fixed_array_elements(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            object_enum_keys,
            elements,
            object_enum_length_intptr,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array(array),
        );
        bind_2!(this, if_empty);
        // The {object} doesn't have any enumerable keys.
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_length,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
        );
        TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
            var_elements,
            TNode::<FixedArrayBase>::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_join);
        bind_2!(this, if_slow);
        // Let the runtime compute the elements.
        let mut elements =
            <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_object_function_id_2::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectKeys,
                    TNode::<Object>::from_t_node_context(context),
                    object,
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_length,
            CodeStubAssembler::convert_uint32_t_uint32_t_smi(
                &raw mut (*this).base.base,
                CodeStubAssembler::load_object_field_uint32_t(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_fixed_array(elements),
                    offset_of!(FixedArray, base.base.length) as i32,
                ),
            ),
        );
        TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
            var_elements,
            TNode::<FixedArrayBase>::from_t_node_fixed_array(elements),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_join);
        bind_2!(this, if_join);
        // Wrap the elements into a proper JSArray and return that.
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            native_context,
        );
        let mut array = CodeStubAssembler::allocate_js_array_map(
            &raw mut (*this).base.base,
            array_map,
            TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements),
            TypedCodeAssemblerVariable::<Smi>::value(var_length),
            optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
            JSArray::HEADER_SIZE,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array(array),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-object.keys
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_57,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-object.keys
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ObjectKeysAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectKeysAssembler) { ObjectKeysAssembler::destroy(this) }
}

impl Generate {
    /// https://github.com/tc39/proposal-accessible-object-hasownproperty
    pub unsafe fn ObjectHasOwn(state: *mut CodeAssemblerState) {
        // https://github.com/tc39/proposal-accessible-object-hasownproperty
        rt::object!(assembler = ObjectHasOwnAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ObjectHasOwn".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            720,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ObjectHasOwn);
        ObjectHasOwnAssembler::generate_object_has_own_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHasOwnAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl ObjectHasOwnAssembler {
    pub unsafe fn generate_object_has_own_impl(this: *mut Self) {
        // Object.prototype.hasOwnProperty()
        // 1. Let obj be ? ToObject(O).
        // 2. Let key be ? ToPropertyKey(P).
        // 3. Return ? HasOwnProperty(obj, key).
        //
        // ObjectPrototypeHasOwnProperty has similar semantics with steps 1 and 2
        // swapped. We check if ToObject can fail and delegate the rest of the
        // execution to ObjectPrototypeHasOwnProperty.

        let target = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::JSTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1546_VALUE.p() }),
        );
        let new_target = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_759_VALUE.p() }),
        );
        let object = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_115_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_975_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_177_VALUE.p() }),
        );
        // ToObject can only fail when object is undefined or null.
        rt::object!(
            undefined_or_null = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_undefined_nor_null = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null_or_undefined(
                &raw mut (*this).base.base,
                object,
            )),
            undefined_or_null,
            not_undefined_nor_null,
            BranchHint::None,
        );
        bind_2!(this, undefined_or_null);
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::UndefinedOrNullToObject,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        bind_2!(this, not_undefined_nor_null);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_js_builtin(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::ObjectPrototypeHasOwnProperty,
                context,
                target,
                optional::<TNode<Object>>::from_v_ref(new_target),
                object,
                key,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
        // https://github.com/tc39/proposal-accessible-object-hasownproperty
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://github.com/tc39/proposal-accessible-object-hasownproperty
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ObjectHasOwnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectHasOwnAssembler) { ObjectHasOwnAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
    pub unsafe fn ObjectGetOwnPropertyNames(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
        rt::object!(assembler = ObjectGetOwnPropertyNamesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ObjectGetOwnPropertyNames".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            750,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ObjectGetOwnPropertyNames);
        ObjectGetOwnPropertyNamesAssembler::generate_object_get_own_property_names_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectGetOwnPropertyNamesAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl ObjectGetOwnPropertyNamesAssembler {
    pub unsafe fn generate_object_get_own_property_names_impl(this: *mut Self) {
        let object = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_56::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_833_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_56::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1155_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_length = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArrayBase>,
            var_elements = TypedCodeAssemblerVariable::<FixedArrayBase>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            if_empty = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_empty_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_fast = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            try_fast = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_join = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Take the slow path if the {object} is_custom_elements_receiver_instance_type or
        // has any elements.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(object),
            )),
            if_slow,
            GotoHint::None,
        );
        let object_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, cast_4!(this, object));
        let instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, object_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_custom_elements_receiver_instance_type(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            )),
            if_slow,
            GotoHint::None,
        );
        let object_elements = CodeStubAssembler::load_elements(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_fixed_array(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_fixed_array_base(object_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1073_VALUE.p() }),
            )),
            if_empty_elements,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_slow_element_dictionary(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_fixed_array_base(object_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_636_VALUE.p() }),
            )),
            if_empty_elements,
            if_slow,
            BranchHint::None,
        );
        // Check if the {object} has a usable enum cache.
        bind_2!(this, if_empty_elements);
        let object_bit_field3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, object_map);
        let object_enum_length =
            CodeStubAssembler::decode_word_from_word32::<
                i32,
                0,
                10,
                u32,
                { BIT_FIELD_SHIFT_0 },
                { BitFieldI32_0_10::MASK_I32 },
            >(&raw mut (*this).base.base, TNode::<Word32T>::from_t_node_uint32_t(object_bit_field3));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(object_enum_length),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    INVALID_ENUM_CACHE_SENTINEL as isize,
                )),
            )),
            try_fast,
            GotoHint::None,
        );
        // Check whether all own properties are enumerable.
        let number_descriptors =
            CodeStubAssembler::decode_word_from_word32::<
                i32,
                10,
                10,
                u32,
                { BIT_FIELD_SHIFT_10 },
                { BitFieldI32_10_10::MASK_I32 },
            >(&raw mut (*this).base.base, TNode::<Word32T>::from_t_node_uint32_t(object_bit_field3));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(object_enum_length),
                TNode::<WordT>::from_t_node_uint_ptr_t(number_descriptors),
            )),
            if_slow,
            GotoHint::None,
        );
        // Check whether there are enumerable properties.
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(object_enum_length),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    0,
                )),
            )),
            if_empty,
            if_fast,
            BranchHint::None,
        );
        // TODO(solanes): These if_xxx here and below seem to be quite similar for
        // ObjectKeys and for ObjectGetOwnPropertyNames. In particular, if_fast seem
        // to be the exact same.
        bind_2!(this, if_fast);
        // The {object} has a usable enum cache and all own properties are
        // enumerable, use that.
        let object_descriptors = CodeStubAssembler::load_map_descriptors(&raw mut (*this).base.base, object_map);
        let object_enum_cache = CodeStubAssembler::load_object_field_enum_cache(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_descriptor_array(object_descriptors),
            offset_of!(DescriptorArray, enum_cache) as i32,
        );
        let object_enum_keys = CodeStubAssembler::load_object_field_fixed_array_base(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_enum_cache(object_enum_cache),
            offset_of!(EnumCache, keys) as i32,
        );
        // Allocate a JSArray and copy the elements from the {object_enum_keys}.
        let mut array = TNode::<JSArray>::new();
        let mut elements = TNode::<FixedArrayBase>::new();
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            native_context,
        );
        let object_enum_length_intptr = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(object_enum_length),
        );
        let array_length = CodeStubAssembler::smi_tag(&raw mut (*this).base.base, object_enum_length_intptr);
        let mut t = CodeStubAssembler::allocate_uninitialized_js_array_with_elements(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            array_map,
            array_length,
            optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
            object_enum_length_intptr,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            JSArray::HEADER_SIZE,
        );
        TupleFixedArrayBaseTNodeRef::assign_pair(
            &mut tie::<*mut TNode<JSArray>, *mut TNode<FixedArrayBase>>(&raw mut array, &raw mut elements),
            &raw mut t,
        );
        CodeStubAssembler::copy_fixed_array_elements(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            object_enum_keys,
            elements,
            object_enum_length_intptr,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array(array),
        );
        bind_2!(this, try_fast);
        // Let the runtime compute the elements and try initializing enum cache.
        let mut elements =
            <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_object_function_id_2::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectGetOwnPropertyNamesTryFast,
                    TNode::<Object>::from_t_node_context(context),
                    object,
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_length,
            CodeStubAssembler::convert_uint32_t_uint32_t_smi(
                &raw mut (*this).base.base,
                CodeStubAssembler::load_object_field_uint32_t(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_fixed_array(elements),
                    offset_of!(FixedArray, base.base.length) as i32,
                ),
            ),
        );
        TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
            var_elements,
            TNode::<FixedArrayBase>::from_t_node_fixed_array(elements),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_join);
        bind_2!(this, if_empty);
        // The {object} doesn't have any enumerable keys.
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_length,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
        );
        TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
            var_elements,
            TNode::<FixedArrayBase>::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_join);
        bind_2!(this, if_slow);
        // Let the runtime compute the elements.
        let mut elements =
            <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_object_function_id_2::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectGetOwnPropertyNames,
                    TNode::<Object>::from_t_node_context(context),
                    object,
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_length,
            CodeStubAssembler::convert_uint32_t_uint32_t_smi(
                &raw mut (*this).base.base,
                CodeStubAssembler::load_object_field_uint32_t(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_fixed_array(elements),
                    offset_of!(FixedArray, base.base.length) as i32,
                ),
            ),
        );
        TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
            var_elements,
            TNode::<FixedArrayBase>::from_t_node_fixed_array(elements),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_join);
        bind_2!(this, if_join);
        // Wrap the elements into a proper JSArray and return that.
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            native_context,
        );
        let mut array = CodeStubAssembler::allocate_js_array_map(
            &raw mut (*this).base.base,
            array_map,
            TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements),
            TypedCodeAssemblerVariable::<Smi>::value(var_length),
            optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
            JSArray::HEADER_SIZE,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array(array),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_56,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ObjectGetOwnPropertyNamesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectGetOwnPropertyNamesAssembler) {
        ObjectGetOwnPropertyNamesAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ObjectValues(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ObjectValuesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ObjectValues".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            861,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::ObjectValues);
        ObjectValuesAssembler::generate_object_values_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectValuesAssembler {
    pub base: ObjectEntriesValuesBuiltinsAssembler,
}

impl ObjectValuesAssembler {
    pub unsafe fn generate_object_values_impl(this: *mut Self) {
        let object = Self::unchecked_parameter::<JSObject>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_58::Object,
        );
        let context = Self::unchecked_parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_58::Context,
        );
        ObjectEntriesValuesBuiltinsAssembler::get_own_values_or_entries(
            this as *mut ObjectEntriesValuesBuiltinsAssembler,
            context,
            TNode::<Object>::from_t_node_js_object(object),
            CollectType::Values,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ObjectEntriesValuesBuiltinsAssembler::destroy(this as *mut ObjectEntriesValuesBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectEntriesValuesBuiltinsAssembler::construct(this as *mut ObjectEntriesValuesBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_58,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ObjectValuesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectValuesAssembler) { ObjectValuesAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ObjectEntries(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ObjectEntriesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ObjectEntries".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            867,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::ObjectEntries);
        ObjectEntriesAssembler::generate_object_entries_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectEntriesAssembler {
    pub base: ObjectEntriesValuesBuiltinsAssembler,
}

impl ObjectEntriesAssembler {
    pub unsafe fn generate_object_entries_impl(this: *mut Self) {
        let object = Self::unchecked_parameter::<JSObject>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_55::Object,
        );
        let context = Self::unchecked_parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_55::Context,
        );
        ObjectEntriesValuesBuiltinsAssembler::get_own_values_or_entries(
            this as *mut ObjectEntriesValuesBuiltinsAssembler,
            context,
            TNode::<Object>::from_t_node_js_object(object),
            CollectType::Entries,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ObjectEntriesValuesBuiltinsAssembler::destroy(this as *mut ObjectEntriesValuesBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectEntriesValuesBuiltinsAssembler::construct(this as *mut ObjectEntriesValuesBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_55,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ObjectEntriesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectEntriesAssembler) { ObjectEntriesAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.prototype.isprototypeof
    pub unsafe fn ObjectPrototypeIsPrototypeOf(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-object.prototype.isprototypeof
        rt::object!(assembler = ObjectPrototypeIsPrototypeOfAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ObjectPrototypeIsPrototypeOf".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            874,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ObjectPrototypeIsPrototypeOf);
        ObjectPrototypeIsPrototypeOfAssembler::generate_object_prototype_is_prototype_of_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPrototypeIsPrototypeOfAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl ObjectPrototypeIsPrototypeOfAssembler {
    pub unsafe fn generate_object_prototype_is_prototype_of_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1322_VALUE.p() }),
        );
        let value = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1139_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1296_VALUE.p() }),
        );
        rt::object!(
            if_receiverisnullorundefined = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_valueisnotreceiver = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // We only check whether {value} is a Smi here, so that the
        // prototype chain walk below can safely access the {value}s
        // map. We don't rule out Primitive {value}s, since all of
        // them have null as their prototype, so the chain walk below
        // immediately aborts and returns false anyways.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(value),
            )),
            if_valueisnotreceiver,
            GotoHint::None,
        );
        let value_heap_object = cast_4!(this, value);
        // Check if {receiver} is either null or undefined and in that case,
        // invoke the ToObject builtin, which raises the appropriate error.
        // Otherwise we don't need to invoke ToObject, since {receiver} is
        // either already a JSReceiver, in which case ToObject is a no-op,
        // or it's a Primitive and ToObject would allocate a fresh
        // JSPrimitiveWrapper wrapper, which wouldn't be identical to any existing
        // JSReceiver found in the prototype chain of {value}, hence it will return
        // false no matter if we search for the Primitive {receiver} or
        // a newly allocated JSPrimitiveWrapper wrapper for {receiver}.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                &raw mut (*this).base.base,
                receiver,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_987_VALUE.p() }),
            )),
            if_receiverisnullorundefined,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base,
                receiver,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_343_VALUE.p() }),
            )),
            if_receiverisnullorundefined,
            GotoHint::None,
        );
        // Loop through the prototype chain looking for the {receiver}.
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_boolean(CodeStubAssembler::has_in_prototype_chain(
                &raw mut (*this).base.base,
                context,
                value_heap_object,
                receiver,
            )),
        );
        bind_2!(this, if_receiverisnullorundefined);
        // If {value} is a primitive HeapObject, we need to return
        // false instead of throwing an exception per order of the
        // steps in the specification, so check that first here.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::js_any_is_not_primitive(
                &raw mut (*this).base.base,
                value_heap_object,
            )),
            if_valueisnotreceiver,
            GotoHint::None,
        );
        // Simulate the ToObject invocation on {receiver}.
        CodeStubAssembler::to_object(&raw mut (*this).base.base, context, receiver);
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
        bind_2!(this, if_valueisnotreceiver);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-object.prototype.isprototypeof
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-object.prototype.isprototypeof
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ObjectPrototypeIsPrototypeOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectPrototypeIsPrototypeOfAssembler) {
        ObjectPrototypeIsPrototypeOfAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ObjectToString(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ObjectToStringAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ObjectToString".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            923,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ObjectToString);
        ObjectToStringAssembler::generate_object_to_string_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl ObjectToStringAssembler {
    pub unsafe fn generate_object_to_string_impl(this: *mut Self) {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_default = TypedCodeAssemblerVariable::<String>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionBigInt_2>,
            var_holder = TypedCodeAssemblerVariable::<UnionBigInt_2>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY_NOT_SMI as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_holder_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            checkstringtag = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_arguments = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_boolean = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_date = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_error = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_function = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_number = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_object = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_primitive = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_proxy = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_holder as *mut CodeAssemblerVariable, var_holder_map as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_regexp = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_string = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_symbol = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_value = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_bigint = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_61::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_21_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_61::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1462_VALUE.p() }),
        );
        // This is arranged to check the likely cases first.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_js_any(receiver),
            )),
            if_number,
            GotoHint::None,
        );
        let mut receiver_heap_object =
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_any_not_smi_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base_code_assembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                ),
            );
        let mut receiver_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_any_not_smi(receiver_heap_object),
        );
        TypedCodeAssemblerVariable::<UnionBigInt_2>::assign(var_holder, receiver_heap_object);
        TypedCodeAssemblerVariable::<Map>::assign(var_holder_map, receiver_map);
        let receiver_instance_type =
            CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, receiver_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_primitive_instance_type(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
            )),
            if_primitive,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_function_instance_type(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
            )),
            if_function,
            GotoHint::None,
        );
        let jump_table: [GenerateObjectToStringImplStruct; 10] = [
            GenerateObjectToStringImplStruct { value: instance_types::JS_OBJECT_TYPE, label: if_object },
            GenerateObjectToStringImplStruct { value: instance_types::JS_ARRAY_TYPE, label: if_array },
            GenerateObjectToStringImplStruct { value: instance_types::JS_REG_EXP_TYPE, label: if_regexp },
            GenerateObjectToStringImplStruct { value: instance_types::JS_ARGUMENTS_OBJECT_TYPE, label: if_arguments },
            GenerateObjectToStringImplStruct { value: instance_types::JS_DATE_TYPE, label: if_date },
            GenerateObjectToStringImplStruct { value: instance_types::JS_API_OBJECT_TYPE, label: if_object },
            GenerateObjectToStringImplStruct { value: instance_types::JS_SPECIAL_API_OBJECT_TYPE, label: if_object },
            GenerateObjectToStringImplStruct { value: instance_types::JS_PROXY_TYPE, label: if_proxy },
            GenerateObjectToStringImplStruct { value: instance_types::JS_ERROR_TYPE, label: if_error },
            GenerateObjectToStringImplStruct { value: instance_types::JS_PRIMITIVE_WRAPPER_TYPE, label: if_value },
        ];
        let num_cases: usize = arraysize!(jump_table);
        rt::local!(case_labels, [*mut CodeAssemblerLabel; 10]);
        rt::local!(case_values, [i32; 10]);
        for i in 0..num_cases {
            *(case_labels as *mut *mut CodeAssemblerLabel).add(i) =
                (*(&raw const jump_table as *const GenerateObjectToStringImplStruct).add(i)).label;
            *(case_values as *mut i32).add(i) =
                (*(&raw const jump_table as *const GenerateObjectToStringImplStruct).add(i)).value as i32;
        }
        CodeAssembler::switch_i32(
            &raw mut (*this).base.base.base_code_assembler,
            receiver_instance_type.to_node_ptr(),
            if_object,
            case_values as *const i32,
            case_labels as *mut *mut CodeAssemblerLabel,
            rt::len(case_values),
        );
        bind_2!(this, if_arguments);
        TypedCodeAssemblerVariable::<String>::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(
                CodeStubAssembler::arguments_to_string_constant(&raw mut (*this).base.base),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        bind_2!(this, if_array);
        TypedCodeAssemblerVariable::<String>::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::array_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        bind_2!(this, if_boolean);
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let boolean_constructor =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::BOOLEAN_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let boolean_initial_map =
            <CodeAssemblerCheckedNode<UnionMapTheHole, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                UnionMapTheHole,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_js_function_prototype_or_initial_map(
                    &raw mut (*this).base.base,
                    boolean_constructor,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let boolean_prototype = CodeStubAssembler::load_map_prototype(&raw mut (*this).base.base, boolean_initial_map);
        TypedCodeAssemblerVariable::<String>::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::boolean_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable::<UnionBigInt_2>::assign(
            var_holder,
            TNode::<UnionBigInt_2>::from_t_node_js_prototype(boolean_prototype),
        );
        TypedCodeAssemblerVariable::<Map>::assign(
            var_holder_map,
            CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_prototype(boolean_prototype),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        bind_2!(this, if_date);
        TypedCodeAssemblerVariable::<String>::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::date_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        bind_2!(this, if_error);
        TypedCodeAssemblerVariable::<String>::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::error_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        bind_2!(this, if_function);
        TypedCodeAssemblerVariable::<String>::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::function_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        bind_2!(this, if_number);
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let number_constructor =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::NUMBER_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let number_initial_map =
            <CodeAssemblerCheckedNode<UnionMapTheHole, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                UnionMapTheHole,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_js_function_prototype_or_initial_map(
                    &raw mut (*this).base.base,
                    number_constructor,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let number_prototype = CodeStubAssembler::load_map_prototype(&raw mut (*this).base.base, number_initial_map);
        TypedCodeAssemblerVariable::<String>::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::number_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable::<UnionBigInt_2>::assign(
            var_holder,
            TNode::<UnionBigInt_2>::from_t_node_js_prototype(number_prototype),
        );
        TypedCodeAssemblerVariable::<Map>::assign(
            var_holder_map,
            CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_prototype(number_prototype),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        bind_2!(this, if_object);
        TypedCodeAssemblerVariable::<String>::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::object_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        bind_2!(this, if_primitive);
        {
            rt::object!(
                return_undefined = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string_instance_type(
                    &raw mut (*this).base.base,
                    TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
                )),
                if_string,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint_instance_type(
                    &raw mut (*this).base.base,
                    TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
                )),
                if_bigint,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_boolean_map(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_map(receiver_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1381_VALUE.p() }),
                )),
                if_boolean,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_heap_number_map(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_map(receiver_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1958_VALUE.p() }),
                )),
                if_number,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_symbol_map(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_map(receiver_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1478_VALUE.p() }),
                )),
                if_symbol,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_js_any(receiver),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1185_VALUE.p() }),
                )),
                return_undefined,
                GotoHint::None,
            );
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Object>::from_t_node_internalized_string_read_only(CodeStubAssembler::null_to_string_constant(
                    &raw mut (*this).base.base,
                )),
            );
            bind_2!(this, return_undefined);
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Object>::from_t_node_internalized_string_read_only(
                    CodeStubAssembler::undefined_to_string_constant(&raw mut (*this).base.base),
                ),
            );
        }
        bind_2!(this, if_regexp);
        TypedCodeAssemblerVariable::<String>::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::regexp_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        bind_2!(this, if_string);
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let string_constructor =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::STRING_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let string_initial_map =
            <CodeAssemblerCheckedNode<UnionMapTheHole, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                UnionMapTheHole,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_js_function_prototype_or_initial_map(
                    &raw mut (*this).base.base,
                    string_constructor,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let string_prototype = CodeStubAssembler::load_map_prototype(&raw mut (*this).base.base, string_initial_map);
        TypedCodeAssemblerVariable::<String>::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::string_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable::<UnionBigInt_2>::assign(
            var_holder,
            TNode::<UnionBigInt_2>::from_t_node_js_prototype(string_prototype),
        );
        TypedCodeAssemblerVariable::<Map>::assign(
            var_holder_map,
            CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_prototype(string_prototype),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        bind_2!(this, if_symbol);
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let symbol_constructor =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::SYMBOL_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let symbol_initial_map =
            <CodeAssemblerCheckedNode<UnionMapTheHole, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                UnionMapTheHole,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_js_function_prototype_or_initial_map(
                    &raw mut (*this).base.base,
                    symbol_constructor,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let symbol_prototype = CodeStubAssembler::load_map_prototype(&raw mut (*this).base.base, symbol_initial_map);
        TypedCodeAssemblerVariable::<String>::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::object_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable::<UnionBigInt_2>::assign(
            var_holder,
            TNode::<UnionBigInt_2>::from_t_node_js_prototype(symbol_prototype),
        );
        TypedCodeAssemblerVariable::<Map>::assign(
            var_holder_map,
            CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_prototype(symbol_prototype),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        bind_2!(this, if_bigint);
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let bigint_constructor =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::BIGINT_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let bigint_initial_map =
            <CodeAssemblerCheckedNode<UnionMapTheHole, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                UnionMapTheHole,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_js_function_prototype_or_initial_map(
                    &raw mut (*this).base.base,
                    bigint_constructor,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let bigint_prototype = CodeStubAssembler::load_map_prototype(&raw mut (*this).base.base, bigint_initial_map);
        TypedCodeAssemblerVariable::<String>::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::object_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable::<UnionBigInt_2>::assign(
            var_holder,
            TNode::<UnionBigInt_2>::from_t_node_js_prototype(bigint_prototype),
        );
        TypedCodeAssemblerVariable::<Map>::assign(
            var_holder_map,
            CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_prototype(bigint_prototype),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        bind_2!(this, if_value);
        {
            rt::object!(
                if_value_is_number = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                if_value_is_boolean = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                if_value_is_symbol = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                if_value_is_bigint = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                if_value_is_string = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            let receiver_value = CodeStubAssembler::load_js_primitive_wrapper_value(
                &raw mut (*this).base.base,
                <CodeAssemblerCheckedNode<UnionBigInt_2, true>>::to_js_primitive_wrapper_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionBigInt_2>(
                        &raw mut (*this).base.base.base_code_assembler,
                        receiver_heap_object,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            // We need to start with the object to see if the value was a subclass
            // which might have interesting properties.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_object(receiver_value),
                )),
                if_value_is_number,
                GotoHint::None,
            );
            let receiver_value_map =
                CodeStubAssembler::load_map(&raw mut (*this).base.base, cast_4!(this, receiver_value));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_heap_number_map(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_map(receiver_value_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_195_VALUE.p() }),
                )),
                if_value_is_number,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_boolean_map(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_map(receiver_value_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1628_VALUE.p() }),
                )),
                if_value_is_boolean,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_symbol_map(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_map(receiver_value_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_68_VALUE.p() }),
                )),
                if_value_is_symbol,
                GotoHint::None,
            );
            let receiver_value_instance_type =
                CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, receiver_value_map);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint_instance_type(
                    &raw mut (*this).base.base,
                    TNode::<Int32T>::from_t_node_uint16_t(receiver_value_instance_type),
                )),
                if_value_is_bigint,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_value_is_string);
            bind_2!(this, if_value_is_number);
            TypedCodeAssemblerVariable::<String>::assign(
                var_default,
                TNode::<String>::from_t_node_internalized_string_read_only(
                    CodeStubAssembler::number_to_string_constant(&raw mut (*this).base.base),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
            bind_2!(this, if_value_is_boolean);
            TypedCodeAssemblerVariable::<String>::assign(
                var_default,
                TNode::<String>::from_t_node_internalized_string_read_only(
                    CodeStubAssembler::boolean_to_string_constant(&raw mut (*this).base.base),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
            bind_2!(this, if_value_is_string);
            TypedCodeAssemblerVariable::<String>::assign(
                var_default,
                TNode::<String>::from_t_node_internalized_string_read_only(
                    CodeStubAssembler::string_to_string_constant(&raw mut (*this).base.base),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
            bind_2!(this, if_value_is_bigint);
            TypedCodeAssemblerVariable::<String>::assign(
                var_default,
                TNode::<String>::from_t_node_internalized_string_read_only(
                    CodeStubAssembler::object_to_string_constant(&raw mut (*this).base.base),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
            bind_2!(this, if_value_is_symbol);
            TypedCodeAssemblerVariable::<String>::assign(
                var_default,
                TNode::<String>::from_t_node_internalized_string_read_only(
                    CodeStubAssembler::object_to_string_constant(&raw mut (*this).base.base),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        }
        bind_2!(this, checkstringtag);
        {
            rt::object!(
                return_default = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let tag = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_interesting_property_js_any(
                &raw mut (*this).base.base,
                context,
                receiver,
                var_holder,
                var_holder_map,
                TNode::<Name>::from_t_node_symbol_read_only(CodeStubAssembler::to_string_tag_symbol_constant(
                    &raw mut (*this).base.base,
                )),
                return_default,
            ));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_object(tag),
                )),
                return_default,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string(
                    &raw mut (*this).base.base,
                    cast_4!(this, tag),
                )),
                return_default,
                GotoHint::None,
            );
            ObjectBuiltinsAssembler::return_to_string_format(
                this as *mut ObjectBuiltinsAssembler,
                context,
                <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    tag,
                    rt::EMPTY.as_ptr(),
                )),
            );
            bind_2!(this, return_default);
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Object>::from_t_node_string(TypedCodeAssemblerVariable::<String>::value(var_default)),
            );
        }
        bind_2!(this, if_proxy);
        {
            receiver_heap_object = TypedCodeAssemblerVariable::<UnionBigInt_2>::value(var_holder);
            receiver_map = TypedCodeAssemblerVariable::<Map>::value(var_holder_map);
            // Check if the proxy has been revoked.
            rt::object!(
                throw_proxy_handler_revoked = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            let handler = cast_4!(
                this,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_js_any_not_smi(receiver_heap_object),
                    offset_of!(JSProxy, handler) as i32
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::js_any_is_not_primitive(
                    &raw mut (*this).base.base,
                    handler,
                )),
                throw_proxy_handler_revoked,
                GotoHint::None,
            );
            // If {receiver_heap_object} is a proxy for a JSArray, we default to
            // "[object Array]", otherwise we default to "[object Object]" or "[object
            // Function]" here, depending on whether the {receiver_heap_object} is
            // callable. The order matters here, i.e. we need to execute the
            // %ArrayIsArray check before the [[Get]] below, as the exception is
            // observable.
            let receiver_is_array = CodeAssembler::call_runtime_object_function_id::<UnionBigInt_2, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::ArrayIsArray,
                TNode::<Object>::from_t_node_context(context),
                receiver_heap_object,
            );
            let builtin_tag: TNode<String> = {
                rt::temp!(t, function_2<TNode<String>>);
                rt::temp!(t_2, function_2<TNode<String>>);
                CodeStubAssembler::select::<String, { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
                    &raw mut (*this).base.base,
                    CodeStubAssembler::is_true(
                        &raw mut (*this).base.base,
                        receiver_is_array,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_72_VALUE.p() }),
                    ),
                    {
                        function_2::<TNode<String>>::construct::<
                            ObjectToStringAssemblerGenerateObjectToStringImplClosure_2,
                        >(
                            t.p(), ObjectToStringAssemblerGenerateObjectToStringImplClosure_2 { this_: this }
                        );
                        t.live()
                    },
                    {
                        function_2::<TNode<String>>::construct::<
                            ObjectToStringAssemblerGenerateObjectToStringImplClosure,
                        >(
                            t_2.p(),
                            ObjectToStringAssemblerGenerateObjectToStringImplClosure { this_: this, receiver_map },
                        );
                        t_2.live()
                    },
                    BranchHint::None,
                )
            };
            // Lookup the @@toStringTag property on the {receiver_heap_object}.
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_tag = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(
                    TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
                        &raw mut (*this).base.base,
                        context,
                        TNode::<UnionHeapNumberBigInt>::from_t_node_js_any_not_smi(receiver_heap_object),
                        Handle::<Name>::from_handle::<Symbol>(FactoryBase::<Factory>::to_string_tag_symbol(
                            Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base_code_assembler))
                                as *mut FactoryBase<Factory>
                        ))
                    )),
                    &raw mut (*this).base.base.base_code_assembler
                )
            );
            rt::object!(
                if_tagisnotstring = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_tagisstring = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(var_tag)),
                )),
                if_tagisnotstring,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string(
                    &raw mut (*this).base.base,
                    cast_4!(this, TypedCodeAssemblerVariable::<Object>::value(var_tag)),
                )),
                if_tagisstring,
                if_tagisnotstring,
                BranchHint::None,
            );
            bind_2!(this, if_tagisnotstring);
            TypedCodeAssemblerVariable::<Object>::assign(var_tag, TNode::<Object>::from_t_node_string(builtin_tag));
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_tagisstring);
            bind_2!(this, if_tagisstring);
            ObjectBuiltinsAssembler::return_to_string_format(
                this as *mut ObjectBuiltinsAssembler,
                context,
                <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_tag),
                    rt::EMPTY.as_ptr(),
                )),
            );
            bind_2!(this, throw_proxy_handler_revoked);
            CodeStubAssembler::throw_type_error(
                &raw mut (*this).base.base,
                context,
                MessageTemplate::ProxyRevoked,
                c"Object.prototype.toString".as_ptr(),
                std::ptr::null::<i8>(),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateObjectToStringImplStruct {
    pub value: InstanceType,
    pub label: *mut CodeAssemblerLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssemblerGenerateObjectToStringImplClosure_2 {
    pub this_: *mut ObjectToStringAssembler,
}

impl ObjectToStringAssemblerGenerateObjectToStringImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> {
        CodeStubAssembler::array_string_constant(&raw mut (*(*this).this_).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssemblerGenerateObjectToStringImplClosure {
    pub this_: *mut ObjectToStringAssembler,
    pub receiver_map: TNode<Map>,
}

impl ObjectToStringAssemblerGenerateObjectToStringImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String> {
        rt::temp!(t, function_2<TNode<String>>);
        rt::temp!(t_2, function_2<TNode<String>>);
        CodeStubAssembler::select::<String, { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
            &raw mut (*(*this).this_).base.base,
            CodeStubAssembler::is_callable_map(&raw mut (*(*this).this_).base.base, (*this).receiver_map),
            {
                function_2::<TNode<String>>::construct::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>(
                    t.p(),
                    ObjectToStringAssemblerGenerateObjectToStringImplClosure_3 { this_: (*this).this_ },
                );
                t.live()
            },
            {
                function_2::<TNode<String>>::construct::<ObjectToStringAssemblerGenerateObjectToStringImplClosure_4>(
                    t_2.p(),
                    ObjectToStringAssemblerGenerateObjectToStringImplClosure_4 { this_: (*this).this_ },
                );
                t_2.live()
            },
            BranchHint::None,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssemblerGenerateObjectToStringImplClosure_3 {
    pub this_: *mut ObjectToStringAssembler,
}

impl ObjectToStringAssemblerGenerateObjectToStringImplClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> {
        CodeStubAssembler::function_string_constant(&raw mut (*(*this).this_).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssemblerGenerateObjectToStringImplClosure_4 {
    pub this_: *mut ObjectToStringAssembler,
}

impl ObjectToStringAssemblerGenerateObjectToStringImplClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> {
        CodeStubAssembler::object_string_constant(&raw mut (*(*this).this_).base.base)
    }
}

impl ObjectToStringAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_61,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ObjectToStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectToStringAssembler) { ObjectToStringAssembler::destroy(this) }
}

impl Call<TNode<ReadOnly<InternalizedString>>, 0> for ObjectToStringAssemblerGenerateObjectToStringImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> {
        ObjectToStringAssemblerGenerateObjectToStringImplClosure_2::call(this)
    }
}

impl Call<TNode<String>, 0> for ObjectToStringAssemblerGenerateObjectToStringImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<String> {
        ObjectToStringAssemblerGenerateObjectToStringImplClosure::call(this)
    }
}

impl Call<TNode<ReadOnly<InternalizedString>>, 0> for ObjectToStringAssemblerGenerateObjectToStringImplClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> {
        ObjectToStringAssemblerGenerateObjectToStringImplClosure_3::call(this)
    }
}

impl Call<TNode<ReadOnly<InternalizedString>>, 0> for ObjectToStringAssemblerGenerateObjectToStringImplClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> {
        ObjectToStringAssemblerGenerateObjectToStringImplClosure_4::call(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.create
    pub unsafe fn ObjectCreate(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-object.create
        rt::object!(assembler = ObjectCreateAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ObjectCreate".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1224,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ObjectCreate);
        ObjectCreateAssembler::generate_object_create_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectCreateAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl ObjectCreateAssembler {
    pub unsafe fn generate_object_create_impl(this: *mut Self) {
        let prototype_arg: i32 = 0;
        let properties_arg: i32 = 1;
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_110::JSActualArgumentsCount,
            )),
        );
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base, argc));
        let prototype = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(
            args,
            prototype_arg,
        ));
        let properties = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(
            args,
            properties_arg,
        ));
        let native_context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_110::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1812_VALUE.p() }),
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            prototype_valid = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            no_properties = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Argument 1 check: prototype".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_153_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                &raw mut (*this).base.base,
                prototype,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_922_VALUE.p() }),
            )),
            prototype_valid,
            GotoHint::None,
        );
        CodeStubAssembler::branch_if_js_receiver(&raw mut (*this).base.base, prototype, prototype_valid, call_runtime);
        bind_2!(this, prototype_valid);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Argument 2 check: properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1454_VALUE.p() }),
            ),
        );
        // Check that we have a simple object
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(properties),
            )),
            call_runtime,
            GotoHint::None,
        );
        // Undefined implies no properties.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base,
                properties,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_740_VALUE.p() }),
            )),
            no_properties,
            GotoHint::None,
        );
        let properties_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, cast_4!(this, properties));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_special_receiver_map(
                &raw mut (*this).base.base,
                properties_map,
            )),
            call_runtime,
            GotoHint::None,
        );
        // Stay on the fast path only if there are no elements.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_fixed_array_base(CodeStubAssembler::load_elements(
                    &raw mut (*this).base.base,
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base.base_code_assembler,
                        properties,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                TNode::<UnionObject>::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                    &raw mut (*this).base.base,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1387_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        // Handle dictionary objects or fast objects with properties in runtime.
        let bit_field3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, properties_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldBool21::MASK_BOOL }>(
                &raw mut (*this).base.base,
                TNode::<Word32T>::from_t_node_uint32_t(bit_field3),
            )),
            call_runtime,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldI32_10_10::MASK_I32 }>(
                &raw mut (*this).base.base,
                TNode::<Word32T>::from_t_node_uint32_t(bit_field3),
            )),
            call_runtime,
            no_properties,
            BranchHint::None,
        );
        // Create a new object with the given prototype.
        bind_2!(this, no_properties);
        {
            rt::object!(
                TypedCodeAssemblerVariable<Map>,
                map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                    &raw mut (*this).base.base.base_code_assembler
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<HeapObject>,
                new_properties = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                >(&raw mut (*this).base.base.base_code_assembler)
            );
            rt::object!(
                null_proto = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                non_null_proto = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                instantiate_map = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                    &raw mut (*this).base.base,
                    prototype,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1971_VALUE.p() }),
                )),
                null_proto,
                non_null_proto,
                BranchHint::None,
            );
            bind_2!(this, null_proto);
            TypedCodeAssemblerVariable::<Map>::assign(
                map,
                CodeStubAssembler::load_slow_object_with_null_prototype_map(&raw mut (*this).base.base, native_context),
            );
            TypedCodeAssemblerVariable::<HeapObject>::assign(
                new_properties,
                TNode::<HeapObject>::from_t_node_name_dictionary(CodeStubAssembler::allocate_property_dictionary(
                    &raw mut (*this).base.base,
                    NameDictionary::INITIAL_CAPACITY,
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, instantiate_map);
            bind_2!(this, non_null_proto);
            TypedCodeAssemblerVariable::<HeapObject>::assign(
                new_properties,
                TNode::<HeapObject>::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                    &raw mut (*this).base.base,
                )),
            );
            let object_function =
                <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                        &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                        TNode::<Context>::from_t_node_native_context(native_context),
                        ContextField::OBJECT_FUNCTION_INDEX as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            TypedCodeAssemblerVariable::<Map>::assign(
                map,
                <CodeAssemblerCheckedNode<UnionMapTheHole, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                    UnionMapTheHole,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::load_js_function_prototype_or_initial_map(
                        &raw mut (*this).base.base,
                        object_function,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_object(prototype),
                    TNode::<UnionObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
                        &raw mut (*this).base.base,
                        TypedCodeAssemblerVariable::<Map>::value(map),
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_209_VALUE.p() }),
                )),
                instantiate_map,
                GotoHint::None,
            );
            let prototype_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, cast_4!(this, prototype));
            // Try loading the prototype info.
            let prototype_info = TorqueGeneratedExportedMacrosAssembler::LoadMapPrototypeInfo(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                prototype_map,
                call_runtime,
            );
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"Load ObjectCreateMap from PrototypeInfo".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1940_VALUE.p() }),
                ),
            );
            let derived_maps = cast_4!(
                this,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_prototype_info(prototype_info),
                    offset_of!(PrototypeInfo, derived_maps) as i32
                )
            );
            // In case it exists, derived maps is a weak array list where the first
            // element is the object create map.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_heap_object(derived_maps),
                    TNode::<UnionObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                        &raw mut (*this).base.base,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_4_VALUE.p() }),
                )),
                call_runtime,
                GotoHint::None,
            );
            let maybe_map = CodeAssembler::unchecked_cast_t_node::<Object, UnionHeapObject>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field_int_ptr_t(
                    &raw mut (*this).base.base,
                    derived_maps,
                    CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        WeakArrayList::HEADER_SIZE as isize,
                    ),
                ),
            );
            TypedCodeAssemblerVariable::<Map>::assign(
                map,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                        &raw mut (*this).base.base,
                        maybe_map,
                        call_runtime,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            // Only use the cached map in PrototypeInfo if the prototype belongs to
            // the same native context, matching Map::get_object_create_map.
            let constructor =
                <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadMapConstructorOrBackPointerOrNativeContext(
                        &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                        TypedCodeAssemblerVariable::<Map>::value(map),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            // Given that we already have both object_function and the initial map,
            // this is a faster version of belongs_to_same_native_context_as.
            let is_same_context = CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_js_function(constructor),
                TNode::<UnionObject>::from_t_node_js_function(object_function),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_988_VALUE.p() }),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(is_same_context),
                call_runtime,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, instantiate_map);
            bind_2!(this, instantiate_map);
            let instance = CodeStubAssembler::allocate_js_object_from_map(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<Map>::value(map),
                optional::<TNode<HeapObject>>::from_v(TypedCodeAssemblerVariable::<HeapObject>::value(new_properties)),
                optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                SlackTrackingMode::NoSlackTracking,
            );
            CodeStubArguments::pop_and_return(args, TNode::<UnionHeapNumberBigInt>::from_t_node_js_object(instance));
        }
        bind_2!(this, call_runtime);
        let result = CodeAssembler::call_runtime_function_id_3::<UnionHeapNumberBigInt>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::ObjectCreate,
            TNode::<Object>::from_t_node_native_context(native_context),
            prototype,
            properties,
        );
        CodeStubArguments::pop_and_return(args, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-object.create
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_110,
        loc: SourceLocation,
    ) -> TNode<NativeContext> {
        // https://tc39.es/ecma262/#sec-object.create
        CodeAssembler::parameter_native_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_110,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-object.create
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ObjectCreateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectCreateAssembler) { ObjectCreateAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.is
    pub unsafe fn ObjectIs(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-object.is
        rt::object!(assembler = ObjectIsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ObjectIs".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1340,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ObjectIs);
        ObjectIsAssembler::generate_object_is_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectIsAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl ObjectIsAssembler {
    pub unsafe fn generate_object_is_impl(this: *mut Self) {
        let left = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_26::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1507_VALUE.p() }),
        );
        let right = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_26::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_574_VALUE.p() }),
        );
        rt::object!(
            return_true = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_false = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::branch_if_same_value(
            &raw mut (*this).base.base,
            left,
            right,
            return_true,
            return_false,
            SameValueMode::Full,
        );
        bind_2!(this, return_true);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(&raw mut (*this).base.base)),
        );
        bind_2!(this, return_false);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-object.is
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_26,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-object.is
        CodeAssembler::parameter_object(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ObjectIsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectIsAssembler) { ObjectIsAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn CreateIterResultObject(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CreateIterResultObjectAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateIterResultObject".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1354,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::CreateIterResultObject);
        CreateIterResultObjectAssembler::generate_create_iter_result_object_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateIterResultObjectAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl CreateIterResultObjectAssembler {
    pub unsafe fn generate_create_iter_result_object_impl(this: *mut Self) {
        let value = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_29::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1064_VALUE.p() }),
        );
        let done = Self::parameter::<Boolean>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_29::Done,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1538_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_29::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1977_VALUE.p() }),
        );
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let map = <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(native_context),
                ContextField::ITERATOR_RESULT_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let result = CodeStubAssembler::allocate_js_object_from_map(
            &raw mut (*this).base.base,
            map,
            optional::<TNode<HeapObject>>::from_nullopt_t(NULLOPT),
            optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(result),
            JSIteratorResult::VALUE_OFFSET as i32,
            value,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Boolean,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(result),
            JSIteratorResult::DONE_OFFSET as i32,
            done,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_29,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for CreateIterResultObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateIterResultObjectAssembler) { CreateIterResultObjectAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn HasProperty(state: *mut CodeAssemblerState) {
        rt::object!(assembler = HasPropertyAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"HasProperty".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1371,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::HasProperty);
        HasPropertyAssembler::generate_has_property_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasPropertyAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl HasPropertyAssembler {
    pub unsafe fn generate_has_property_impl(this: *mut Self) {
        let key = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_39::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1235_VALUE.p() }),
        );
        let object = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_39::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_116_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_39::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_697_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_boolean(CodeStubAssembler::has_property(
                &raw mut (*this).base.base,
                context,
                object,
                key,
                HasPropertyLookupMode::HasProperty,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_39,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for HasPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut HasPropertyAssembler) { HasPropertyAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn InstanceOf(state: *mut CodeAssemblerState) {
        rt::object!(assembler = InstanceOfAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"InstanceOf".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1379,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::InstanceOf);
        InstanceOfAssembler::generate_instance_of_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceOfAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl InstanceOfAssembler {
    pub unsafe fn generate_instance_of_impl(this: *mut Self) {
        let object = Self::parameter::<Object>(
            this,
            CompareDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1265_VALUE.p() }),
        );
        let callable = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CompareDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_743_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CompareDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1944_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_boolean(CodeStubAssembler::instance_of(
                &raw mut (*this).base.base,
                object,
                callable,
                context,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CompareDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for InstanceOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstanceOfAssembler) { InstanceOfAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn InstanceOf_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = InstanceOfWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"InstanceOf_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1387,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::InstanceOf_WithFeedback);
        InstanceOfWithFeedbackAssembler::generate_instance_of_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceOfWithFeedbackAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl InstanceOfWithFeedbackAssembler {
    pub unsafe fn generate_instance_of_with_feedback_impl(this: *mut Self) {
        let object = Self::parameter::<Object>(
            this,
            CompareWithFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1236_VALUE.p() }),
        );
        let callable = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CompareWithFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_735_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CompareWithFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1564_VALUE.p() }),
        );
        let feedback_vector = Self::parameter::<Union<FeedbackVector, Undefined>>(
            this,
            CompareWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_274_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter(this, CompareWithFeedbackDescriptorParameterIndices::Slot);
        TorqueGeneratedExportedMacrosAssembler::CollectInstanceOfFeedback(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            callable,
            context,
            feedback_vector,
            slot,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_boolean(CodeStubAssembler::instance_of(
                &raw mut (*this).base.base,
                object,
                callable,
                context,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CompareWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithFeedbackDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for InstanceOfWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstanceOfWithFeedbackAssembler) { InstanceOfWithFeedbackAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn InstanceOf_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = InstanceOfBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"InstanceOf_Baseline".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1399,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::InstanceOf_Baseline);
        InstanceOfBaselineAssembler::generate_instance_of_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceOfBaselineAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl InstanceOfBaselineAssembler {
    pub unsafe fn generate_instance_of_baseline_impl(this: *mut Self) {
        let object = Self::parameter::<Object>(
            this,
            CompareBaselineDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1199_VALUE.p() }),
        );
        let callable = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CompareBaselineDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_808_VALUE.p() }),
        );
        let context = CodeStubAssembler::load_context_from_baseline(&raw mut (*this).base.base);
        let feedback_vector = CodeStubAssembler::load_feedback_vector_from_baseline(&raw mut (*this).base.base);
        let slot = Self::unchecked_parameter(this, CompareBaselineDescriptorParameterIndices::Slot);
        TorqueGeneratedExportedMacrosAssembler::CollectInstanceOfFeedback(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            callable,
            context,
            TNodeFeedbackVector::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_boolean(CodeStubAssembler::instance_of(
                &raw mut (*this).base.base,
                object,
                callable,
                context,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CompareBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareBaselineDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for InstanceOfBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstanceOfBaselineAssembler) { InstanceOfBaselineAssembler::destroy(this) }
}

impl Generate {
    /// ES6 section 7.3.19 OrdinaryHasInstance ( C, O )
    pub unsafe fn OrdinaryHasInstance(state: *mut CodeAssemblerState) {
        // ES6 section 7.3.19 OrdinaryHasInstance ( C, O )
        rt::object!(assembler = OrdinaryHasInstanceAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"OrdinaryHasInstance".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1411,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::OrdinaryHasInstance);
        OrdinaryHasInstanceAssembler::generate_ordinary_has_instance_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrdinaryHasInstanceAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl OrdinaryHasInstanceAssembler {
    pub unsafe fn generate_ordinary_has_instance_impl(this: *mut Self) {
        let constructor = Self::parameter::<Object>(
            this,
            CompareDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_359_VALUE.p() }),
        );
        let object = Self::parameter::<Object>(
            this,
            CompareDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1617_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CompareDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_56_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_boolean(CodeStubAssembler::ordinary_has_instance(
                &raw mut (*this).base.base,
                context,
                constructor,
                object,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
        // ES6 section 7.3.19 OrdinaryHasInstance ( C, O )
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CompareDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // ES6 section 7.3.19 OrdinaryHasInstance ( C, O )
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for OrdinaryHasInstanceAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OrdinaryHasInstanceAssembler) { OrdinaryHasInstanceAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn CreateGeneratorObject(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CreateGeneratorObjectAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateGeneratorObject".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1419,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::CreateGeneratorObject);
        CreateGeneratorObjectAssembler::generate_create_generator_object_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateGeneratorObjectAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl CreateGeneratorObjectAssembler {
    pub unsafe fn generate_create_generator_object_impl(this: *mut Self) {
        let closure = Self::parameter::<JSFunction>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_28::Closure,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_641_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_28::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1225_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_28::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_351_VALUE.p() }),
        );
        // Get the initial map from the function, jumping to the runtime if we don't
        // have one.
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::goto_if_force_slow_path(&raw mut (*this).base.base, runtime);
        let map = CodeStubAssembler::load_js_function_initial_map(&raw mut (*this).base.base, closure, runtime);
        let shared = CodeStubAssembler::load_object_field_shared_function_info(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_function(closure),
            offset_of!(JSFunction, shared_function_info) as i32,
        );
        // TODO(40931165): load bytecode array from function's dispatch table entry
        // when available instead of shared function info.
        let bytecode_array =
            CodeStubAssembler::load_shared_function_info_bytecode_array(&raw mut (*this).base.base, shared);
        let parameter_count = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(
                    CodeStubAssembler::load_bytecode_array_parameter_count_without_receiver(
                        &raw mut (*this).base.base,
                        bytecode_array,
                    ),
                ),
            )),
        );
        let frame_size = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_object_field_int32_t(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_bytecode_array(bytecode_array),
                offset_of!(BytecodeArray, frame_size) as i32,
            )),
        );
        let length = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::word_sar(
                &raw mut (*this).base.base.base_code_assembler,
                frame_size,
                TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    SYSTEM_POINTER_SIZE_LOG2 as isize,
                )),
            ),
            parameter_count,
        );
        let parameters_and_registers = CodeStubAssembler::allocate_fixed_array_int_ptr_t(
            &raw mut (*this).base.base,
            ElementsKind::HOLEY_ELEMENTS,
            length,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
        );
        CodeStubAssembler::fill_fixed_array_with_value_fixed_array_base::<IntPtrT>(
            &raw mut (*this).base.base,
            ElementsKind::HOLEY_ELEMENTS,
            parameters_and_registers,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
            length,
            RootIndex::UndefinedValue,
        );
        // TODO(cbruni): support start_offset to avoid double initialization.
        let result = CodeStubAssembler::allocate_js_object_from_map(
            &raw mut (*this).base.base,
            map,
            optional::<TNode<HeapObject>>::from_nullopt_t(NULLOPT),
            optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::WithSlackTracking,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            JSFunction,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, function) as i32,
            closure,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Context,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, context) as i32,
            context,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, receiver) as i32,
            receiver,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            FixedArrayBase,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, parameters_and_registers) as i32,
            parameters_and_registers,
        );
        let resume_mode =
            CodeAssembler::smi_constant_resume_mode(&raw mut (*this).base.base.base_code_assembler, ResumeMode::Next);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            resume_mode,
        );
        let executing = CodeAssembler::smi_constant_i32(
            &raw mut (*this).base.base.base_code_assembler,
            JSGeneratorObject::GENERATOR_EXECUTING,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, continuation) as i32,
            executing,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_map_instance_type(
                    &raw mut (*this).base.base,
                    map,
                )),
                instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32,
            )),
            done,
            GotoHint::None,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(result),
            offset_of!(JSAsyncGeneratorObject, is_awaiting) as i32,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, done);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        bind_2!(this, runtime);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_runtime_function_id_2::<JSFunction, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::CreateJSGeneratorObject,
                TNode::<Object>::from_t_node_context(context),
                closure,
                receiver,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_28,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for CreateGeneratorObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateGeneratorObjectAssembler) { CreateGeneratorObjectAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn OrdinaryGetOwnPropertyDescriptor(state: *mut CodeAssemblerState) {
        rt::object!(assembler = OrdinaryGetOwnPropertyDescriptorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"OrdinaryGetOwnPropertyDescriptor".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1488,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::OrdinaryGetOwnPropertyDescriptor,
        );
        OrdinaryGetOwnPropertyDescriptorAssembler::generate_ordinary_get_own_property_descriptor_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrdinaryGetOwnPropertyDescriptorAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl OrdinaryGetOwnPropertyDescriptorAssembler {
    pub unsafe fn generate_ordinary_get_own_property_descriptor_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_45::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1401_VALUE.p() }),
        );
        let object = Self::parameter::<JSReceiver>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_45::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1614_VALUE.p() }),
        );
        let name = Self::parameter::<Name>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_45::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1670_VALUE.p() }),
        );
        rt::object!(
            if_notunique_name = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_iskeyunique = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_keyisindex = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Name>,
            var_name = TypedCodeAssemblerVariable::<Name>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_NAME as u8 },
            >(name, &raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            result = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(
                TNode::<HeapObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    &raw mut (*this).base.base
                )),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        CodeStubAssembler::try_to_name(
            &raw mut (*this).base.base,
            TNode::<Object>::from_t_node_name(name),
            if_keyisindex,
            var_index,
            if_iskeyunique,
            var_name,
            call_runtime,
            if_notunique_name,
        );
        bind_2!(this, if_notunique_name);
        {
            rt::object!(
                not_in_string_table = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // If the string was not found in the string table, then no regular
            // object can have a property with that name, so return |undefined|.
            CodeStubAssembler::try_internalize_string(
                &raw mut (*this).base.base,
                <CodeAssemblerCheckedNode<Name, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Name>(
                    &raw mut (*this).base.base.base_code_assembler,
                    name,
                    rt::EMPTY.as_ptr(),
                )),
                if_keyisindex,
                var_index,
                if_iskeyunique,
                var_name,
                done,
                call_runtime,
            );
        }
        bind_2!(this, if_iskeyunique);
        {
            rt::object!(
                if_found_value = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_not_found = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_value = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(&raw mut (*this).base.base.base_code_assembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                    &raw mut (*this).base.base.base_code_assembler
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_raw_value = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(&raw mut (*this).base.base.base_code_assembler)
            );
            let map = CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_receiver(object),
            );
            let instance_type = TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_map_instance_type(
                &raw mut (*this).base.base,
                map,
            ));
            CodeStubAssembler::try_get_own_property_uint32_t(
                &raw mut (*this).base.base,
                context,
                TNode::<UnionHeapNumberBigInt>::from_t_node_js_receiver(object),
                object,
                map,
                instance_type,
                TypedCodeAssemblerVariable::<Name>::value(var_name),
                if_found_value,
                var_value,
                var_details,
                var_raw_value,
                done,
                call_runtime,
                GetOwnPropertyMode::ReturnAccessorPair,
                ExpectedReceiverMode::ExpectingAnyReceiver,
            );
            bind_2!(this, if_found_value);
            // 4. Return FromPropertyDetails(desc).
            TypedCodeAssemblerVariable::<HeapObject>::assign(
                result,
                TNode::<HeapObject>::from_t_node_property_descriptor_object(
                    CodeStubAssembler::allocate_property_descriptor_object(&raw mut (*this).base.base, context),
                ),
            );
            CodeStubAssembler::initialize_property_descriptor_object(
                &raw mut (*this).base.base,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_property_descriptor_object_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base.base_code_assembler,
                        TypedCodeAssemblerVariable::<HeapObject>::value(result),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                TypedCodeAssemblerVariable::<Object>::value(var_value),
                TypedCodeAssemblerVariable::<Uint32T>::value(var_details),
                call_runtime,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        }
        bind_2!(this, done);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_heap_object(TypedCodeAssemblerVariable::<HeapObject>::value(result)),
        );
        bind_2!(this, if_keyisindex);
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, call_runtime);
        bind_2!(this, call_runtime);
        CodeAssembler::tail_call_runtime::<JSReceiver, Name>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::GetOwnPropertyDescriptorObject,
            TNode::<Object>::from_t_node_context(context),
            object,
            TypedCodeAssemblerVariable::<Name>::value(var_name),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_45,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for OrdinaryGetOwnPropertyDescriptorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OrdinaryGetOwnPropertyDescriptorAssembler) {
        OrdinaryGetOwnPropertyDescriptorAssembler::destroy(this)
    }
}

impl Generate {
    /// ES6 section 19.1.2.7 Object.getOwnPropertyDescriptor ( O, P )
    pub unsafe fn ObjectGetOwnPropertyDescriptor(state: *mut CodeAssemblerState) {
        // ES6 section 19.1.2.7 Object.getOwnPropertyDescriptor ( O, P )
        rt::object!(assembler = ObjectGetOwnPropertyDescriptorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ObjectGetOwnPropertyDescriptor".as_ptr(),
            c"../../src/builtins/builtins-object-gen.cc".as_ptr(),
            1550,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ObjectGetOwnPropertyDescriptor,
        );
        ObjectGetOwnPropertyDescriptorAssembler::generate_object_get_own_property_descriptor_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectGetOwnPropertyDescriptorAssembler {
    pub base: ObjectBuiltinsAssembler,
}

impl ObjectGetOwnPropertyDescriptorAssembler {
    pub unsafe fn generate_object_get_own_property_descriptor_impl(this: *mut Self) {
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_111::JSActualArgumentsCount,
        );
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_111::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1465_VALUE.p() }),
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base, argc));
        let object_input =
            TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, 0));
        let mut key = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, 1));
        // 1. Let obj be ? ToObject(O).
        let object = CodeStubAssembler::to_object_inline(&raw mut (*this).base.base, context, object_input);
        // 2. Let key be ? ToPropertyKey(P).
        key = CodeAssembler::call_builtin_object::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::ToName,
            TNode::<Object>::from_t_node_context(context),
            key,
        );
        // 3. Let desc be ? obj.[[GetOwnProperty]](key).
        let desc = CodeAssembler::call_builtin::<JSReceiver, Object, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::GetOwnPropertyDescriptor,
            TNode::<Object>::from_t_node_context(context),
            object,
            key,
        );
        // 4. Return FromPropertyDescriptor(desc).
        let result = ObjectBuiltinsAssembler::from_property_descriptor_object(
            this as *mut ObjectBuiltinsAssembler,
            context,
            desc,
        );
        CodeStubArguments::pop_and_return(args, TNode::<UnionHeapNumberBigInt>::from_t_node_undefined_union(result));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ObjectBuiltinsAssembler::construct(this as *mut ObjectBuiltinsAssembler, state);
        // ES6 section 19.1.2.7 Object.getOwnPropertyDescriptor ( O, P )
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_111,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // ES6 section 19.1.2.7 Object.getOwnPropertyDescriptor ( O, P )
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_111,
    ) -> TNode<Int32T> {
        // ES6 section 19.1.2.7 Object.getOwnPropertyDescriptor ( O, P )
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ObjectGetOwnPropertyDescriptorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectGetOwnPropertyDescriptorAssembler) {
        ObjectGetOwnPropertyDescriptorAssembler::destroy(this)
    }
}

impl ObjectBuiltinsAssembler {
    /// TODO(v8:11167) remove |context| and |object| once OrderedNameDictionary
    /// supported.
    /// TODO(v8:11167) remove remove |context| and |object| parameters once
    /// OrderedNameDictionary supported.
    pub unsafe fn add_to_dictionary_if(
        this: *mut Self,
        condition: TNode<BoolT>,
        context: TNode<Context>,
        object: TNode<Object>,
        name_dictionary: TNode<HeapObject>,
        name: Handle<Name>,
        value: TNode<Object>,
        bailout: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(condition),
            done,
            GotoHint::None,
        );
        CodeStubAssembler::add_to_dictionary(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                name_dictionary,
                rt::EMPTY.as_ptr(),
            )),
            CodeAssembler::heap_constant_no_hole::<Name>(&raw mut (*this).base.base_code_assembler, name),
            value,
            bailout,
            optional::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
    }

    pub unsafe fn from_property_descriptor(
        this: *mut Self,
        context: TNode<Context>,
        desc: TNode<PropertyDescriptorObject>,
    ) -> TNode<JSObject> {
        rt::object!(
            TypedCodeAssemblerVariable<JSObject>,
            js_descriptor = TypedCodeAssemblerVariable::<JSObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let flags = CodeStubAssembler::load_and_untag_to_word32_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
            offset_of!(PropertyDescriptorObject, flags) as i32,
        );
        let has_flags = CodeAssembler::word32_and(
            &raw mut (*this).base.base_code_assembler,
            flags,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                PropertyDescriptorObject::HAS_MASK,
            ),
        );
        rt::object!(
            if_accessor_desc = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_data_desc = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_generic_desc = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_desc = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(has_flags),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    PropertyDescriptorObject::REGULAR_ACCESSOR_PROPERTY_BITS,
                )),
            )),
            if_accessor_desc,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(has_flags),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    PropertyDescriptorObject::REGULAR_DATA_PROPERTY_BITS,
                )),
            )),
            if_data_desc,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_generic_desc);
        bind!(this, if_accessor_desc);
        TypedCodeAssemblerVariable::<JSObject>::assign(
            js_descriptor,
            Self::construct_accessor_descriptor(
                this,
                context,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                    offset_of!(PropertyDescriptorObject, get) as i32,
                ),
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                    offset_of!(PropertyDescriptorObject, set) as i32,
                ),
                CodeStubAssembler::is_set_word32::<{ BitFieldBool0U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(flags),
                ),
                CodeStubAssembler::is_set_word32::<{ BitFieldBool2U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(flags),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_desc);
        bind!(this, if_data_desc);
        TypedCodeAssemblerVariable::<JSObject>::assign(
            js_descriptor,
            Self::construct_data_descriptor(
                this,
                context,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                    offset_of!(PropertyDescriptorObject, value) as i32,
                ),
                CodeStubAssembler::is_set_word32::<{ BitFieldBool4U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(flags),
                ),
                CodeStubAssembler::is_set_word32::<{ BitFieldBool0U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(flags),
                ),
                CodeStubAssembler::is_set_word32::<{ BitFieldBool2U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(flags),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_desc);
        bind!(this, if_generic_desc);
        {
            let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
            let map =
                <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        TNode::<Context>::from_t_node_native_context(native_context),
                        ContextField::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            // We want to preallocate the slots for value, writable, get, set,
            // enumerable and configurable - a total of 6
            let properties = TNode::<HeapObject>::from_t_node_name_dictionary(
                CodeStubAssembler::allocate_property_dictionary(this as *mut CodeStubAssembler, 6),
            );
            let js_desc = CodeStubAssembler::allocate_js_object_from_map(
                this as *mut CodeStubAssembler,
                map,
                optional::<TNode<HeapObject>>::from_v_ref(properties),
                optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                SlackTrackingMode::NoSlackTracking,
            );
            rt::object!(
                bailout = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            let factory = Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base_code_assembler));
            let value = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                offset_of!(PropertyDescriptorObject, value) as i32,
            );
            Self::add_to_dictionary_if(
                this,
                CodeStubAssembler::is_not_the_hole(
                    this as *mut CodeStubAssembler,
                    value,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_850_VALUE.p() }),
                ),
                context,
                TNode::<Object>::from_t_node_js_object(js_desc),
                properties,
                Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::value_string(
                    factory as *mut FactoryBase<Factory>,
                )),
                value,
                bailout,
            );
            Self::add_to_dictionary_if(
                this,
                CodeStubAssembler::is_set_word32::<{ BitFieldBool5U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(flags),
                ),
                context,
                TNode::<Object>::from_t_node_js_object(js_desc),
                properties,
                Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::writable_string::<Isolate>(
                    factory as *mut FactoryBase<Factory>,
                )),
                TNode::<Object>::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::is_set_word32::<{ BitFieldBool4U32::MASK_BOOL }>(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::from_t_node_int32_t(flags),
                    ),
                )),
                bailout,
            );
            let get = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                offset_of!(PropertyDescriptorObject, get) as i32,
            );
            Self::add_to_dictionary_if(
                this,
                CodeStubAssembler::is_not_the_hole(
                    this as *mut CodeStubAssembler,
                    get,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2002_VALUE.p() }),
                ),
                context,
                TNode::<Object>::from_t_node_js_object(js_desc),
                properties,
                Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::get_string(
                    factory as *mut FactoryBase<Factory>,
                )),
                get,
                bailout,
            );
            let set = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                offset_of!(PropertyDescriptorObject, set) as i32,
            );
            Self::add_to_dictionary_if(
                this,
                CodeStubAssembler::is_not_the_hole(
                    this as *mut CodeStubAssembler,
                    set,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1549_VALUE.p() }),
                ),
                context,
                TNode::<Object>::from_t_node_js_object(js_desc),
                properties,
                Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::set_string_2(
                    factory as *mut FactoryBase<Factory>,
                )),
                set,
                bailout,
            );
            Self::add_to_dictionary_if(
                this,
                CodeStubAssembler::is_set_word32::<{ BitFieldBool1U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(flags),
                ),
                context,
                TNode::<Object>::from_t_node_js_object(js_desc),
                properties,
                Handle::<Name>::from_handle::<InternalizedString>(
                    FactoryBase::<Factory>::enumerable_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                TNode::<Object>::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::is_set_word32::<{ BitFieldBool0U32::MASK_BOOL }>(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::from_t_node_int32_t(flags),
                    ),
                )),
                bailout,
            );
            Self::add_to_dictionary_if(
                this,
                CodeStubAssembler::is_set_word32::<{ BitFieldBool3U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(flags),
                ),
                context,
                TNode::<Object>::from_t_node_js_object(js_desc),
                properties,
                Handle::<Name>::from_handle::<InternalizedString>(
                    FactoryBase::<Factory>::configurable_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                TNode::<Object>::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::is_set_word32::<{ BitFieldBool2U32::MASK_BOOL }>(
                        this as *mut CodeStubAssembler,
                        TNode::<Word32T>::from_t_node_int32_t(flags),
                    ),
                )),
                bailout,
            );
            TypedCodeAssemblerVariable::<JSObject>::assign(js_descriptor, js_desc);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_desc);
            bind!(this, bailout);
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        }
        bind!(this, return_desc);
        TypedCodeAssemblerVariable::<JSObject>::value(js_descriptor)
    }

    pub unsafe fn from_property_descriptor_object(
        this: *mut Self,
        context: TNode<Context>,
        desc: TNode<Object>,
    ) -> TNodeUndefinedJSObject {
        if CodeAssembler::is_undefined_constant(&raw mut (*this).base.base_code_assembler, desc) {
            return TNodeUndefinedJSObject::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            ));
        }
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariableJSObject,
            result = TypedCodeAssemblerVariableJSObject::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_UNDEFINED as u8 },
            >(
                TNodeUndefinedJSObject::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    this as *mut CodeStubAssembler
                )),
                &raw mut (*this).base.base_code_assembler
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                desc,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1627_VALUE.p() }),
            )),
            done,
            GotoHint::None,
        );
        let property_descriptor = <CodeAssemblerCheckedNode<Object, true>>::to_property_descriptor_object_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                desc,
                rt::EMPTY.as_ptr(),
            ),
        );
        TypedCodeAssemblerVariableJSObject::assign(
            result,
            TNodeUndefinedJSObject::from_t_node_js_object(Self::from_property_descriptor(
                this,
                context,
                property_descriptor,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
        TypedCodeAssemblerVariableJSObject::value(result)
    }

    pub unsafe fn from_property_details(
        this: *mut Self,
        context: TNode<Context>,
        raw_value: TNode<Object>,
        details: TNode<Word32T>,
        if_bailout: *mut CodeAssemblerLabel,
    ) -> TNode<JSObject> {
        rt::object!(
            TypedCodeAssemblerVariable<JSObject>,
            js_descriptor = TypedCodeAssemblerVariable::<JSObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_accessor_desc = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_data_desc = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_desc = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::branch_if_accessor_pair(
            this as *mut CodeStubAssembler,
            raw_value,
            if_accessor_desc,
            if_data_desc,
        );
        bind!(this, if_accessor_desc);
        let accessor_pair_value = <CodeAssemblerCheckedNode<Object, true>>::to_accessor_pair_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                raw_value,
                rt::EMPTY.as_ptr(),
            ),
        );
        let getter = cast_2!(
            this,
            CodeStubAssembler::load_accessor_pair_getter(this as *mut CodeStubAssembler, accessor_pair_value)
        );
        let setter = cast_2!(
            this,
            CodeStubAssembler::load_accessor_pair_setter(this as *mut CodeStubAssembler, accessor_pair_value)
        );
        TypedCodeAssemblerVariable::<JSObject>::assign(
            js_descriptor,
            Self::construct_accessor_descriptor(
                this,
                context,
                TNode::<Object>::from_t_node_heap_object(Self::get_accessor_or_undefined(this, getter, if_bailout)),
                TNode::<Object>::from_t_node_heap_object(Self::get_accessor_or_undefined(this, setter, if_bailout)),
                CodeStubAssembler::is_not_set_word32(
                    this as *mut CodeStubAssembler,
                    details,
                    PropertyDetails::ATTRIBUTES_DONT_ENUM_MASK as u32,
                ),
                CodeStubAssembler::is_not_set_word32(
                    this as *mut CodeStubAssembler,
                    details,
                    PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK as u32,
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_desc);
        bind!(this, if_data_desc);
        TypedCodeAssemblerVariable::<JSObject>::assign(
            js_descriptor,
            Self::construct_data_descriptor(
                this,
                context,
                raw_value,
                CodeStubAssembler::is_not_set_word32(
                    this as *mut CodeStubAssembler,
                    details,
                    PropertyDetails::ATTRIBUTES_READ_ONLY_MASK as u32,
                ),
                CodeStubAssembler::is_not_set_word32(
                    this as *mut CodeStubAssembler,
                    details,
                    PropertyDetails::ATTRIBUTES_DONT_ENUM_MASK as u32,
                ),
                CodeStubAssembler::is_not_set_word32(
                    this as *mut CodeStubAssembler,
                    details,
                    PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK as u32,
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_desc);
        bind!(this, return_desc);
        TypedCodeAssemblerVariable::<JSObject>::value(js_descriptor)
    }

    pub unsafe fn get_accessor_or_undefined(
        this: *mut Self,
        accessor: TNode<HeapObject>,
        if_bailout: *mut CodeAssemblerLabel,
    ) -> TNode<HeapObject> {
        rt::object!(
            bind_undefined = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            return_result = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            result = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_heap_object(accessor),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_757_VALUE.p() }),
            )),
            bind_undefined,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<HeapObject>::assign(result, accessor);
        let map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, accessor);
        // TODO(ishell): probe template instantiations cache.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_function_template_info_map(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_map(map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1334_VALUE.p() }),
            )),
            if_bailout,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_result);
        bind!(this, bind_undefined);
        TypedCodeAssemblerVariable::<HeapObject>::assign(
            result,
            TNode::<HeapObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_result);
        bind!(this, return_result);
        TypedCodeAssemblerVariable::<HeapObject>::value(result)
    }
}
