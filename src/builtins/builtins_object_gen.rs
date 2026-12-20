// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-object-gen.cc, src/builtins/builtins-object-gen.h

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::tuple::{tie_with_2_args, tuple_2};
use crate::lib::type_traits::{Call, CallWithRet};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_27, BitField};
use crate::src::base::flags::Flags;
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins::{Builtins, Generate};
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
    SOURCE_LOCATION_IMPL_1060_VALUE, SOURCE_LOCATION_IMPL_1071_VALUE, SOURCE_LOCATION_IMPL_1137_VALUE,
    SOURCE_LOCATION_IMPL_1153_VALUE, SOURCE_LOCATION_IMPL_115_VALUE, SOURCE_LOCATION_IMPL_116_VALUE,
    SOURCE_LOCATION_IMPL_1182_VALUE, SOURCE_LOCATION_IMPL_1196_VALUE, SOURCE_LOCATION_IMPL_1222_VALUE,
    SOURCE_LOCATION_IMPL_1232_VALUE, SOURCE_LOCATION_IMPL_1233_VALUE, SOURCE_LOCATION_IMPL_1247_VALUE,
    SOURCE_LOCATION_IMPL_1262_VALUE, SOURCE_LOCATION_IMPL_1278_VALUE, SOURCE_LOCATION_IMPL_1292_VALUE,
    SOURCE_LOCATION_IMPL_1293_VALUE, SOURCE_LOCATION_IMPL_1298_VALUE, SOURCE_LOCATION_IMPL_1319_VALUE,
    SOURCE_LOCATION_IMPL_1331_VALUE, SOURCE_LOCATION_IMPL_1378_VALUE, SOURCE_LOCATION_IMPL_1384_VALUE,
    SOURCE_LOCATION_IMPL_1398_VALUE, SOURCE_LOCATION_IMPL_1421_VALUE, SOURCE_LOCATION_IMPL_1451_VALUE,
    SOURCE_LOCATION_IMPL_1459_VALUE, SOURCE_LOCATION_IMPL_1462_VALUE, SOURCE_LOCATION_IMPL_1475_VALUE,
    SOURCE_LOCATION_IMPL_1505_VALUE, SOURCE_LOCATION_IMPL_1535_VALUE, SOURCE_LOCATION_IMPL_153_VALUE,
    SOURCE_LOCATION_IMPL_1543_VALUE, SOURCE_LOCATION_IMPL_1546_VALUE, SOURCE_LOCATION_IMPL_1561_VALUE,
    SOURCE_LOCATION_IMPL_1612_VALUE, SOURCE_LOCATION_IMPL_1615_VALUE, SOURCE_LOCATION_IMPL_1625_VALUE,
    SOURCE_LOCATION_IMPL_1626_VALUE, SOURCE_LOCATION_IMPL_1663_VALUE, SOURCE_LOCATION_IMPL_1668_VALUE,
    SOURCE_LOCATION_IMPL_1708_VALUE, SOURCE_LOCATION_IMPL_1745_VALUE, SOURCE_LOCATION_IMPL_177_VALUE,
    SOURCE_LOCATION_IMPL_1812_VALUE, SOURCE_LOCATION_IMPL_1845_VALUE, SOURCE_LOCATION_IMPL_1864_VALUE,
    SOURCE_LOCATION_IMPL_1940_VALUE, SOURCE_LOCATION_IMPL_1944_VALUE, SOURCE_LOCATION_IMPL_1958_VALUE,
    SOURCE_LOCATION_IMPL_195_VALUE, SOURCE_LOCATION_IMPL_1971_VALUE, SOURCE_LOCATION_IMPL_1977_VALUE,
    SOURCE_LOCATION_IMPL_2002_VALUE, SOURCE_LOCATION_IMPL_209_VALUE, SOURCE_LOCATION_IMPL_21_VALUE,
    SOURCE_LOCATION_IMPL_273_VALUE, SOURCE_LOCATION_IMPL_343_VALUE, SOURCE_LOCATION_IMPL_351_VALUE,
    SOURCE_LOCATION_IMPL_359_VALUE, SOURCE_LOCATION_IMPL_4_VALUE, SOURCE_LOCATION_IMPL_56_VALUE,
    SOURCE_LOCATION_IMPL_573_VALUE, SOURCE_LOCATION_IMPL_634_VALUE, SOURCE_LOCATION_IMPL_639_VALUE,
    SOURCE_LOCATION_IMPL_68_VALUE, SOURCE_LOCATION_IMPL_693_VALUE, SOURCE_LOCATION_IMPL_72_VALUE,
    SOURCE_LOCATION_IMPL_731_VALUE, SOURCE_LOCATION_IMPL_736_VALUE, SOURCE_LOCATION_IMPL_739_VALUE,
    SOURCE_LOCATION_IMPL_74_VALUE, SOURCE_LOCATION_IMPL_753_VALUE, SOURCE_LOCATION_IMPL_755_VALUE,
    SOURCE_LOCATION_IMPL_767_VALUE, SOURCE_LOCATION_IMPL_778_VALUE, SOURCE_LOCATION_IMPL_792_VALUE,
    SOURCE_LOCATION_IMPL_804_VALUE, SOURCE_LOCATION_IMPL_829_VALUE, SOURCE_LOCATION_IMPL_846_VALUE,
    SOURCE_LOCATION_IMPL_84_VALUE, SOURCE_LOCATION_IMPL_903_VALUE, SOURCE_LOCATION_IMPL_919_VALUE,
    SOURCE_LOCATION_IMPL_944_VALUE, SOURCE_LOCATION_IMPL_969_VALUE, SOURCE_LOCATION_IMPL_971_VALUE,
    SOURCE_LOCATION_IMPL_982_VALUE, SOURCE_LOCATION_IMPL_983_VALUE,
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
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_28, ArrayIncludesHoleyDoublesDescriptorParameterIndices_29,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_39, ArrayIncludesHoleyDoublesDescriptorParameterIndices_45,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_61, CompareBaselineDescriptorParameterIndices,
    CompareDescriptorParameterIndices, CompareWithFeedbackDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3,
    MachineRepresentationOf, MachineTypeOf_2, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_STRING, TNode, TNodeFixedArrayBase, Uint32T, UintPtrT, Word32T,
};
use crate::src::common::globals::{BranchHint, GotoHint, SYSTEM_POINTER_SIZE_LOG2};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType,
    CodeAssemblerState, CodeAssemblerVariable, MessageWithSourceLocation, TypedCodeAssemblerVariable, cast, cast_4,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::NameDictionary;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncGeneratorObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::js_objects::{
    JSAccessorPropertyDescriptor, JSDataPropertyDescriptor, JSIteratorResult, JSObject, JSPrimitiveWrapper, JSReceiver,
};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::property_details::{
    DONT_ENUM, INVALID_ENUM_CACHE_SENTINEL, PropertyAttributes, PropertyDetails, PropertyKind,
};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::transitions::{SideStepTransition, SideStepTransitionKind, TransitionArray};
use crate::src::objects::type_hints::StringAddFlags;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, MaybeObject, Union};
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
        CodeStubAssembler::decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND }>(
            &raw mut (*this).base.base,
            TNode::from_t_node_uint32_t(details),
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
            CodeAssembler::call_builtin_with_2_args::<Object, _, _>(
                &raw mut (*this).base.base_code_assembler,
                builtin,
                TNode::from_t_node_context(context),
                CodeAssembler::call_builtin_with_2_args::<Object, _, _>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin,
                    TNode::from_t_node_context(context),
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
        let map = cast!(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                TNode::from_t_node_native_context(native_context),
                ContextField::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX as i32
            ),
            Map
        );
        let js_desc = CodeStubAssembler::allocate_js_object_from_map(
            this as *mut CodeStubAssembler,
            map,
            optional::from_nullopt_t(NULLOPT),
            optional::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_js_object(js_desc),
            JSAccessorPropertyDescriptor::GET_OFFSET as i32,
            getter,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_js_object(js_desc),
            JSAccessorPropertyDescriptor::SET_OFFSET as i32,
            setter,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_js_object(js_desc),
            JSAccessorPropertyDescriptor::ENUMERABLE_OFFSET as i32,
            CodeStubAssembler::select_boolean_constant(this as *mut CodeStubAssembler, enumerable),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_js_object(js_desc),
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
        let map = cast!(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                TNode::from_t_node_native_context(native_context),
                ContextField::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX as i32
            ),
            Map
        );
        let js_desc = CodeStubAssembler::allocate_js_object_from_map(
            this as *mut CodeStubAssembler,
            map,
            optional::from_nullopt_t(NULLOPT),
            optional::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_js_object(js_desc),
            JSDataPropertyDescriptor::VALUE_OFFSET as i32,
            value,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_js_object(js_desc),
            JSDataPropertyDescriptor::WRITABLE_OFFSET as i32,
            CodeStubAssembler::select_boolean_constant(this as *mut CodeStubAssembler, writable),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_js_object(js_desc),
            JSDataPropertyDescriptor::ENUMERABLE_OFFSET as i32,
            CodeStubAssembler::select_boolean_constant(this as *mut CodeStubAssembler, enumerable),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_js_object(js_desc),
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
            { BitField::<PropertyAttributes, 2, 3, u32>::MASK_PROPERTY_ATTRIBUTES },
        >(&raw mut (*this).base.base, TNode::from_t_node_uint32_t(details));
        CodeStubAssembler::is_not_set_word32(
            &raw mut (*this).base.base,
            TNode::from_t_node_uint32_t(attributes),
            DONT_ENUM,
        )
    }

    pub unsafe fn is_property_kind_accessor(this: *mut Self, kind: TNode<Uint32T>) -> TNode<BoolT> {
        CodeAssembler::word32_equal_word32_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_uint32_t(kind),
            TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base.base_code_assembler,
                PropertyKind::Accessor as i32,
            )),
        )
    }

    pub unsafe fn is_property_kind_data(this: *mut Self, kind: TNode<Uint32T>) -> TNode<BoolT> {
        CodeAssembler::word32_equal_word32_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_uint32_t(kind),
            TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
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
        let map = CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::from_t_node_js_receiver(receiver));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_js_object_map(&raw mut (*this).base.base, map)),
            if_call_runtime,
            GotoHint::None,
        );
        CodeStubAssembler::goto_if_map_has_slow_properties(&raw mut (*this).base.base, map, if_call_runtime);
        let object = cast!(&raw mut (*this).base.base.base_code_assembler, receiver, JSObject);
        let elements = CodeStubAssembler::load_elements(&raw mut (*this).base.base, object);
        // If the object has elements, we treat it as slow case.
        // So, we go to runtime call.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_empty_fixed_array(
                &raw mut (*this).base.base,
                TNode::from_t_node_fixed_array_base(elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1247_VALUE.p() }),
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
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, TNode::from_t_node_js_array(result));
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_no_properties);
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
            TNode::from_t_node_js_array(empty_array),
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_call_runtime_with_fast_path);
        // In slow case, we simply call runtime.
        if matches!(collect_type, CollectType::Entries) {
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_with_arg_2::<Object, _>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectEntries,
                    TNode::from_t_node_context(context),
                    object,
                ),
            );
        } else {
            rt::dcheck!(matches!(collect_type, CollectType::Values));
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_with_arg_2::<Object, _>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectValues,
                    TNode::from_t_node_context(context),
                    object,
                ),
            );
        }
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_call_runtime);
        // In slow case, we simply call runtime.
        if matches!(collect_type, CollectType::Entries) {
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_with_arg_2::<Object, _>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectEntriesSkipFastPath,
                    TNode::from_t_node_context(context),
                    receiver,
                ),
            );
        } else {
            rt::dcheck!(matches!(collect_type, CollectType::Values));
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_with_arg_2::<Object, _>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectValuesSkipFastPath,
                    TNode::from_t_node_context(context),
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
        let map = CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::from_t_node_js_object(object));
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
            TNode::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word_from_word32::<
                i32,
                0,
                10,
                u32,
                { BIT_FIELD_SHIFT_0 },
                { <BitField<i32, 0, 10>>::MASK_I32 },
            >(
                &raw mut (*this).base.base, TNode::from_t_node_uint32_t(bit_field3)
            )),
        );
        let has_enum_cache = CodeAssembler::word_not_equal(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_int_ptr_t(object_enum_length),
            TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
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
            TNode::from_t_node(has_enum_cache),
            if_has_enum_cache,
            if_call_runtime_with_fast_path,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_has_enum_cache);
        {
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word_equal(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::from_t_node_int_ptr_t(object_enum_length),
                    TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        0,
                    )),
                )),
                if_no_properties,
                GotoHint::None,
            );
            let values_or_entries = cast!(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::allocate_fixed_array_int_ptr_t(
                    &raw mut (*this).base.base,
                    ElementsKind::PACKED_ELEMENTS,
                    object_enum_length,
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    optional::from_nullopt_t(NULLOPT)
                ),
                FixedArray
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
                    initializer_list::of(&[
                        var_descriptor_number as *mut CodeAssemblerVariable,
                        var_result_index as *mut CodeAssemblerVariable
                    ]),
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
                TNode::from_t_node(CodeAssembler::int_ptr_equal(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(
                        var_descriptor_number,
                    )),
                    TNode::from_t_node_int_ptr_t(object_enum_length),
                )),
                after_loop,
                loop_,
                BranchHint::None,
            );
            // We dont use build_fast_loop.
            // Instead, we use hand-written loop
            // because of we need to use 'continue' functionality.
            CodeStubAssembler::bind(&raw mut (*this).base.base, loop_);
            {
                // Currently, we will not invoke getters,
                // so, map will not be changed.
                let descriptor_entry = TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_descriptor_number);
                let next_key = CodeStubAssembler::load_key_by_descriptor_entry(
                    &raw mut (*this).base.base,
                    descriptors,
                    descriptor_entry,
                );
                // Skip Symbols.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsSymbol(
                        &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                        TNode::from_t_node_name(next_key),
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
                    TNode::from_t_node(Self::is_property_kind_accessor(this, kind)),
                    if_call_runtime_with_fast_path,
                    GotoHint::None,
                );
                // If desc is not undefined and desc.[[Enumerable]] is true, then skip to
                // the next descriptor.
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::from_t_node(Self::is_property_enumerable(this, details)),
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
                            TNode::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                                &raw mut (*this).base.base,
                                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_descriptor_number),
                            )),
                        ),
                    );
                // Let value be ? Get(O, key).
                CodeStubAssembler::load_property_from_fast_object_t_node(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_js_object(object),
                    map,
                    descriptors,
                    descriptor_name_index,
                    details,
                    var_property_value,
                );
                // If kind is "value", append value to properties.
                let mut value = TypedCodeAssemblerVariable::<Object>::value_object(var_property_value);
                if matches!(collect_type, CollectType::Entries) {
                    // Let entry be create_array_from_list(« key, value »).
                    let mut array = TNode::<JSArray>::new();
                    let mut elements = TNode::<FixedArrayBase>::new();
                    let mut t = CodeStubAssembler::allocate_uninitialized_js_array_with_elements(
                        &raw mut (*this).base.base,
                        ElementsKind::PACKED_ELEMENTS,
                        array_map,
                        CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 2),
                        optional::from_nullopt_t(NULLOPT),
                        CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 2),
                        <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                        JSArray::HEADER_SIZE,
                    );
                    tuple_2::<*mut TNode<JSArray>, *mut TNode<FixedArrayBase>>::assign_pair(
                        &mut tie_with_2_args::<_, _, tuple_2<*mut TNode<JSArray>, *mut TNode<FixedArrayBase>>>(
                            &raw mut array,
                            &raw mut elements,
                        ),
                        &raw mut t,
                    );
                    CodeStubAssembler::store_fixed_array_element_object(
                        &raw mut (*this).base.base,
                        cast!(&raw mut (*this).base.base.base_code_assembler, elements, FixedArray),
                        0,
                        TNode::from_t_node_name(next_key),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                        CheckBounds::Always,
                    );
                    CodeStubAssembler::store_fixed_array_element_object(
                        &raw mut (*this).base.base,
                        cast!(&raw mut (*this).base.base.base_code_assembler, elements, FixedArray),
                        1,
                        value,
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                        CheckBounds::Always,
                    );
                    value = TNode::<Object>::from_t_node_js_array(array);
                }
                CodeStubAssembler::store_fixed_array_element_t_node_object(
                    &raw mut (*this).base.base,
                    values_or_entries,
                    TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_result_index),
                    value,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    0,
                    CheckBounds::Always,
                );
                CodeStubAssembler::increment(&raw mut (*this).base.base, var_result_index, 1);
                CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, next_descriptor);
                CodeStubAssembler::bind(&raw mut (*this).base.base, next_descriptor);
                CodeStubAssembler::increment(&raw mut (*this).base.base, var_descriptor_number, 1);
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::from_t_node(CodeAssembler::int_ptr_equal(
                        &raw mut (*this).base.base.base_code_assembler,
                        TNode::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(
                            var_result_index,
                        )),
                        TNode::from_t_node_int_ptr_t(object_enum_length),
                    )),
                    after_loop,
                    loop_,
                    BranchHint::None,
                );
            }
            CodeStubAssembler::bind(&raw mut (*this).base.base, after_loop);
            Self::finalize_values_or_entries_js_array(
                this,
                context,
                values_or_entries,
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_result_index),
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
            TNode::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(size),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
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
            TNode::from_t_node_fixed_array(result),
            CodeStubAssembler::smi_tag(&raw mut (*this).base.base, size),
            optional::from_nullopt_t(NULLOPT),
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1708_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_969_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1421_VALUE.p() }),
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
        // Smi receivers do not have own properties, just perform ToPrimitive on the
        // key.
        rt::object!(
            if_objectisnotsmi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::from_t_node_object(object),
            )),
            to_primitive,
            if_objectisnotsmi,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_objectisnotsmi);
        let heap_object = cast!(&raw mut (*this).base.base.base_code_assembler, object, HeapObject);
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
            CodeStubAssembler::bind(&raw mut (*this).base.base, if_unique_name);
            CodeStubAssembler::try_has_own_property(
                &raw mut (*this).base.base,
                heap_object,
                map,
                TNode::from_t_node_uint16_t(instance_type),
                TypedCodeAssemblerVariable::value(var_unique),
                return_true,
                return_false,
                call_runtime,
            );
            CodeStubAssembler::bind(&raw mut (*this).base.base, if_index);
            CodeStubAssembler::try_lookup_element(
                &raw mut (*this).base.base,
                heap_object,
                map,
                TNode::from_t_node_uint16_t(instance_type),
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_index),
                return_true,
                return_false,
                return_false,
                call_runtime,
            );
            CodeStubAssembler::bind(&raw mut (*this).base.base, if_notunique_name);
            {
                rt::object!(
                    not_in_string_table = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeStubAssembler::try_internalize_string(
                    &raw mut (*this).base.base,
                    cast!(&raw mut (*this).base.base.base_code_assembler, key, String),
                    if_index,
                    var_index,
                    if_unique_name,
                    var_unique,
                    not_in_string_table,
                    call_runtime,
                );
                CodeStubAssembler::bind(&raw mut (*this).base.base, not_in_string_table);
                // If the string was not found in the string table, then no regular
                // object can have a property with that name, so return |false|.
                // "Special API objects" with interceptors must take the slow path.
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::from_t_node(CodeStubAssembler::is_special_receiver_instance_type(
                        &raw mut (*this).base.base,
                        TNode::from_t_node_uint16_t(instance_type),
                    )),
                    call_runtime,
                    return_false,
                    BranchHint::None,
                );
            }
        }
        CodeStubAssembler::bind(&raw mut (*this).base.base, to_primitive);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsNumber(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                key,
            )),
            return_false,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_name(
                &raw mut (*this).base.base,
                cast!(&raw mut (*this).base.base.base_code_assembler, key, HeapObject),
            )),
            return_false,
            call_runtime,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_true);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_true_read_only(CodeStubAssembler::true_constant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_false);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_false_read_only(CodeStubAssembler::false_constant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, call_runtime);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_runtime_with_2_args::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::ObjectHasOwnProperty,
                TNode::from_t_node_context(context),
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
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            TNode::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109::JSActualArgumentsCount,
            )),
        );
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base, argc));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_778_VALUE.p() }),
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
            TNode::from_t_node(CodeAssembler::uint_ptr_less_than_or_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node_int_ptr_t(args_length),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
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
                TNode::from_t_node(CodeStubAssembler::is_null_or_undefined(&raw mut (*this).base.base, source)),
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
            let from_map =
                CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::from_t_node_js_receiver(from));
            // For the fast case we want the source to be a JSObject.
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_js_object_map(&raw mut (*this).base.base, from_map)),
                slow_path,
                GotoHint::None,
            );
            let to_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::from_t_node_js_receiver(to));
            // Chances that the fast cloning is possible is very low in case source
            // and target maps belong to different native contexts (the only case
            // it'd work is if the |from| object doesn't have enumerable properties)
            // or if one of them is a remote JS object.
            // TODO(olivf): Re-Evaluate this once we have a representation for "no
            // enumerable properties" state in an Object.assign sidestep transition.
            let to_meta_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::from_t_node_map(to_map));
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_map(CodeStubAssembler::load_map(
                        &raw mut (*this).base.base,
                        TNode::from_t_node_map(from_map),
                    )),
                    TNode::from_t_node_map(to_meta_map),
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
                TNode::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_map(to_map),
                    TNode::from_t_node_map(empty_object_literal_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_903_VALUE.p() }),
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
                TNode::from_t_node(CodeAssembler::int_ptr_equal(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::from_t_node_int_ptr_t(from_inst_size),
                    TNode::from_t_node_int_ptr_t(to_inst_size),
                )),
                slow_path,
                GotoHint::None,
            );
            // Both source and target should be in fastmode, not a prototype and not
            // deprecated.
            let field3_exclusion_mask = <BitField<bool, 21, 1>>::MASK_BOOL
                | <BitField<bool, 24, 1>>::MASK_BOOL
                | <BitField<bool, 20, 1>>::MASK_BOOL;
            // Ensure the target is empty and extensible and has none of the exclusion
            // bits set.
            let target_field3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, to_map);
            let field3_descriptors_and_extensible_mask = CodeAssembler::uint32_constant(
                &raw mut (*this).base.base.base_code_assembler,
                <BitField<i32, 10, 10>>::MASK_I32
                    | <BitField<bool, 27, 1>>::MASK_BOOL
                    | (<BitField<bool, 21, 1>>::MASK_BOOL
                        | <BitField<bool, 24, 1>>::MASK_BOOL
                        | <BitField<bool, 20, 1>>::MASK_BOOL),
            );
            // If the masked field3 equals the extensible bit, then the number of
            // descriptors was 0 -- which is what we need here.
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        <BitField<bool, 27, 1>>::encode::<{ BIT_FIELD_SHIFT_27 }>(true),
                    )),
                    TNode::from_t_node_uint32_t(CodeAssembler::word32_and_uint32_t(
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
                TNode::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        0,
                    )),
                    TNode::from_t_node_uint32_t(CodeAssembler::word32_and_uint32_t(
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
                TNode::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_fixed_array_base(CodeStubAssembler::load_elements(
                        &raw mut (*this).base.base,
                        cast!(&raw mut (*this).base.base.base_code_assembler, to, JSObject),
                    )),
                    TNode::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                        &raw mut (*this).base.base,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_792_VALUE.p() }),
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
                TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_object(properties),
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
                TNode::from_t_node_map(from_map),
                offset_of!(Map, transitions_or_prototype_info) as i32,
            );
            let maybe_transitions2 = CodeStubAssembler::get_heap_object_if_strong(
                &raw mut (*this).base.base,
                maybe_transitions,
                runtime_map_lookup,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_transition_array_map(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_map(CodeStubAssembler::load_map(&raw mut (*this).base.base, maybe_transitions2)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1298_VALUE.p() }),
                )),
                runtime_map_lookup,
                GotoHint::None,
            );
            let transitions = cast!(&raw mut (*this).base.base.base_code_assembler, maybe_transitions2, WeakFixedArray);
            let side_step_transitions = cast!(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_weak_fixed_array_element(
                    &raw mut (*this).base.base,
                    transitions,
                    CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        TransitionArray::SIDE_STEP_TRANSITIONS_INDEX as isize
                    ),
                    0
                ),
                Object
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_object(side_step_transitions),
                )),
                runtime_map_lookup,
                GotoHint::None,
            );
            let maybe_target_map = CodeStubAssembler::load_weak_fixed_array_element(
                &raw mut (*this).base.base,
                cast!(&raw mut (*this).base.base.base_code_assembler, side_step_transitions, WeakFixedArray),
                CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    SideStepTransition::index_of(SideStepTransitionKind::ObjectAssign) as isize,
                ),
                0,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_maybe_object(maybe_target_map),
                    TNode::from_t_node_smi(CodeAssembler::smi_constant_smi(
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
                TNode::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_maybe_object(maybe_target_map),
                    TNode::from_t_node_smi(CodeAssembler::smi_constant_smi(
                        &raw mut (*this).base.base.base_code_assembler,
                        SideStepTransition::EMPTY,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_767_VALUE.p() }),
                )),
                runtime_map_lookup,
                GotoHint::None,
            );
            let target_map = cast!(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                    &raw mut (*this).base.base,
                    maybe_target_map,
                    runtime_map_lookup
                ),
                Map
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_deprecated_map(&raw mut (*this).base.base, target_map)),
                runtime_map_lookup,
                GotoHint::None,
            );
            let maybe_validity_cell = CodeStubAssembler::load_weak_fixed_array_element(
                &raw mut (*this).base.base,
                cast!(&raw mut (*this).base.base.base_code_assembler, side_step_transitions, WeakFixedArray),
                CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    SideStepTransition::index_of(SideStepTransitionKind::ObjectAssignValidityCell) as isize,
                ),
                0,
            );
            let validity_cell = cast!(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                    &raw mut (*this).base.base,
                    maybe_validity_cell,
                    runtime_map_lookup
                ),
                Cell
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_heap_object_union_heap_object(
                        TorqueGeneratedExportedMacrosAssembler::LoadCellMaybeValue(
                            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                            validity_cell,
                        ),
                    ),
                    TNode::from_t_node_maybe_object(CodeStubAssembler::prototype_chain_invalid_constant(
                        &raw mut (*this).base.base,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1278_VALUE.p() }),
                )),
                runtime_map_lookup,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::assign(clone_map, target_map);
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, continue_fast_path);
            CodeStubAssembler::bind(&raw mut (*this).base.base, runtime_map_lookup);
            let maybe_clone_map = cast!(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_with_2_args_2::<Object, _, _>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ObjectAssignTryFastcase,
                    TNode::from_t_node_context(context),
                    from,
                    to
                ),
                HeapObject
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_heap_object(maybe_clone_map),
                    TNode::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                        &raw mut (*this).base.base,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1292_VALUE.p() }),
                )),
                slow_path,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_heap_object(maybe_clone_map),
                    TNode::from_t_node_true_read_only(CodeStubAssembler::true_constant(&raw mut (*this).base.base)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1663_VALUE.p() }),
                )),
                done_fast_path,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::assign(
                clone_map,
                cast!(&raw mut (*this).base.base.base_code_assembler, maybe_clone_map, Map),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, continue_fast_path);
            CodeStubAssembler::bind(&raw mut (*this).base.base, continue_fast_path);
            // target_is_new
            CodeStubAssembler::fast_clone_js_object(
                &raw mut (*this).base.base,
                TNode::from_t_node_js_receiver(from),
                from_map,
                TypedCodeAssemblerVariable::value(clone_map),
                {
                    let to = &raw mut to;
                    move |map: TNode<Map>,
                          properties: TNode<Union<FixedArray, PropertyArray>>,
                          elements: TNode<FixedArray>|
                          -> TNode<JSReceiver> {
                        CodeStubAssembler::store_map(
                            &raw mut (*this).base.base,
                            TNode::from_t_node_js_receiver(*to),
                            TypedCodeAssemblerVariable::value(clone_map),
                        );
                        TorqueGeneratedExportedMacrosAssembler::StoreJSReceiverPropertiesOrHash(
                            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                            *to,
                            TNodeFixedArrayBase::from_t_node_fixed_array_union_fixed_array(properties),
                        );
                        TorqueGeneratedExportedMacrosAssembler::StoreJSObjectElements(
                            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                            cast!(&raw mut (*this).base.base.base_code_assembler, *to, JSObject),
                            TNode::from_t_node_fixed_array(elements),
                        );
                        *to
                    }
                },
                false,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done_fast_path);
            CodeStubAssembler::bind(&raw mut (*this).base.base, done_fast_path);
            // If the fast path above succeeded we must skip assigning the first source
            // object in the generic implementation below.
            TypedCodeAssemblerVariable::assign(
                slow_path_index,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 2),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeAssembler::int_ptr_greater_than(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::from_t_node_int_ptr_t(args_length),
                    TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        2,
                    )),
                )),
                slow_path,
                done,
                BranchHint::None,
            );
        }
        CodeStubAssembler::bind(&raw mut (*this).base.base, slow_path);
        // 3. Let sources be the List of argument values starting with the
        //    second argument.
        // 4. For each element nextSource of sources, in ascending index order,
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<JSAny>>);
            function::<*const __policy_storage, *mut TNode<JSAny>>::construct(
                t.p(),
                GenerateObjectAssignImplClosure { this_: this, context, to },
            );
            CodeStubArguments::for_each(
                args,
                t.live(),
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(slow_path_index),
                TNode::new(),
            );
        }
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        // 5. Return to.
        CodeStubAssembler::bind(&raw mut (*this).base.base, done);
        CodeStubArguments::pop_and_return(args, TNode::from_t_node_js_receiver(to));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectBuiltinsAssembler::destroy(this as *mut ObjectBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateObjectAssignImplClosure {
    pub this_: *mut ObjectAssignAssembler,
    pub context: TNode<Context>,
    pub to: TNode<JSReceiver>,
}

impl GenerateObjectAssignImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, next_source: TNode<Object>) {
        CodeAssembler::call_builtin_with_2_args::<Object, _, _>(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            builtin::SetDataProperties,
            TNode::from_t_node_context((*this).context),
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
        CodeAssembler::parameter::<Context>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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

rt::forward!(GenerateObjectAssignImplClosure as CallWithRet<TNode<Object>>: call(this: *const Self, next_source: TNode<Object>) = Self::call);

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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1864_VALUE.p() }),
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
            TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::from_t_node_object(object),
            )),
            if_slow,
            GotoHint::None,
        );
        let object_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            cast!(&raw mut (*this).base.base.base_code_assembler, object, HeapObject),
        );
        let object_bit_field3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, object_map);
        let object_enum_length = CodeStubAssembler::decode_word_from_word32::<
            i32,
            0,
            10,
            u32,
            { BIT_FIELD_SHIFT_0 },
            { <BitField<i32, 0, 10>>::MASK_I32 },
        >(&raw mut (*this).base.base, TNode::from_t_node_uint32_t(object_bit_field3));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node_uint_ptr_t(object_enum_length),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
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
            cast!(&raw mut (*this).base.base.base_code_assembler, object, JSObject),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_empty_fixed_array(
                &raw mut (*this).base.base,
                TNode::from_t_node_fixed_array_base(object_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_944_VALUE.p() }),
            )),
            if_empty_elements,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_empty_slow_element_dictionary(
                &raw mut (*this).base.base,
                TNode::from_t_node_fixed_array_base(object_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1745_VALUE.p() }),
            )),
            if_empty_elements,
            if_slow,
            BranchHint::None,
        );
        // Check whether there are enumerable properties.
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_empty_elements);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node_uint_ptr_t(object_enum_length),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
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
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_fast);
        // The {object} has a usable enum cache, use that.
        let object_descriptors = CodeStubAssembler::load_map_descriptors(&raw mut (*this).base.base, object_map);
        let object_enum_cache = CodeStubAssembler::load_object_field_as::<EnumCache, MachineTypeOf_2<EnumCache>>(
            &raw mut (*this).base.base,
            TNode::from_t_node_descriptor_array(object_descriptors),
            offset_of!(DescriptorArray, enum_cache) as i32,
        );
        let object_enum_keys = CodeStubAssembler::load_object_field_as::<FixedArrayBase, MachineTypeOf_2<FixedArrayBase>>(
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
            TNode::from_t_node_uint_ptr_t(object_enum_length),
        );
        let array_length = CodeStubAssembler::smi_tag(&raw mut (*this).base.base, object_enum_length_intptr);
        let mut t = CodeStubAssembler::allocate_uninitialized_js_array_with_elements(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            array_map,
            array_length,
            optional::from_nullopt_t(NULLOPT),
            object_enum_length_intptr,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            JSArray::HEADER_SIZE,
        );
        tuple_2::<*mut TNode<JSArray>, *mut TNode<FixedArrayBase>>::assign_pair(
            &mut tie_with_2_args::<_, _, tuple_2<*mut TNode<JSArray>, *mut TNode<FixedArrayBase>>>(
                &raw mut array,
                &raw mut elements,
            ),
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
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, TNode::from_t_node_js_array(array));
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_empty);
        // The {object} doesn't have any enumerable keys.
        TypedCodeAssemblerVariable::assign(
            var_length,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
        );
        TypedCodeAssemblerVariable::assign(
            var_elements,
            TNode::<FixedArrayBase>::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_join);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_slow);
        // Let the runtime compute the elements.
        let mut elements = cast!(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_runtime_with_arg::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::ObjectKeys,
                TNode::from_t_node_context(context),
                object
            ),
            FixedArray
        );
        TypedCodeAssemblerVariable::assign(
            var_length,
            CodeStubAssembler::convert_uint32_t_uint32_t_smi(
                &raw mut (*this).base.base,
                CodeStubAssembler::load_object_field_as_2::<Uint32T>(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_fixed_array(elements),
                    offset_of!(FixedArray, base.base.length) as i32,
                ),
            ),
        );
        TypedCodeAssemblerVariable::assign(var_elements, TNode::<FixedArrayBase>::from_t_node_fixed_array(elements));
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_join);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_join);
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
            TypedCodeAssemblerVariable::value(var_elements),
            TypedCodeAssemblerVariable::<Smi>::value_smi(var_length),
            optional::from_nullopt_t(NULLOPT),
            JSArray::HEADER_SIZE,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, TNode::from_t_node_js_array(array));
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
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-object.keys
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1543_VALUE.p() }),
        );
        let new_target = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_755_VALUE.p() }),
        );
        let object = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_115_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_971_VALUE.p() }),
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
            TNode::from_t_node(CodeStubAssembler::is_null_or_undefined(&raw mut (*this).base.base, object)),
            undefined_or_null,
            not_undefined_nor_null,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, undefined_or_null);
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::UndefinedOrNullToObject,
            ptr::null(),
            ptr::null(),
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, not_undefined_nor_null);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_js_builtin(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::ObjectPrototypeHasOwnProperty,
                context,
                target,
                optional::from_value_ref(new_target),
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
    ) -> TNode<T> {
        // https://github.com/tc39/proposal-accessible-object-hasownproperty
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_829_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_56::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1153_VALUE.p() }),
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
            TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::from_t_node_object(object),
            )),
            if_slow,
            GotoHint::None,
        );
        let object_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            cast!(&raw mut (*this).base.base.base_code_assembler, object, HeapObject),
        );
        let instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, object_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_custom_elements_receiver_instance_type(
                &raw mut (*this).base.base,
                TNode::from_t_node_uint16_t(instance_type),
            )),
            if_slow,
            GotoHint::None,
        );
        let object_elements = CodeStubAssembler::load_elements(
            &raw mut (*this).base.base,
            cast!(&raw mut (*this).base.base.base_code_assembler, object, JSObject),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_empty_fixed_array(
                &raw mut (*this).base.base,
                TNode::from_t_node_fixed_array_base(object_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1071_VALUE.p() }),
            )),
            if_empty_elements,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_empty_slow_element_dictionary(
                &raw mut (*this).base.base,
                TNode::from_t_node_fixed_array_base(object_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_634_VALUE.p() }),
            )),
            if_empty_elements,
            if_slow,
            BranchHint::None,
        );
        // Check if the {object} has a usable enum cache.
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_empty_elements);
        let object_bit_field3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, object_map);
        let object_enum_length = CodeStubAssembler::decode_word_from_word32::<
            i32,
            0,
            10,
            u32,
            { BIT_FIELD_SHIFT_0 },
            { <BitField<i32, 0, 10>>::MASK_I32 },
        >(&raw mut (*this).base.base, TNode::from_t_node_uint32_t(object_bit_field3));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node_uint_ptr_t(object_enum_length),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    INVALID_ENUM_CACHE_SENTINEL as isize,
                )),
            )),
            try_fast,
            GotoHint::None,
        );
        // Check whether all own properties are enumerable.
        let number_descriptors = CodeStubAssembler::decode_word_from_word32::<
            i32,
            10,
            10,
            u32,
            { BIT_FIELD_SHIFT_10 },
            { <BitField<i32, 10, 10>>::MASK_I32 },
        >(&raw mut (*this).base.base, TNode::from_t_node_uint32_t(object_bit_field3));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node_uint_ptr_t(object_enum_length),
                TNode::from_t_node_uint_ptr_t(number_descriptors),
            )),
            if_slow,
            GotoHint::None,
        );
        // Check whether there are enumerable properties.
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node_uint_ptr_t(object_enum_length),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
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
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_fast);
        // The {object} has a usable enum cache and all own properties are
        // enumerable, use that.
        let object_descriptors = CodeStubAssembler::load_map_descriptors(&raw mut (*this).base.base, object_map);
        let object_enum_cache = CodeStubAssembler::load_object_field_as::<EnumCache, MachineTypeOf_2<EnumCache>>(
            &raw mut (*this).base.base,
            TNode::from_t_node_descriptor_array(object_descriptors),
            offset_of!(DescriptorArray, enum_cache) as i32,
        );
        let object_enum_keys = CodeStubAssembler::load_object_field_as::<FixedArrayBase, MachineTypeOf_2<FixedArrayBase>>(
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
            TNode::from_t_node_uint_ptr_t(object_enum_length),
        );
        let array_length = CodeStubAssembler::smi_tag(&raw mut (*this).base.base, object_enum_length_intptr);
        let mut t = CodeStubAssembler::allocate_uninitialized_js_array_with_elements(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            array_map,
            array_length,
            optional::from_nullopt_t(NULLOPT),
            object_enum_length_intptr,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            JSArray::HEADER_SIZE,
        );
        tuple_2::<*mut TNode<JSArray>, *mut TNode<FixedArrayBase>>::assign_pair(
            &mut tie_with_2_args::<_, _, tuple_2<*mut TNode<JSArray>, *mut TNode<FixedArrayBase>>>(
                &raw mut array,
                &raw mut elements,
            ),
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
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, TNode::from_t_node_js_array(array));
        CodeStubAssembler::bind(&raw mut (*this).base.base, try_fast);
        // Let the runtime compute the elements and try initializing enum cache.
        let mut elements = cast!(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_runtime_with_arg::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::ObjectGetOwnPropertyNamesTryFast,
                TNode::from_t_node_context(context),
                object
            ),
            FixedArray
        );
        TypedCodeAssemblerVariable::assign(
            var_length,
            CodeStubAssembler::convert_uint32_t_uint32_t_smi(
                &raw mut (*this).base.base,
                CodeStubAssembler::load_object_field_as_2::<Uint32T>(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_fixed_array(elements),
                    offset_of!(FixedArray, base.base.length) as i32,
                ),
            ),
        );
        TypedCodeAssemblerVariable::assign(var_elements, TNode::<FixedArrayBase>::from_t_node_fixed_array(elements));
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_join);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_empty);
        // The {object} doesn't have any enumerable keys.
        TypedCodeAssemblerVariable::assign(
            var_length,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
        );
        TypedCodeAssemblerVariable::assign(
            var_elements,
            TNode::<FixedArrayBase>::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_join);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_slow);
        // Let the runtime compute the elements.
        let mut elements = cast!(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_runtime_with_arg::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::ObjectGetOwnPropertyNames,
                TNode::from_t_node_context(context),
                object
            ),
            FixedArray
        );
        TypedCodeAssemblerVariable::assign(
            var_length,
            CodeStubAssembler::convert_uint32_t_uint32_t_smi(
                &raw mut (*this).base.base,
                CodeStubAssembler::load_object_field_as_2::<Uint32T>(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_fixed_array(elements),
                    offset_of!(FixedArray, base.base.length) as i32,
                ),
            ),
        );
        TypedCodeAssemblerVariable::assign(var_elements, TNode::<FixedArrayBase>::from_t_node_fixed_array(elements));
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_join);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_join);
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
            TypedCodeAssemblerVariable::value(var_elements),
            TypedCodeAssemblerVariable::<Smi>::value_smi(var_length),
            optional::from_nullopt_t(NULLOPT),
            JSArray::HEADER_SIZE,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, TNode::from_t_node_js_array(array));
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
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            TNode::from_t_node_js_object(object),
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
            TNode::from_t_node_js_object(object),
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1319_VALUE.p() }),
        );
        let value = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1137_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1293_VALUE.p() }),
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
            TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::from_t_node_object(value),
            )),
            if_valueisnotreceiver,
            GotoHint::None,
        );
        let value_heap_object = cast!(&raw mut (*this).base.base.base_code_assembler, value, HeapObject);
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
            TNode::from_t_node(CodeStubAssembler::is_null(
                &raw mut (*this).base.base,
                receiver,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_982_VALUE.p() }),
            )),
            if_receiverisnullorundefined,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_undefined(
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
            TNode::from_t_node_boolean(CodeStubAssembler::has_in_prototype_chain(
                &raw mut (*this).base.base,
                context,
                value_heap_object,
                receiver,
            )),
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_receiverisnullorundefined);
        // If {value} is a primitive HeapObject, we need to return
        // false instead of throwing an exception per order of the
        // steps in the specification, so check that first here.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::js_any_is_not_primitive(
                &raw mut (*this).base.base,
                value_heap_object,
            )),
            if_valueisnotreceiver,
            GotoHint::None,
        );
        // Simulate the ToObject invocation on {receiver}.
        CodeStubAssembler::to_object(&raw mut (*this).base.base, context, receiver);
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_valueisnotreceiver);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_false_read_only(CodeStubAssembler::false_constant(&raw mut (*this).base.base)),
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
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-object.prototype.isprototypeof
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            TypedCodeAssemblerVariable<JSAnyNotSmi>,
            var_holder = TypedCodeAssemblerVariable::<JSAnyNotSmi>::construct::<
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
                initializer_list::of(&[
                    var_holder as *mut CodeAssemblerVariable,
                    var_holder_map as *mut CodeAssemblerVariable
                ]),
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
        let receiver = Self::parameter::<JSAny>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_61::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_21_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_61::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1459_VALUE.p() }),
        );
        // This is arranged to check the likely cases first.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::from_t_node_js_any(receiver),
            )),
            if_number,
            GotoHint::None,
        );
        let mut receiver_heap_object = cast!(&raw mut (*this).base.base.base_code_assembler, receiver, JSAnyNotSmi);
        let mut receiver_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            TNode::from_t_node_js_any_not_smi(receiver_heap_object),
        );
        TypedCodeAssemblerVariable::assign(var_holder, receiver_heap_object);
        TypedCodeAssemblerVariable::assign(var_holder_map, receiver_map);
        let receiver_instance_type =
            CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, receiver_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_primitive_instance_type(
                &raw mut (*this).base.base,
                TNode::from_t_node_uint16_t(receiver_instance_type),
            )),
            if_primitive,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_function_instance_type(
                &raw mut (*this).base.base,
                TNode::from_t_node_uint16_t(receiver_instance_type),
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
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_arguments);
        TypedCodeAssemblerVariable::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(
                CodeStubAssembler::arguments_to_string_constant(&raw mut (*this).base.base),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_array);
        TypedCodeAssemblerVariable::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::array_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_boolean);
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let boolean_constructor = cast!(
            &raw mut (*this).base.base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::from_t_node_native_context(native_context),
                ContextField::BOOLEAN_FUNCTION_INDEX as i32
            ),
            JSFunction
        );
        let boolean_initial_map = cast_4!(
            &raw mut (*this).base.base.base_code_assembler,
            CodeStubAssembler::load_js_function_prototype_or_initial_map(
                &raw mut (*this).base.base,
                boolean_constructor
            ),
            Map
        );
        let boolean_prototype = CodeStubAssembler::load_map_prototype(&raw mut (*this).base.base, boolean_initial_map);
        TypedCodeAssemblerVariable::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::boolean_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable::assign(
            var_holder,
            TNode::<JSAnyNotSmi>::from_t_node_js_prototype(boolean_prototype),
        );
        TypedCodeAssemblerVariable::assign(
            var_holder_map,
            CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::from_t_node_js_prototype(boolean_prototype)),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_date);
        TypedCodeAssemblerVariable::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::date_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_error);
        TypedCodeAssemblerVariable::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::error_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_function);
        TypedCodeAssemblerVariable::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::function_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_number);
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let number_constructor = cast!(
            &raw mut (*this).base.base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::from_t_node_native_context(native_context),
                ContextField::NUMBER_FUNCTION_INDEX as i32
            ),
            JSFunction
        );
        let number_initial_map = cast_4!(
            &raw mut (*this).base.base.base_code_assembler,
            CodeStubAssembler::load_js_function_prototype_or_initial_map(
                &raw mut (*this).base.base,
                number_constructor
            ),
            Map
        );
        let number_prototype = CodeStubAssembler::load_map_prototype(&raw mut (*this).base.base, number_initial_map);
        TypedCodeAssemblerVariable::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::number_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable::assign(
            var_holder,
            TNode::<JSAnyNotSmi>::from_t_node_js_prototype(number_prototype),
        );
        TypedCodeAssemblerVariable::assign(
            var_holder_map,
            CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::from_t_node_js_prototype(number_prototype)),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_object);
        TypedCodeAssemblerVariable::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::object_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_primitive);
        {
            rt::object!(
                return_undefined = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_string_instance_type(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_uint16_t(receiver_instance_type),
                )),
                if_string,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_bigint_instance_type(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_uint16_t(receiver_instance_type),
                )),
                if_bigint,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_boolean_map(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_map(receiver_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1378_VALUE.p() }),
                )),
                if_boolean,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_heap_number_map(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_map(receiver_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1958_VALUE.p() }),
                )),
                if_number,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_symbol_map(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_map(receiver_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1475_VALUE.p() }),
                )),
                if_symbol,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_undefined(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_js_any(receiver),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1182_VALUE.p() }),
                )),
                return_undefined,
                GotoHint::None,
            );
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node_internalized_string_read_only(CodeStubAssembler::null_to_string_constant(
                    &raw mut (*this).base.base,
                )),
            );
            CodeStubAssembler::bind(&raw mut (*this).base.base, return_undefined);
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node_internalized_string_read_only(CodeStubAssembler::undefined_to_string_constant(
                    &raw mut (*this).base.base,
                )),
            );
        }
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_regexp);
        TypedCodeAssemblerVariable::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::regexp_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_string);
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let string_constructor = cast!(
            &raw mut (*this).base.base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::from_t_node_native_context(native_context),
                ContextField::STRING_FUNCTION_INDEX as i32
            ),
            JSFunction
        );
        let string_initial_map = cast_4!(
            &raw mut (*this).base.base.base_code_assembler,
            CodeStubAssembler::load_js_function_prototype_or_initial_map(
                &raw mut (*this).base.base,
                string_constructor
            ),
            Map
        );
        let string_prototype = CodeStubAssembler::load_map_prototype(&raw mut (*this).base.base, string_initial_map);
        TypedCodeAssemblerVariable::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::string_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable::assign(
            var_holder,
            TNode::<JSAnyNotSmi>::from_t_node_js_prototype(string_prototype),
        );
        TypedCodeAssemblerVariable::assign(
            var_holder_map,
            CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::from_t_node_js_prototype(string_prototype)),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_symbol);
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let symbol_constructor = cast!(
            &raw mut (*this).base.base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::from_t_node_native_context(native_context),
                ContextField::SYMBOL_FUNCTION_INDEX as i32
            ),
            JSFunction
        );
        let symbol_initial_map = cast_4!(
            &raw mut (*this).base.base.base_code_assembler,
            CodeStubAssembler::load_js_function_prototype_or_initial_map(
                &raw mut (*this).base.base,
                symbol_constructor
            ),
            Map
        );
        let symbol_prototype = CodeStubAssembler::load_map_prototype(&raw mut (*this).base.base, symbol_initial_map);
        TypedCodeAssemblerVariable::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::object_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable::assign(
            var_holder,
            TNode::<JSAnyNotSmi>::from_t_node_js_prototype(symbol_prototype),
        );
        TypedCodeAssemblerVariable::assign(
            var_holder_map,
            CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::from_t_node_js_prototype(symbol_prototype)),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_bigint);
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let bigint_constructor = cast!(
            &raw mut (*this).base.base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::from_t_node_native_context(native_context),
                ContextField::BIGINT_FUNCTION_INDEX as i32
            ),
            JSFunction
        );
        let bigint_initial_map = cast_4!(
            &raw mut (*this).base.base.base_code_assembler,
            CodeStubAssembler::load_js_function_prototype_or_initial_map(
                &raw mut (*this).base.base,
                bigint_constructor
            ),
            Map
        );
        let bigint_prototype = CodeStubAssembler::load_map_prototype(&raw mut (*this).base.base, bigint_initial_map);
        TypedCodeAssemblerVariable::assign(
            var_default,
            TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::object_to_string_constant(
                &raw mut (*this).base.base,
            )),
        );
        TypedCodeAssemblerVariable::assign(
            var_holder,
            TNode::<JSAnyNotSmi>::from_t_node_js_prototype(bigint_prototype),
        );
        TypedCodeAssemblerVariable::assign(
            var_holder_map,
            CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::from_t_node_js_prototype(bigint_prototype)),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_value);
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
                cast!(&raw mut (*this).base.base.base_code_assembler, receiver_heap_object, JSPrimitiveWrapper),
            );
            // We need to start with the object to see if the value was a subclass
            // which might have interesting properties.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_object(receiver_value),
                )),
                if_value_is_number,
                GotoHint::None,
            );
            let receiver_value_map = CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                cast!(&raw mut (*this).base.base.base_code_assembler, receiver_value, HeapObject),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_heap_number_map(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_map(receiver_value_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_195_VALUE.p() }),
                )),
                if_value_is_number,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_boolean_map(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_map(receiver_value_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1626_VALUE.p() }),
                )),
                if_value_is_boolean,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_symbol_map(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_map(receiver_value_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_68_VALUE.p() }),
                )),
                if_value_is_symbol,
                GotoHint::None,
            );
            let receiver_value_instance_type =
                CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, receiver_value_map);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_bigint_instance_type(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_uint16_t(receiver_value_instance_type),
                )),
                if_value_is_bigint,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_value_is_string);
            CodeStubAssembler::bind(&raw mut (*this).base.base, if_value_is_number);
            TypedCodeAssemblerVariable::assign(
                var_default,
                TNode::<String>::from_t_node_internalized_string_read_only(
                    CodeStubAssembler::number_to_string_constant(&raw mut (*this).base.base),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
            CodeStubAssembler::bind(&raw mut (*this).base.base, if_value_is_boolean);
            TypedCodeAssemblerVariable::assign(
                var_default,
                TNode::<String>::from_t_node_internalized_string_read_only(
                    CodeStubAssembler::boolean_to_string_constant(&raw mut (*this).base.base),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
            CodeStubAssembler::bind(&raw mut (*this).base.base, if_value_is_string);
            TypedCodeAssemblerVariable::assign(
                var_default,
                TNode::<String>::from_t_node_internalized_string_read_only(
                    CodeStubAssembler::string_to_string_constant(&raw mut (*this).base.base),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
            CodeStubAssembler::bind(&raw mut (*this).base.base, if_value_is_bigint);
            TypedCodeAssemblerVariable::assign(
                var_default,
                TNode::<String>::from_t_node_internalized_string_read_only(
                    CodeStubAssembler::object_to_string_constant(&raw mut (*this).base.base),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
            CodeStubAssembler::bind(&raw mut (*this).base.base, if_value_is_symbol);
            TypedCodeAssemblerVariable::assign(
                var_default,
                TNode::<String>::from_t_node_internalized_string_read_only(
                    CodeStubAssembler::object_to_string_constant(&raw mut (*this).base.base),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, checkstringtag);
        }
        CodeStubAssembler::bind(&raw mut (*this).base.base, checkstringtag);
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
                TNode::from_t_node_symbol_read_only(CodeStubAssembler::to_string_tag_symbol_constant(
                    &raw mut (*this).base.base,
                )),
                return_default,
            ));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_object(tag),
                )),
                return_default,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_string(
                    &raw mut (*this).base.base,
                    cast!(&raw mut (*this).base.base.base_code_assembler, tag, HeapObject),
                )),
                return_default,
                GotoHint::None,
            );
            ObjectBuiltinsAssembler::return_to_string_format(
                this as *mut ObjectBuiltinsAssembler,
                context,
                cast!(&raw mut (*this).base.base.base_code_assembler, tag, String),
            );
            CodeStubAssembler::bind(&raw mut (*this).base.base, return_default);
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node_string(TypedCodeAssemblerVariable::value(var_default)),
            );
        }
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_proxy);
        {
            receiver_heap_object = TypedCodeAssemblerVariable::value(var_holder);
            receiver_map = TypedCodeAssemblerVariable::value(var_holder_map);
            // Check if the proxy has been revoked.
            rt::object!(
                throw_proxy_handler_revoked = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            let handler = cast!(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_js_any_not_smi(receiver_heap_object),
                    offset_of!(JSProxy, handler) as i32
                ),
                HeapObject
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::js_any_is_not_primitive(&raw mut (*this).base.base, handler)),
                throw_proxy_handler_revoked,
                GotoHint::None,
            );
            // If {receiver_heap_object} is a proxy for a JSArray, we default to
            // "[object Array]", otherwise we default to "[object Object]" or "[object
            // Function]" here, depending on whether the {receiver_heap_object} is
            // callable. The order matters here, i.e. we need to execute the
            // %ArrayIsArray check before the [[Get]] below, as the exception is
            // observable.
            let receiver_is_array = CodeAssembler::call_runtime_with_arg_2::<Object, _>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::ArrayIsArray,
                TNode::from_t_node_context(context),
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
                        function_2::<TNode<String>>::construct(
                            t.p(),
                            ObjectToStringAssemblerGenerateObjectToStringImplClosure_2 { this_: this },
                        );
                        t.live()
                    },
                    {
                        function_2::<TNode<String>>::construct(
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
                        TNode::from_t_node_js_any_not_smi(receiver_heap_object),
                        Handle::from_handle(FactoryBase::<Factory>::to_string_tag_symbol(Isolate::factory(
                            CodeAssembler::isolate(&raw const (*this).base.base.base_code_assembler)
                        )
                            as *mut FactoryBase<Factory>))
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
                TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value_object(var_tag)),
                )),
                if_tagisnotstring,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::is_string(
                    &raw mut (*this).base.base,
                    cast!(
                        &raw mut (*this).base.base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Object>::value_object(var_tag),
                        HeapObject
                    ),
                )),
                if_tagisstring,
                if_tagisnotstring,
                BranchHint::None,
            );
            CodeStubAssembler::bind(&raw mut (*this).base.base, if_tagisnotstring);
            TypedCodeAssemblerVariable::assign(var_tag, TNode::<Object>::from_t_node_string(builtin_tag));
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_tagisstring);
            CodeStubAssembler::bind(&raw mut (*this).base.base, if_tagisstring);
            ObjectBuiltinsAssembler::return_to_string_format(
                this as *mut ObjectBuiltinsAssembler,
                context,
                cast!(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<Object>::value_object(var_tag),
                    String
                ),
            );
            CodeStubAssembler::bind(&raw mut (*this).base.base, throw_proxy_handler_revoked);
            CodeStubAssembler::throw_type_error(
                &raw mut (*this).base.base,
                context,
                MessageTemplate::ProxyRevoked,
                c"Object.prototype.toString".as_ptr(),
                ptr::null(),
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
                function_2::<TNode<String>>::construct(
                    t.p(),
                    ObjectToStringAssemblerGenerateObjectToStringImplClosure_3 { this_: (*this).this_ },
                );
                t.live()
            },
            {
                function_2::<TNode<String>>::construct(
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
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ObjectToStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectToStringAssembler) { ObjectToStringAssembler::destroy(this) }
}

rt::forward!(ObjectToStringAssemblerGenerateObjectToStringImplClosure_2 as Call<TNode<ReadOnly<InternalizedString>>, 0>: call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> = Self::call);
rt::forward!(ObjectToStringAssemblerGenerateObjectToStringImplClosure as Call<TNode<String>, 0>: call(this: *const Self) -> TNode<String> = Self::call);
rt::forward!(ObjectToStringAssemblerGenerateObjectToStringImplClosure_3 as Call<TNode<ReadOnly<InternalizedString>>, 0>: call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> = Self::call);
rt::forward!(ObjectToStringAssemblerGenerateObjectToStringImplClosure_4 as Call<TNode<ReadOnly<InternalizedString>>, 0>: call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> = Self::call);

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
            TNode::from_t_node_int32_t(Self::unchecked_parameter(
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
            TNode::from_t_node(CodeStubAssembler::is_null(
                &raw mut (*this).base.base,
                prototype,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_919_VALUE.p() }),
            )),
            prototype_valid,
            GotoHint::None,
        );
        CodeStubAssembler::branch_if_js_receiver(&raw mut (*this).base.base, prototype, prototype_valid, call_runtime);
        CodeStubAssembler::bind(&raw mut (*this).base.base, prototype_valid);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Argument 2 check: properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1451_VALUE.p() }),
            ),
        );
        // Check that we have a simple object
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::from_t_node_object(properties),
            )),
            call_runtime,
            GotoHint::None,
        );
        // Undefined implies no properties.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base,
                properties,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_736_VALUE.p() }),
            )),
            no_properties,
            GotoHint::None,
        );
        let properties_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            cast!(&raw mut (*this).base.base.base_code_assembler, properties, HeapObject),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_special_receiver_map(&raw mut (*this).base.base, properties_map)),
            call_runtime,
            GotoHint::None,
        );
        // Stay on the fast path only if there are no elements.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::from_t_node_fixed_array_base(CodeStubAssembler::load_elements(
                    &raw mut (*this).base.base,
                    cast!(&raw mut (*this).base.base.base_code_assembler, properties, JSObject),
                )),
                TNode::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                    &raw mut (*this).base.base,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1384_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        // Handle dictionary objects or fast objects with properties in runtime.
        let bit_field3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, properties_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_set_word32::<{ <BitField<bool, 21, 1>>::MASK_BOOL }>(
                &raw mut (*this).base.base,
                TNode::from_t_node_uint32_t(bit_field3),
            )),
            call_runtime,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_set_word32::<{ <BitField<i32, 10, 10>>::MASK_I32 }>(
                &raw mut (*this).base.base,
                TNode::from_t_node_uint32_t(bit_field3),
            )),
            call_runtime,
            no_properties,
            BranchHint::None,
        );
        // Create a new object with the given prototype.
        CodeStubAssembler::bind(&raw mut (*this).base.base, no_properties);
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
                TNode::from_t_node(CodeStubAssembler::is_null(
                    &raw mut (*this).base.base,
                    prototype,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1971_VALUE.p() }),
                )),
                null_proto,
                non_null_proto,
                BranchHint::None,
            );
            CodeStubAssembler::bind(&raw mut (*this).base.base, null_proto);
            TypedCodeAssemblerVariable::assign(
                map,
                CodeStubAssembler::load_slow_object_with_null_prototype_map(&raw mut (*this).base.base, native_context),
            );
            TypedCodeAssemblerVariable::assign(
                new_properties,
                TNode::<HeapObject>::from_t_node_name_dictionary(CodeStubAssembler::allocate_property_dictionary(
                    &raw mut (*this).base.base,
                    NameDictionary::INITIAL_CAPACITY,
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, instantiate_map);
            CodeStubAssembler::bind(&raw mut (*this).base.base, non_null_proto);
            TypedCodeAssemblerVariable::assign(
                new_properties,
                TNode::<HeapObject>::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                    &raw mut (*this).base.base,
                )),
            );
            let object_function = CodeAssemblerCheckedNode::to_t_node::<JSFunction>(&mut CodeAssembler::cast_t_node(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::from_t_node_native_context(native_context),
                    ContextField::OBJECT_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
            TypedCodeAssemblerVariable::assign(
                map,
                cast_4!(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::load_js_function_prototype_or_initial_map(
                        &raw mut (*this).base.base,
                        object_function
                    ),
                    Map
                ),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_object(prototype),
                    TNode::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
                        &raw mut (*this).base.base,
                        TypedCodeAssemblerVariable::value(map),
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_209_VALUE.p() }),
                )),
                instantiate_map,
                GotoHint::None,
            );
            let prototype_map = CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                cast!(&raw mut (*this).base.base.base_code_assembler, prototype, HeapObject),
            );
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
            let derived_maps = cast!(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_prototype_info(prototype_info),
                    offset_of!(PrototypeInfo, derived_maps) as i32
                ),
                HeapObject
            );
            // In case it exists, derived maps is a weak array list where the first
            // element is the object create map.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::from_t_node_heap_object(derived_maps),
                    TNode::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                        &raw mut (*this).base.base,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_4_VALUE.p() }),
                )),
                call_runtime,
                GotoHint::None,
            );
            let maybe_map = CodeAssembler::unchecked_cast_t_node::<MaybeObject, _>(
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
            TypedCodeAssemblerVariable::assign(
                map,
                cast!(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::get_heap_object_assume_weak_with_if_cleared(
                        &raw mut (*this).base.base,
                        maybe_map,
                        call_runtime
                    ),
                    Map
                ),
            );
            // Only use the cached map in PrototypeInfo if the prototype belongs to
            // the same native context, matching Map::get_object_create_map.
            let constructor = cast!(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadMapConstructorOrBackPointerOrNativeContext(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TypedCodeAssemblerVariable::value(map)
                ),
                JSFunction
            );
            // Given that we already have both object_function and the initial map,
            // this is a faster version of belongs_to_same_native_context_as.
            let is_same_context = CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::from_t_node_js_function(constructor),
                TNode::from_t_node_js_function(object_function),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_983_VALUE.p() }),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node(is_same_context),
                call_runtime,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, instantiate_map);
            CodeStubAssembler::bind(&raw mut (*this).base.base, instantiate_map);
            let instance = CodeStubAssembler::allocate_js_object_from_map(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::value(map),
                optional::from_value(TypedCodeAssemblerVariable::<HeapObject>::value_heap_object(new_properties)),
                optional::from_nullopt_t(NULLOPT),
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                SlackTrackingMode::NoSlackTracking,
            );
            CodeStubArguments::pop_and_return(args, TNode::from_t_node_js_object(instance));
        }
        CodeStubAssembler::bind(&raw mut (*this).base.base, call_runtime);
        let result = CodeAssembler::call_runtime_with_2_args::<JSAny>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::ObjectCreate,
            TNode::from_t_node_native_context(native_context),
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
        CodeAssembler::parameter::<NativeContext>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1505_VALUE.p() }),
        );
        let right = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_26::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_573_VALUE.p() }),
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
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_true);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_true_read_only(CodeStubAssembler::true_constant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_false);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_false_read_only(CodeStubAssembler::false_constant(&raw mut (*this).base.base)),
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
        CodeAssembler::parameter::<Object>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1060_VALUE.p() }),
        );
        let done = Self::parameter::<Boolean>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_29::Done,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1535_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_29::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1977_VALUE.p() }),
        );
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let map = cast!(
            &raw mut (*this).base.base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::from_t_node_native_context(native_context),
                ContextField::ITERATOR_RESULT_MAP_INDEX as i32
            ),
            Map
        );
        let result = CodeStubAssembler::allocate_js_object_from_map(
            &raw mut (*this).base.base,
            map,
            optional::from_nullopt_t(NULLOPT),
            optional::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            &raw mut (*this).base.base,
            TNode::from_t_node_js_object(result),
            JSIteratorResult::VALUE_OFFSET as i32,
            value,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            &raw mut (*this).base.base,
            TNode::from_t_node_js_object(result),
            JSIteratorResult::DONE_OFFSET as i32,
            done,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, TNode::from_t_node_js_object(result));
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
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1232_VALUE.p() }),
        );
        let object = Self::parameter::<JSAny>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_39::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_116_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_39::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_693_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_boolean(CodeStubAssembler::has_property(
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
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1262_VALUE.p() }),
        );
        let callable = Self::parameter::<JSAny>(
            this,
            CompareDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_739_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CompareDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1944_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_boolean(CodeStubAssembler::instance_of(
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
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1233_VALUE.p() }),
        );
        let callable = Self::parameter::<JSAny>(
            this,
            CompareWithFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_731_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CompareWithFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1561_VALUE.p() }),
        );
        let feedback_vector = Self::parameter::<Union<FeedbackVector, Undefined>>(
            this,
            CompareWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_273_VALUE.p() }),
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
            TNode::from_t_node_boolean(CodeStubAssembler::instance_of(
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
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1196_VALUE.p() }),
        );
        let callable = Self::parameter::<JSAny>(
            this,
            CompareBaselineDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_804_VALUE.p() }),
        );
        let context = CodeStubAssembler::load_context_from_baseline(&raw mut (*this).base.base);
        let feedback_vector = CodeStubAssembler::load_feedback_vector_from_baseline(&raw mut (*this).base.base);
        let slot = Self::unchecked_parameter(this, CompareBaselineDescriptorParameterIndices::Slot);
        TorqueGeneratedExportedMacrosAssembler::CollectInstanceOfFeedback(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            callable,
            context,
            TNode::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_boolean(CodeStubAssembler::instance_of(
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
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1615_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CompareDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_56_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_boolean(CodeStubAssembler::ordinary_has_instance(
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
    ) -> TNode<T> {
        // ES6 section 7.3.19 OrdinaryHasInstance ( C, O )
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_639_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_28::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1222_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_28::CONTEXT,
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
        let shared = CodeStubAssembler::load_object_field_as::<SharedFunctionInfo, MachineTypeOf_2<SharedFunctionInfo>>(
            &raw mut (*this).base.base,
            TNode::from_t_node_js_function(closure),
            offset_of!(JSFunction, shared_function_info) as i32,
        );
        // TODO(40931165): load bytecode array from function's dispatch table entry
        // when available instead of shared function info.
        let bytecode_array =
            CodeStubAssembler::load_shared_function_info_bytecode_array(&raw mut (*this).base.base, shared);
        let parameter_count = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::from_t_node_int32_t(CodeStubAssembler::load_bytecode_array_parameter_count_without_receiver(
                    &raw mut (*this).base.base,
                    bytecode_array,
                )),
            )),
        );
        let frame_size = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_int32_t(CodeStubAssembler::load_object_field_as_2::<Int32T>(
                &raw mut (*this).base.base,
                TNode::from_t_node_bytecode_array(bytecode_array),
                offset_of!(BytecodeArray, frame_size) as i32,
            )),
        );
        let length = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::word_sar(
                &raw mut (*this).base.base.base_code_assembler,
                frame_size,
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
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
            optional::from_nullopt_t(NULLOPT),
        );
        CodeStubAssembler::fill_fixed_array_with_value_fixed_array_base(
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
            optional::from_nullopt_t(NULLOPT),
            optional::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::WithSlackTracking,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            &raw mut (*this).base.base,
            TNode::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, function) as i32,
            closure,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            &raw mut (*this).base.base,
            TNode::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, context) as i32,
            context,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            &raw mut (*this).base.base,
            TNode::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, receiver) as i32,
            receiver,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            &raw mut (*this).base.base,
            TNode::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, parameters_and_registers) as i32,
            parameters_and_registers,
        );
        let resume_mode =
            CodeAssembler::smi_constant_resume_mode(&raw mut (*this).base.base.base_code_assembler, ResumeMode::Next);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            &raw mut (*this).base.base,
            TNode::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            resume_mode,
        );
        let executing = CodeAssembler::smi_constant_i32(
            &raw mut (*this).base.base.base_code_assembler,
            JSGeneratorObject::GENERATOR_EXECUTING,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            &raw mut (*this).base.base,
            TNode::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, continuation) as i32,
            executing,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base,
                TNode::from_t_node_uint16_t(CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, map)),
                instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32,
            )),
            done,
            GotoHint::None,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            &raw mut (*this).base.base,
            TNode::from_t_node_js_object(result),
            offset_of!(JSAsyncGeneratorObject, is_awaiting) as i32,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        CodeStubAssembler::bind(&raw mut (*this).base.base, done);
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, TNode::from_t_node_js_object(result));
        CodeStubAssembler::bind(&raw mut (*this).base.base, runtime);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_runtime_object_t_node::<Object, _>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::CreateJSGeneratorObject,
                TNode::from_t_node_context(context),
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
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_45::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1398_VALUE.p() }),
        );
        let object = Self::parameter::<JSReceiver>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_45::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1612_VALUE.p() }),
        );
        let name = Self::parameter::<Name>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_45::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1668_VALUE.p() }),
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
            TNode::from_t_node_name(name),
            if_keyisindex,
            var_index,
            if_iskeyunique,
            var_name,
            call_runtime,
            if_notunique_name,
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_notunique_name);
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
                cast!(&raw mut (*this).base.base.base_code_assembler, name, String),
                if_keyisindex,
                var_index,
                if_iskeyunique,
                var_name,
                done,
                call_runtime,
            );
        }
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_iskeyunique);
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
            let map = CodeStubAssembler::load_map(&raw mut (*this).base.base, TNode::from_t_node_js_receiver(object));
            let instance_type = TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_map_instance_type(
                &raw mut (*this).base.base,
                map,
            ));
            CodeStubAssembler::try_get_own_property_uint32_t(
                &raw mut (*this).base.base,
                context,
                TNode::from_t_node_js_receiver(object),
                object,
                map,
                instance_type,
                TypedCodeAssemblerVariable::value(var_name),
                if_found_value,
                var_value,
                var_details,
                var_raw_value,
                done,
                call_runtime,
                GetOwnPropertyMode::ReturnAccessorPair,
                ExpectedReceiverMode::ExpectingAnyReceiver,
            );
            CodeStubAssembler::bind(&raw mut (*this).base.base, if_found_value);
            // 4. Return FromPropertyDetails(desc).
            TypedCodeAssemblerVariable::assign(
                result,
                TNode::<HeapObject>::from_t_node_property_descriptor_object(
                    CodeStubAssembler::allocate_property_descriptor_object(&raw mut (*this).base.base, context),
                ),
            );
            CodeStubAssembler::initialize_property_descriptor_object(
                &raw mut (*this).base.base,
                cast!(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<HeapObject>::value_heap_object(result),
                    PropertyDescriptorObject
                ),
                TypedCodeAssemblerVariable::<Object>::value_object(var_value),
                TypedCodeAssemblerVariable::value(var_details),
                call_runtime,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        }
        CodeStubAssembler::bind(&raw mut (*this).base.base, done);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::from_t_node_heap_object(TypedCodeAssemblerVariable::<HeapObject>::value_heap_object(result)),
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_keyisindex);
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, call_runtime);
        CodeStubAssembler::bind(&raw mut (*this).base.base, call_runtime);
        CodeAssembler::tail_call_runtime_with_2_args_2(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::GetOwnPropertyDescriptorObject,
            TNode::from_t_node_context(context),
            object,
            TypedCodeAssemblerVariable::value(var_name),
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
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1462_VALUE.p() }),
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base, argc));
        let object_input =
            TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, 0));
        let mut key = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, 1));
        // 1. Let obj be ? ToObject(O).
        let object = CodeStubAssembler::to_object_inline(&raw mut (*this).base.base, context, object_input);
        // 2. Let key be ? ToPropertyKey(P).
        key = CodeAssembler::call_builtin_with_arg(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::ToName,
            TNode::from_t_node_context(context),
            key,
        );
        // 3. Let desc be ? obj.[[GetOwnProperty]](key).
        let desc = CodeAssembler::call_builtin_with_2_args::<Object, _, _>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::GetOwnPropertyDescriptor,
            TNode::from_t_node_context(context),
            object,
            key,
        );
        // 4. Return FromPropertyDescriptor(desc).
        let result = ObjectBuiltinsAssembler::from_property_descriptor_object(
            this as *mut ObjectBuiltinsAssembler,
            context,
            desc,
        );
        CodeStubArguments::pop_and_return(args, TNode::<JSAny>::from_t_node_undefined_union(result));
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
        CodeAssembler::parameter::<Context>(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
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
            TNode::from_t_node(condition),
            done,
            GotoHint::None,
        );
        CodeStubAssembler::add_to_dictionary(
            this as *mut CodeStubAssembler,
            cast!(&raw mut (*this).base.base_code_assembler, name_dictionary, NameDictionary),
            CodeAssembler::heap_constant_no_hole(&raw mut (*this).base.base_code_assembler, name),
            value,
            bailout,
            optional::from_nullopt_t(NULLOPT),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, done);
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
            TNode::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int32_t(has_flags),
                TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    PropertyDescriptorObject::REGULAR_ACCESSOR_PROPERTY_BITS,
                )),
            )),
            if_accessor_desc,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::from_t_node_int32_t(has_flags),
                TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    PropertyDescriptorObject::REGULAR_DATA_PROPERTY_BITS,
                )),
            )),
            if_data_desc,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_generic_desc);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_accessor_desc);
        TypedCodeAssemblerVariable::assign(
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
                CodeStubAssembler::is_set_word32::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::from_t_node_int32_t(flags),
                ),
                CodeStubAssembler::is_set_word32::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::from_t_node_int32_t(flags),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_desc);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_data_desc);
        TypedCodeAssemblerVariable::assign(
            js_descriptor,
            Self::construct_data_descriptor(
                this,
                context,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                    offset_of!(PropertyDescriptorObject, value) as i32,
                ),
                CodeStubAssembler::is_set_word32::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::from_t_node_int32_t(flags),
                ),
                CodeStubAssembler::is_set_word32::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::from_t_node_int32_t(flags),
                ),
                CodeStubAssembler::is_set_word32::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::from_t_node_int32_t(flags),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_desc);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_generic_desc);
        {
            let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
            let map = cast!(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::from_t_node_native_context(native_context),
                    ContextField::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP as i32
                ),
                Map
            );
            // We want to preallocate the slots for value, writable, get, set,
            // enumerable and configurable - a total of 6
            let properties = TNode::<HeapObject>::from_t_node_name_dictionary(
                CodeStubAssembler::allocate_property_dictionary(this as *mut CodeStubAssembler, 6),
            );
            let js_desc = CodeStubAssembler::allocate_js_object_from_map(
                this as *mut CodeStubAssembler,
                map,
                optional::from_value_ref(properties),
                optional::from_nullopt_t(NULLOPT),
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
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_846_VALUE.p() }),
                ),
                context,
                TNode::from_t_node_js_object(js_desc),
                properties,
                Handle::from_handle(FactoryBase::<Factory>::value_string(factory as *mut FactoryBase<Factory>)),
                value,
                bailout,
            );
            Self::add_to_dictionary_if(
                this,
                CodeStubAssembler::is_set_word32::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::from_t_node_int32_t(flags),
                ),
                context,
                TNode::from_t_node_js_object(js_desc),
                properties,
                Handle::from_handle(FactoryBase::writable_string::<Isolate>(factory as *mut FactoryBase<Factory>)),
                TNode::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::is_set_word32::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(
                        this as *mut CodeStubAssembler,
                        TNode::from_t_node_int32_t(flags),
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
                TNode::from_t_node_js_object(js_desc),
                properties,
                Handle::from_handle(FactoryBase::<Factory>::get_string(factory as *mut FactoryBase<Factory>)),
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
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1546_VALUE.p() }),
                ),
                context,
                TNode::from_t_node_js_object(js_desc),
                properties,
                Handle::from_handle(FactoryBase::<Factory>::set_string_2(factory as *mut FactoryBase<Factory>)),
                set,
                bailout,
            );
            Self::add_to_dictionary_if(
                this,
                CodeStubAssembler::is_set_word32::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::from_t_node_int32_t(flags),
                ),
                context,
                TNode::from_t_node_js_object(js_desc),
                properties,
                Handle::from_handle(FactoryBase::enumerable_string::<Isolate>(factory as *mut FactoryBase<Factory>)),
                TNode::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::is_set_word32::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(
                        this as *mut CodeStubAssembler,
                        TNode::from_t_node_int32_t(flags),
                    ),
                )),
                bailout,
            );
            Self::add_to_dictionary_if(
                this,
                CodeStubAssembler::is_set_word32::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::from_t_node_int32_t(flags),
                ),
                context,
                TNode::from_t_node_js_object(js_desc),
                properties,
                Handle::from_handle(FactoryBase::configurable_string::<Isolate>(factory as *mut FactoryBase<Factory>)),
                TNode::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::is_set_word32::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(
                        this as *mut CodeStubAssembler,
                        TNode::from_t_node_int32_t(flags),
                    ),
                )),
                bailout,
            );
            TypedCodeAssemblerVariable::assign(js_descriptor, js_desc);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_desc);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, bailout);
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, return_desc);
        TypedCodeAssemblerVariable::value(js_descriptor)
    }

    pub unsafe fn from_property_descriptor_object(
        this: *mut Self,
        context: TNode<Context>,
        desc: TNode<Object>,
    ) -> TNode<Union<Undefined, JSObject>> {
        if CodeAssembler::is_undefined_constant(&raw mut (*this).base.base_code_assembler, desc) {
            return TNode::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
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
            TypedCodeAssemblerVariable<Union<Undefined, JSObject>>,
            result = TypedCodeAssemblerVariable::<Union<Undefined, JSObject>>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_UNDEFINED as u8 },
            >(
                TNode::<Union<Undefined, JSObject>>::from_t_node_undefined_read_only(
                    CodeStubAssembler::undefined_constant(this as *mut CodeStubAssembler)
                ),
                &raw mut (*this).base.base_code_assembler
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                desc,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1625_VALUE.p() }),
            )),
            done,
            GotoHint::None,
        );
        let property_descriptor = cast!(&raw mut (*this).base.base_code_assembler, desc, PropertyDescriptorObject);
        TypedCodeAssemblerVariable::assign(
            result,
            TNode::<Union<Undefined, JSObject>>::from_t_node_js_object(Self::from_property_descriptor(
                this,
                context,
                property_descriptor,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, done);
        TypedCodeAssemblerVariable::value(result)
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
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_accessor_desc);
        let accessor_pair_value = cast!(&raw mut (*this).base.base_code_assembler, raw_value, AccessorPair);
        let getter = cast!(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::load_accessor_pair_getter(this as *mut CodeStubAssembler, accessor_pair_value),
            HeapObject
        );
        let setter = cast!(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::load_accessor_pair_setter(this as *mut CodeStubAssembler, accessor_pair_value),
            HeapObject
        );
        TypedCodeAssemblerVariable::assign(
            js_descriptor,
            Self::construct_accessor_descriptor(
                this,
                context,
                TNode::from_t_node_heap_object(Self::get_accessor_or_undefined(this, getter, if_bailout)),
                TNode::from_t_node_heap_object(Self::get_accessor_or_undefined(this, setter, if_bailout)),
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
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_data_desc);
        TypedCodeAssemblerVariable::assign(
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
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, return_desc);
        TypedCodeAssemblerVariable::value(js_descriptor)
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
            TNode::from_t_node(CodeStubAssembler::is_null(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_heap_object(accessor),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_753_VALUE.p() }),
            )),
            bind_undefined,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::assign(result, accessor);
        let map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, accessor);
        // TODO(ishell): probe template instantiations cache.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::from_t_node(CodeStubAssembler::is_function_template_info_map(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_map(map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1331_VALUE.p() }),
            )),
            if_bailout,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_result);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, bind_undefined);
        TypedCodeAssemblerVariable::assign(
            result,
            TNode::<HeapObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_result);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, return_result);
        TypedCodeAssemblerVariable::<HeapObject>::value_heap_object(result)
    }
}
