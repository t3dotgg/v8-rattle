// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-object-gen.cc, src/builtins/builtins-object-gen.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::lib::tuple::tie_with_2_args;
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
    SOURCE_LOCATION_IMPL_1015_VALUE, SOURCE_LOCATION_IMPL_1083_VALUE, SOURCE_LOCATION_IMPL_1125_VALUE,
    SOURCE_LOCATION_IMPL_1142_VALUE, SOURCE_LOCATION_IMPL_1160_VALUE, SOURCE_LOCATION_IMPL_1164_VALUE,
    SOURCE_LOCATION_IMPL_1188_VALUE, SOURCE_LOCATION_IMPL_1208_VALUE, SOURCE_LOCATION_IMPL_1232_VALUE,
    SOURCE_LOCATION_IMPL_1260_VALUE, SOURCE_LOCATION_IMPL_1303_VALUE, SOURCE_LOCATION_IMPL_1311_VALUE,
    SOURCE_LOCATION_IMPL_1378_VALUE, SOURCE_LOCATION_IMPL_1384_VALUE, SOURCE_LOCATION_IMPL_1386_VALUE,
    SOURCE_LOCATION_IMPL_1406_VALUE, SOURCE_LOCATION_IMPL_1432_VALUE, SOURCE_LOCATION_IMPL_1462_VALUE,
    SOURCE_LOCATION_IMPL_1504_VALUE, SOURCE_LOCATION_IMPL_1507_VALUE, SOURCE_LOCATION_IMPL_1513_VALUE,
    SOURCE_LOCATION_IMPL_1537_VALUE, SOURCE_LOCATION_IMPL_1581_VALUE, SOURCE_LOCATION_IMPL_1597_VALUE,
    SOURCE_LOCATION_IMPL_1637_VALUE, SOURCE_LOCATION_IMPL_1648_VALUE, SOURCE_LOCATION_IMPL_1656_VALUE,
    SOURCE_LOCATION_IMPL_1674_VALUE, SOURCE_LOCATION_IMPL_1697_VALUE, SOURCE_LOCATION_IMPL_1708_VALUE,
    SOURCE_LOCATION_IMPL_1717_VALUE, SOURCE_LOCATION_IMPL_1734_VALUE, SOURCE_LOCATION_IMPL_1737_VALUE,
    SOURCE_LOCATION_IMPL_1749_VALUE, SOURCE_LOCATION_IMPL_1760_VALUE, SOURCE_LOCATION_IMPL_1789_VALUE,
    SOURCE_LOCATION_IMPL_183_VALUE, SOURCE_LOCATION_IMPL_1840_VALUE, SOURCE_LOCATION_IMPL_1847_VALUE,
    SOURCE_LOCATION_IMPL_1853_VALUE, SOURCE_LOCATION_IMPL_1883_VALUE, SOURCE_LOCATION_IMPL_1885_VALUE,
    SOURCE_LOCATION_IMPL_188_VALUE, SOURCE_LOCATION_IMPL_1916_VALUE, SOURCE_LOCATION_IMPL_1936_VALUE,
    SOURCE_LOCATION_IMPL_1957_VALUE, SOURCE_LOCATION_IMPL_1972_VALUE, SOURCE_LOCATION_IMPL_1979_VALUE,
    SOURCE_LOCATION_IMPL_2098_VALUE, SOURCE_LOCATION_IMPL_232_VALUE, SOURCE_LOCATION_IMPL_252_VALUE,
    SOURCE_LOCATION_IMPL_264_VALUE, SOURCE_LOCATION_IMPL_273_VALUE, SOURCE_LOCATION_IMPL_29_VALUE,
    SOURCE_LOCATION_IMPL_31_VALUE, SOURCE_LOCATION_IMPL_333_VALUE, SOURCE_LOCATION_IMPL_337_VALUE,
    SOURCE_LOCATION_IMPL_356_VALUE, SOURCE_LOCATION_IMPL_389_VALUE, SOURCE_LOCATION_IMPL_395_VALUE,
    SOURCE_LOCATION_IMPL_409_VALUE, SOURCE_LOCATION_IMPL_413_VALUE, SOURCE_LOCATION_IMPL_441_VALUE,
    SOURCE_LOCATION_IMPL_454_VALUE, SOURCE_LOCATION_IMPL_457_VALUE, SOURCE_LOCATION_IMPL_476_VALUE,
    SOURCE_LOCATION_IMPL_492_VALUE, SOURCE_LOCATION_IMPL_500_VALUE, SOURCE_LOCATION_IMPL_50_VALUE,
    SOURCE_LOCATION_IMPL_510_VALUE, SOURCE_LOCATION_IMPL_527_VALUE, SOURCE_LOCATION_IMPL_539_VALUE,
    SOURCE_LOCATION_IMPL_557_VALUE, SOURCE_LOCATION_IMPL_606_VALUE, SOURCE_LOCATION_IMPL_630_VALUE,
    SOURCE_LOCATION_IMPL_666_VALUE, SOURCE_LOCATION_IMPL_678_VALUE, SOURCE_LOCATION_IMPL_712_VALUE,
    SOURCE_LOCATION_IMPL_73_VALUE, SOURCE_LOCATION_IMPL_780_VALUE, SOURCE_LOCATION_IMPL_805_VALUE,
    SOURCE_LOCATION_IMPL_869_VALUE, SOURCE_LOCATION_IMPL_884_VALUE, SOURCE_LOCATION_IMPL_955_VALUE,
    SOURCE_LOCATION_IMPL_961_VALUE, SOURCE_LOCATION_IMPL_966_VALUE,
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
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_30, ArrayIncludesHoleyDoublesDescriptorParameterIndices_31,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_42, ArrayIncludesHoleyDoublesDescriptorParameterIndices_48,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_64, CompareBaselineDescriptorParameterIndices,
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
    CheckBounds, CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    MessageWithSourceLocation, TypedCodeAssemblerVariable, cast,
};
use crate::src::handles::handles::Handle_2;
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
use crate::src::objects::hole::TheHole;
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
use crate::src::objects::struct_::{AccessorPair, Tuple2};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::transitions::{SideStepTransition, SideStepTransitionKind, TransitionArray};
use crate::src::objects::type_hints::StringAddFlags;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, MaybeObject, Union, Union4};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// -----------------------------------------------------------------------------
// ES6 section 19.1 Object Objects

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ObjectBuiltinsAssembler, base: CodeStubAssembler);

impl ObjectBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for ObjectBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectBuiltinsAssembler) { ObjectBuiltinsAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectEntriesValuesBuiltinsAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(ObjectEntriesValuesBuiltinsAssembler, base: ObjectBuiltinsAssembler);

impl ObjectEntriesValuesBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CollectType {
    Entries,
    Values,
}

impl ObjectEntriesValuesBuiltinsAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ObjectBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn load_property_kind(&self, details: TNode<Uint32T>) -> TNode<Uint32T> {
        self.decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND }>(
            TNode::from_t_node_uint32_t(details),
        )
    }
}

impl ObjectBuiltinsAssembler {
    pub unsafe fn return_to_string_format(&self, context: TNode<Context>, string: TNode<String>) {
        let lhs = self.string_constant(c"[object ".p());
        let rhs = self.string_constant(c"]".p());
        let builtin = Builtins::StringAdd(StringAddFlags::STRING_ADD_CHECK_NONE);
        self.return_(self.call_builtin_with_2_args::<Object, Object, String>(
            builtin,
            TNode::from_t_node_context(context),
            self.call_builtin_with_2_args::<Object, String, String>(
                builtin,
                TNode::from_t_node_context(context),
                lhs,
                string,
            ),
            rhs,
        ));
    }

    pub unsafe fn construct_accessor_descriptor(
        &self,
        context: TNode<Context>,
        getter: TNode<Object>,
        setter: TNode<Object>,
        enumerable: TNode<BoolT>,
        configurable: TNode<BoolT>,
    ) -> TNode<JSObject> {
        let native_context = self.load_native_context(context);
        let map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX as i32
            ),
            Object,
            Map
        );
        let js_desc = self.allocate_js_object_from_map(
            map,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            TNode::from_t_node_js_object(js_desc),
            JSAccessorPropertyDescriptor::GET_OFFSET as i32,
            getter,
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            TNode::from_t_node_js_object(js_desc),
            JSAccessorPropertyDescriptor::SET_OFFSET as i32,
            setter,
        );
        self.store_object_field_no_write_barrier_i32::<Boolean, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_object(js_desc),
            JSAccessorPropertyDescriptor::ENUMERABLE_OFFSET as i32,
            self.select_boolean_constant(enumerable),
        );
        self.store_object_field_no_write_barrier_i32::<Boolean, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_object(js_desc),
            JSAccessorPropertyDescriptor::CONFIGURABLE_OFFSET as i32,
            self.select_boolean_constant(configurable),
        );
        js_desc
    }

    pub unsafe fn construct_data_descriptor(
        &self,
        context: TNode<Context>,
        value: TNode<Object>,
        writable: TNode<BoolT>,
        enumerable: TNode<BoolT>,
        configurable: TNode<BoolT>,
    ) -> TNode<JSObject> {
        let native_context = self.load_native_context(context);
        let map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX as i32
            ),
            Object,
            Map
        );
        let js_desc = self.allocate_js_object_from_map(
            map,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            TNode::from_t_node_js_object(js_desc),
            JSDataPropertyDescriptor::VALUE_OFFSET as i32,
            value,
        );
        self.store_object_field_no_write_barrier_i32::<Boolean, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_object(js_desc),
            JSDataPropertyDescriptor::WRITABLE_OFFSET as i32,
            self.select_boolean_constant(writable),
        );
        self.store_object_field_no_write_barrier_i32::<Boolean, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_object(js_desc),
            JSDataPropertyDescriptor::ENUMERABLE_OFFSET as i32,
            self.select_boolean_constant(enumerable),
        );
        self.store_object_field_no_write_barrier_i32::<Boolean, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_object(js_desc),
            JSDataPropertyDescriptor::CONFIGURABLE_OFFSET as i32,
            self.select_boolean_constant(configurable),
        );
        js_desc
    }
}

impl ObjectEntriesValuesBuiltinsAssembler {
    pub unsafe fn is_property_enumerable(&self, details: TNode<Uint32T>) -> TNode<BoolT> {
        let attributes = self.decode_word32::<{ BIT_FIELD_SHIFT_2 }, { BitField::<PropertyAttributes, 2, 3, u32>::MASK_PROPERTY_ATTRIBUTES }>(TNode::from_t_node_uint32_t(details));
        self.is_not_set_word32(TNode::from_t_node_uint32_t(attributes), DONT_ENUM)
    }

    pub unsafe fn is_property_kind_accessor(&self, kind: TNode<Uint32T>) -> TNode<BoolT> {
        self.word32_equal_word32_t(
            TNode::from_t_node_uint32_t(kind),
            TNode::from_t_node_int32_t(self.int32_constant(PropertyKind::Accessor as i32)),
        )
    }

    pub unsafe fn is_property_kind_data(&self, kind: TNode<Uint32T>) -> TNode<BoolT> {
        self.word32_equal_word32_t(
            TNode::from_t_node_uint32_t(kind),
            TNode::from_t_node_int32_t(self.int32_constant(PropertyKind::Data as i32)),
        )
    }

    pub unsafe fn get_own_values_or_entries(
        &self,
        context: TNode<Context>,
        maybe_object: TNode<Object>,
        collect_type: CollectType,
    ) {
        let receiver = self.to_object_inline(context, maybe_object);
        rt::object!(
            if_call_runtime_with_fast_path =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_no_properties =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let map = self.load_map(TNode::from_t_node_js_receiver(receiver));
        self.goto_if_not(TNode::from_t_node(self.is_js_object_map(map)), if_call_runtime, GotoHint::None);
        self.goto_if_map_has_slow_properties(map, if_call_runtime);
        let object = cast!(self, receiver, JSReceiver, JSObject);
        let elements = self.load_elements(object);
        // If the object has elements, we treat it as slow case.
        // So, we go to runtime call.
        self.goto_if_not(
            TNode::from_t_node(self.is_empty_fixed_array(
                TNode::from_t_node_fixed_array_base(elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_606_VALUE.p() }),
            )),
            if_call_runtime_with_fast_path,
            GotoHint::None,
        );
        let result = self.fast_get_own_values_or_entries(
            context,
            object,
            if_call_runtime_with_fast_path,
            if_no_properties,
            collect_type,
        );
        self.return_(TNode::from_t_node_js_array(result));
        self.bind(if_no_properties);
        let native_context = self.load_native_context(context);
        let array_map = self.load_js_array_elements_map_elements_kind(ElementsKind::PACKED_ELEMENTS, native_context);
        let empty_array = self.allocate_js_array_int_ptr_t(
            ElementsKind::PACKED_ELEMENTS,
            array_map,
            self.int_ptr_constant(0),
            self.smi_constant_i32(0),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        self.return_(TNode::from_t_node_js_array(empty_array));
        self.bind(if_call_runtime_with_fast_path);
        // In slow case, we simply call runtime.
        if matches!(collect_type, CollectType::Entries) {
            self.return_(self.call_runtime_with_arg_2::<Object, JSObject>(
                FunctionId::ObjectEntries,
                TNode::from_t_node_context(context),
                object,
            ));
        } else {
            rt::dcheck!(matches!(collect_type, CollectType::Values));
            self.return_(self.call_runtime_with_arg_2::<Object, JSObject>(
                FunctionId::ObjectValues,
                TNode::from_t_node_context(context),
                object,
            ));
        }
        self.bind(if_call_runtime);
        // In slow case, we simply call runtime.
        if matches!(collect_type, CollectType::Entries) {
            self.return_(self.call_runtime_with_arg_2::<Object, JSReceiver>(
                FunctionId::ObjectEntriesSkipFastPath,
                TNode::from_t_node_context(context),
                receiver,
            ));
        } else {
            rt::dcheck!(matches!(collect_type, CollectType::Values));
            self.return_(self.call_runtime_with_arg_2::<Object, JSReceiver>(
                FunctionId::ObjectValuesSkipFastPath,
                TNode::from_t_node_context(context),
                receiver,
            ));
        }
    }

    pub unsafe fn fast_get_own_values_or_entries(
        &self,
        context: TNode<Context>,
        object: TNode<JSObject>,
        if_call_runtime_with_fast_path: Ptr<CodeAssemblerLabel>,
        if_no_properties: Ptr<CodeAssemblerLabel>,
        collect_type: CollectType,
    ) -> TNode<JSArray> {
        let native_context = self.load_native_context(context);
        let array_map = self.load_js_array_elements_map_elements_kind(ElementsKind::PACKED_ELEMENTS, native_context);
        let map = self.load_map(TNode::from_t_node_js_object(object));
        let bit_field3 = self.load_map_bit_field3(map);
        rt::object!(
            if_has_enum_cache =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_has_enum_cache =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            collect_entries =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let object_enum_length = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<i32, 0, 10, u32, { BIT_FIELD_SHIFT_0 }, { <BitField<i32, 0, 10>>::MASK_I32 }>(TNode::from_t_node_uint32_t(bit_field3))));
        let has_enum_cache = self.word_not_equal(
            TNode::from_t_node_int_ptr_t(object_enum_length),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(INVALID_ENUM_CACHE_SENTINEL as isize)),
        );
        // In case, we found enum_cache in object,
        // we use it as array_length because it has same size for
        // Object.(entries/values) result array object length.
        // So object_enum_length use less memory space than
        // NumberOfOwnDescriptorsBits value.
        // And in case, if enum_cache_not_found,
        // we call runtime and initialize enum_cache for subsequent call of
        // CSA fast path.
        self.branch_integral_t(
            TNode::from_t_node(has_enum_cache),
            if_has_enum_cache,
            if_call_runtime_with_fast_path,
            BranchHint::None,
        );
        self.bind(if_has_enum_cache);
        self.goto_if(
            TNode::from_t_node(self.word_equal(
                TNode::from_t_node_int_ptr_t(object_enum_length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            if_no_properties,
            GotoHint::None,
        );
        let values_or_entries = cast!(
            self,
            self.allocate_fixed_array_int_ptr_t(
                ElementsKind::PACKED_ELEMENTS,
                object_enum_length,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                optional_3::from_nullopt_t(NULLOPT)
            ),
            FixedArrayBase,
            FixedArray
        );
        // If in case we have enum_cache,
        // we can't detect accessor of object until loop through descriptors.
        // So if object might have accessor,
        // we will remain invalid addresses of FixedArray.
        // Because in that case, we need to jump to runtime call.
        // So the array filled by the-hole even if enum_cache exists.
        self.fill_fixed_array_with_value(
            ElementsKind::PACKED_ELEMENTS,
            values_or_entries,
            self.int_ptr_constant(0),
            object_enum_length,
            RootIndex::TheHoleValue,
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_result_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_descriptor_number = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        // Let desc be ? O.[[GetOwnProperty]](key).
        let descriptors = self.load_map_descriptors(map);
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_descriptor_number.cast(), var_result_index.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            after_loop =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            next_descriptor =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(var_descriptor_number.value()),
                TNode::from_t_node_int_ptr_t(object_enum_length),
            )),
            after_loop,
            loop_,
            BranchHint::None,
        );
        // We dont use build_fast_loop.
        // Instead, we use hand-written loop
        // because of we need to use 'continue' functionality.
        self.bind(loop_);
        {
            // Currently, we will not invoke getters,
            // so, map will not be changed.
            let descriptor_entry = var_descriptor_number.value();
            let next_key = self.load_key_by_descriptor_entry(descriptors, descriptor_entry);
            // Skip Symbols.
            self.goto_if(
                TNode::from_t_node(
                    self.base_torque_generated_exported_macros_assembler.IsSymbol(TNode::from_t_node_name(next_key)),
                ),
                next_descriptor,
                GotoHint::None,
            );
            let details = self.load_details_by_descriptor_entry(descriptors, descriptor_entry);
            let kind = self.load_property_kind(details);
            // If property is accessor, we escape fast path and call runtime.
            self.goto_if(
                TNode::from_t_node(self.is_property_kind_accessor(kind)),
                if_call_runtime_with_fast_path,
                GotoHint::None,
            );
            // If desc is not undefined and desc.[[Enumerable]] is true, then skip to
            // the next descriptor.
            self.goto_if_not(TNode::from_t_node(self.is_property_enumerable(details)), next_descriptor, GotoHint::None);
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_property_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(
                    TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant()),
                    self.base_code_assembler.p()
                )
            );
            let descriptor_name_index =
                self.to_key_index::<DescriptorArray, { DescriptorArray::ENTRY_SIZE }>(self.unsigned(
                    TNode::from_t_node_int32_t(self.truncate_int_ptr_to_int32(var_descriptor_number.value())),
                ));
            // Let value be ? Get(O, key).
            self.load_property_from_fast_object_t_node(
                TNode::from_t_node_js_object(object),
                map,
                descriptors,
                descriptor_name_index,
                details,
                var_property_value,
            );
            // If kind is "value", append value to properties.
            let mut value = var_property_value.value();
            if matches!(collect_type, CollectType::Entries) {
                // Let entry be create_array_from_list(« key, value »).
                let mut array = TNode::<JSArray>::new();
                let mut elements = TNode::<FixedArrayBase>::new();
                let mut t = self.allocate_uninitialized_js_array_with_elements(
                    ElementsKind::PACKED_ELEMENTS,
                    array_map,
                    self.smi_constant_i32(2),
                    optional_3::from_nullopt_t(NULLOPT),
                    self.int_ptr_constant(2),
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    JSArray::HEADER_SIZE,
                );
                Ptr::to(&mut tie_with_2_args(array.p(), elements.p())).assign_pair(t.p());
                self.store_fixed_array_element_object(
                    cast!(self, elements, FixedArrayBase, FixedArray),
                    0,
                    TNode::from_t_node_name(next_key),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                    CheckBounds::Always,
                );
                self.store_fixed_array_element_object(
                    cast!(self, elements, FixedArrayBase, FixedArray),
                    1,
                    value,
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                    CheckBounds::Always,
                );
                value = TNode::<Object>::from_t_node_js_array(array);
            }
            self.store_fixed_array_element_t_node_object::<IntPtrT>(
                values_or_entries,
                var_result_index.value(),
                value,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                0,
                CheckBounds::Always,
            );
            self.increment::<IntPtrT>(var_result_index, 1);
            self.goto(next_descriptor);
            self.bind(next_descriptor);
            self.increment::<IntPtrT>(var_descriptor_number, 1);
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_equal(
                    TNode::from_t_node_int_ptr_t(var_result_index.value()),
                    TNode::from_t_node_int_ptr_t(object_enum_length),
                )),
                after_loop,
                loop_,
                BranchHint::None,
            );
        }
        self.bind(after_loop);
        self.finalize_values_or_entries_js_array(
            context,
            values_or_entries,
            var_result_index.value(),
            array_map,
            if_no_properties,
        )
    }

    pub unsafe fn finalize_values_or_entries_js_array(
        &self,
        context: TNode<Context>,
        result: TNode<FixedArray>,
        size: TNode<IntPtrT>,
        array_map: TNode<Map>,
        if_empty: Ptr<CodeAssemblerLabel>,
    ) -> TNode<JSArray> {
        self.goto_if(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(size),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            if_empty,
            GotoHint::None,
        );
        let array = self.allocate_js_array_map(
            array_map,
            TNode::from_t_node_fixed_array(result),
            self.smi_tag(size),
            optional_3::from_nullopt_t(NULLOPT),
            JSArray::HEADER_SIZE,
        );
        array
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
    pub unsafe fn ObjectPrototypeHasOwnProperty(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
        rt::object!(assembler = ObjectPrototypeHasOwnPropertyAssembler::construct(state));
        state.set_initial_debug_information(
            c"ObjectPrototypeHasOwnProperty".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            330,
        );
        assembler.emit_builtin_prolog(builtin::ObjectPrototypeHasOwnProperty);
        assembler.generate_object_prototype_has_own_property_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPrototypeHasOwnPropertyAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(ObjectPrototypeHasOwnPropertyAssembler, base: ObjectBuiltinsAssembler);

impl ObjectPrototypeHasOwnPropertyAssembler {
    pub unsafe fn generate_object_prototype_has_own_property_impl(&self) {
        let object = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1885_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2098_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_966_VALUE.p() }),
        );
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_true =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_false =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            to_primitive =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Smi receivers do not have own properties, just perform to_primitive on the
        // key.
        rt::object!(
            if_objectisnotsmi =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))),
            to_primitive,
            if_objectisnotsmi,
            BranchHint::None,
        );
        self.bind(if_objectisnotsmi);
        let heap_object = cast!(self, object, Object, HeapObject);
        let map = self.load_map(heap_object);
        let instance_type = self.load_map_instance_type(map);
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<Name>,
                var_unique = TypedCodeAssemblerVariable::<Name>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_NAME as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_index = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_index.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_unique_name =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_notunique_name =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.try_to_name(key, if_index, var_index, if_unique_name, var_unique, call_runtime, if_notunique_name);
            self.bind(if_unique_name);
            self.try_has_own_property(
                heap_object,
                map,
                TNode::from_t_node_uint16_t(instance_type),
                var_unique.value(),
                return_true,
                return_false,
                call_runtime,
            );
            self.bind(if_index);
            self.try_lookup_element(
                heap_object,
                map,
                TNode::from_t_node_uint16_t(instance_type),
                var_index.value(),
                return_true,
                return_false,
                return_false,
                call_runtime,
            );
            self.bind(if_notunique_name);
            rt::object!(
                not_in_string_table =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.try_internalize_string(
                cast!(self, key, Object, String),
                if_index,
                var_index,
                if_unique_name,
                var_unique,
                not_in_string_table,
                call_runtime,
            );
            self.bind(not_in_string_table);
            // If the string was not found in the string table, then no regular
            // object can have a property with that name, so return |false|.
            // "Special API objects" with interceptors must take the slow path.
            self.branch_integral_t(
                TNode::from_t_node(self.is_special_receiver_instance_type(TNode::from_t_node_uint16_t(instance_type))),
                call_runtime,
                return_false,
                BranchHint::None,
            );
        }
        self.bind(to_primitive);
        self.goto_if(
            TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsNumber(key)),
            return_false,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_name(cast!(self, key, Object, HeapObject))),
            return_false,
            call_runtime,
            BranchHint::None,
        );
        self.bind(return_true);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(return_false);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
        self.bind(call_runtime);
        self.return_(self.call_runtime_with_2_args::<Object>(
            FunctionId::ObjectHasOwnProperty,
            TNode::from_t_node_context(context),
            object,
            key,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ObjectBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_27,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ObjectPrototypeHasOwnPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectPrototypeHasOwnPropertyAssembler) {
        ObjectPrototypeHasOwnPropertyAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.assign
    pub unsafe fn ObjectAssign(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-object.assign
        rt::object!(assembler = ObjectAssignAssembler::construct(state));
        state.set_initial_debug_information(c"ObjectAssign".p(), c"../../src/builtins/builtins-object-gen.cc".p(), 400);
        assembler.emit_builtin_prolog(builtin::ObjectAssign);
        assembler.generate_object_assign_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAssignAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(ObjectAssignAssembler, base: ObjectBuiltinsAssembler);

impl ObjectAssignAssembler {
    pub unsafe fn generate_object_assign_impl(&self) {
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109::JSActualArgumentsCount,
            )));
        rt::local!(args = CodeStubArguments::construct(self.base.base.p(), argc));
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_557_VALUE.p() }),
        );
        let target = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(0));
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            slow_path_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(1), self.base_code_assembler.p())
        );
        // 1. Let to be ? ToObject(target).
        let mut to = self.to_object_inline(context, target);
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // 2. If only one argument was passed, return to.
        let args_length = args.get_length_without_receiver();
        self.goto_if(
            TNode::from_t_node(self.uint_ptr_less_than_or_equal(
                TNode::from_t_node_int_ptr_t(args_length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1)),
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
            done_fast_path =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            slow_path =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_force_slow_path(slow_path);
        {
            rt::object!(
                fall_through_slow_path =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // First, evaluate the first source object.
            let source = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(1));
            self.goto_if(TNode::from_t_node(self.is_null_or_undefined(source)), done_fast_path, GotoHint::None);
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_result_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.int_ptr_constant(0), self.base_code_assembler.p())
            );
            let from = self.to_object_inline(context, source);
            let from_map = self.load_map(TNode::from_t_node_js_receiver(from));
            // For the fast case we want the source to be a JSObject.
            self.goto_if_not(TNode::from_t_node(self.is_js_object_map(from_map)), slow_path, GotoHint::None);
            let to_map = self.load_map(TNode::from_t_node_js_receiver(to));
            // Chances that the fast cloning is possible is very low in case source
            // and target maps belong to different native contexts (the only case
            // it'd work is if the |from| object doesn't have enumerable properties)
            // or if one of them is a remote JS object.
            // TODO(olivf): Re-Evaluate this once we have a representation for "no
            // enumerable properties" state in an Object.assign sidestep transition.
            let to_meta_map = self.load_map(TNode::from_t_node_map(to_map));
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_map(self.load_map(TNode::from_t_node_map(from_map))),
                    TNode::from_t_node_map(to_meta_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1504_VALUE.p() }),
                )),
                slow_path,
                GotoHint::None,
            );
            // For the fast case we want the target to be a fresh empty object
            // literal from current context.
            // TODO(olivf): consider extending the fast path to a case when source
            // and target objects are from the same context but not necessarily from
            // current one.
            let native_context = self.load_native_context(context);
            let empty_object_literal_map = self.load_object_function_initial_map(native_context);
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_map(to_map),
                    TNode::from_t_node_map(empty_object_literal_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1883_VALUE.p() }),
                )),
                slow_path,
                GotoHint::None,
            );
            // Double-check that the meta map is not contextless.
            // Chances are very slim that cloning is possible if we have different
            // instance sizes.
            // TODO(olivf): Re-Evaluate this once we have a faster target map lookup
            // that does not need to go through the runtime.
            let from_inst_size = self.load_map_instance_size_in_words(from_map);
            let to_inst_size = self.load_map_instance_size_in_words(to_map);
            self.goto_if_not(
                TNode::from_t_node(self.int_ptr_equal(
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
            let target_field3 = self.load_map_bit_field3(to_map);
            let field3_descriptors_and_extensible_mask = self.uint32_constant(
                <BitField<i32, 10, 10>>::MASK_I32
                    | <BitField<bool, 27, 1>>::MASK_BOOL
                    | (<BitField<bool, 21, 1>>::MASK_BOOL
                        | <BitField<bool, 24, 1>>::MASK_BOOL
                        | <BitField<bool, 20, 1>>::MASK_BOOL),
            );
            // If the masked field3 equals the extensible bit, then the number of
            // descriptors was 0 -- which is what we need here.
            self.goto_if_not(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint32_t(
                        self.uint32_constant(<BitField<bool, 27, 1>>::encode::<{ BIT_FIELD_SHIFT_27 }>(true)),
                    ),
                    TNode::from_t_node_uint32_t(
                        self.word32_and_uint32_t(target_field3, field3_descriptors_and_extensible_mask),
                    ),
                )),
                slow_path,
                GotoHint::None,
            );
            // Check that the source is in fastmode, not a prototype and not deprecated.
            let source_field3 = self.load_map_bit_field3(from_map);
            let field3_exclusion_mask_const = self.uint32_constant(field3_exclusion_mask);
            self.goto_if_not(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint32_t(self.uint32_constant(0)),
                    TNode::from_t_node_uint32_t(self.word32_and_uint32_t(source_field3, field3_exclusion_mask_const)),
                )),
                slow_path,
                GotoHint::None,
            );
            // TODO(olivf): We could support the case when the `to` has elements, but
            // the source doesn't. But there is a danger of then caching an invalid
            // transition when the converse happens later.
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_fixed_array_base(self.load_elements(cast!(self, to, JSReceiver, JSObject))),
                    TNode::from_t_node_fixed_array_read_only(self.empty_fixed_array_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1916_VALUE.p() }),
                )),
                slow_path,
                GotoHint::None,
            );
            // Ensure the properties field is not used to store a hash.
            let properties = TNode::<Object>::from_t_node_fixed_array_base_union(
                self.base_torque_generated_exported_macros_assembler.LoadJSReceiverPropertiesOrHash(to),
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(properties))),
                slow_path,
                GotoHint::None,
            );
            rt::object!(
                continue_fast_path =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                runtime_map_lookup =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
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
                    self.base_code_assembler.p()
                )
            );
            // First check if we have a transition array.
            let maybe_transitions = self.load_maybe_weak_object_field(
                TNode::from_t_node_map(from_map),
                offset_of!(Map, transitions_or_prototype_info) as i32,
            );
            let maybe_transitions2 = self.get_heap_object_if_strong(maybe_transitions, runtime_map_lookup);
            self.goto_if_not(
                TNode::from_t_node(self.is_transition_array_map(
                    TNode::from_t_node_map(self.load_map(maybe_transitions2)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1697_VALUE.p() }),
                )),
                runtime_map_lookup,
                GotoHint::None,
            );
            let transitions = cast!(self, maybe_transitions2, HeapObject, WeakFixedArray);
            let side_step_transitions = cast!(
                self,
                self.load_weak_fixed_array_element(
                    transitions,
                    self.int_ptr_constant(TransitionArray::SIDE_STEP_TRANSITIONS_INDEX as isize),
                    0
                ),
                MaybeObject,
                Object
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(side_step_transitions))),
                runtime_map_lookup,
                GotoHint::None,
            );
            let maybe_target_map = self.load_weak_fixed_array_element(
                cast!(self, side_step_transitions, Object, WeakFixedArray),
                self.int_ptr_constant(SideStepTransition::index_of(SideStepTransitionKind::ObjectAssign) as isize),
                0,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_maybe_object(maybe_target_map),
                    TNode::from_t_node_smi(self.smi_constant_smi(SideStepTransition::UNREACHABLE)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1717_VALUE.p() }),
                )),
                slow_path,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_maybe_object(maybe_target_map),
                    TNode::from_t_node_smi(self.smi_constant_smi(SideStepTransition::EMPTY)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_869_VALUE.p() }),
                )),
                runtime_map_lookup,
                GotoHint::None,
            );
            let target_map = cast!(
                self,
                self.get_heap_object_assume_weak_with_if_cleared(maybe_target_map, runtime_map_lookup),
                HeapObject,
                Map
            );
            self.goto_if(TNode::from_t_node(self.is_deprecated_map(target_map)), runtime_map_lookup, GotoHint::None);
            let maybe_validity_cell = self.load_weak_fixed_array_element(
                cast!(self, side_step_transitions, Object, WeakFixedArray),
                self.int_ptr_constant(
                    SideStepTransition::index_of(SideStepTransitionKind::ObjectAssignValidityCell) as isize
                ),
                0,
            );
            let validity_cell = cast!(
                self,
                self.get_heap_object_assume_weak_with_if_cleared(maybe_validity_cell, runtime_map_lookup),
                HeapObject,
                Cell
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object_union_heap_object(
                        self.base_torque_generated_exported_macros_assembler.LoadCellMaybeValue(validity_cell),
                    ),
                    TNode::from_t_node_maybe_object(self.prototype_chain_invalid_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_333_VALUE.p() }),
                )),
                runtime_map_lookup,
                GotoHint::None,
            );
            clone_map.assign(target_map);
            self.goto(continue_fast_path);
            self.bind(runtime_map_lookup);
            let maybe_clone_map = cast!(
                self,
                self.call_runtime_with_2_args_2::<Object, JSReceiver, JSReceiver>(
                    FunctionId::ObjectAssignTryFastcase,
                    TNode::from_t_node_context(context),
                    from,
                    to
                ),
                Object,
                HeapObject
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(maybe_clone_map),
                    TNode::from_t_node_undefined_read_only(self.undefined_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1789_VALUE.p() }),
                )),
                slow_path,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(maybe_clone_map),
                    TNode::from_t_node_true_read_only(self.true_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1936_VALUE.p() }),
                )),
                done_fast_path,
                GotoHint::None,
            );
            clone_map.assign(cast!(self, maybe_clone_map, HeapObject, Map));
            self.goto(continue_fast_path);
            self.bind(continue_fast_path);
            // target_is_new
            self.fast_clone_js_object(
                TNode::from_t_node_js_receiver(from),
                from_map,
                clone_map.value(),
                {
                    let to = to.p();
                    move |map: TNode<Map>,
                          properties: TNode<Union<FixedArray, PropertyArray>>,
                          elements: TNode<FixedArray>|
                          -> TNode<JSReceiver> {
                        self.store_map(TNode::from_t_node_js_receiver(*to), clone_map.value());
                        self.base_torque_generated_exported_macros_assembler.StoreJSReceiverPropertiesOrHash(
                            *to,
                            TNodeFixedArrayBase::from_t_node_fixed_array_union_fixed_array(properties),
                        );
                        self.base_torque_generated_exported_macros_assembler.StoreJSObjectElements(
                            cast!(self, *to, JSReceiver, JSObject),
                            TNode::from_t_node_fixed_array(elements),
                        );
                        *to
                    }
                },
                false,
            );
            self.goto(done_fast_path);
            self.bind(done_fast_path);
            // If the fast path above succeeded we must skip assigning the first source
            // object in the generic implementation below.
            slow_path_index.assign(self.int_ptr_constant(2));
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_greater_than(
                    TNode::from_t_node_int_ptr_t(args_length),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(2)),
                )),
                slow_path,
                done,
                BranchHint::None,
            );
        }
        self.bind(slow_path);
        // 3. Let sources be the List of argument values starting with the
        //    second argument.
        // 4. For each element nextSource of sources, in ascending index order,
        {
            rt::object!(
                function<*const __policy_storage, *mut TNode<JSAny>>,
                t = function::<*const __policy_storage, *mut TNode<JSAny>>::construct::<GenerateObjectAssignImplClosure>(
                    GenerateObjectAssignImplClosure { this_: self.p(), context, to }
                )
            );
            args.for_each(t, slow_path_index.value(), TNode::new());
        }
        self.goto(done);
        // 5. Return to.
        self.bind(done);
        args.pop_and_return(TNode::from_t_node_js_receiver(to));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateObjectAssignImplClosure {
    pub this_: Ptr<ObjectAssignAssembler>,
    pub context: TNode<Context>,
    pub to: TNode<JSReceiver>,
}

impl GenerateObjectAssignImplClosure {
    #[inline]
    pub unsafe fn call(&self, next_source: TNode<Object>) {
        self.this_.call_builtin_with_2_args::<Object, JSReceiver, Object>(
            builtin::SetDataProperties,
            TNode::from_t_node_context(self.context),
            self.to,
            next_source,
        );
    }
}

impl ObjectAssignAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ObjectBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-object.assign
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-object.assign
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_109,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-object.assign
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for ObjectAssignAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectAssignAssembler) { ObjectAssignAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.keys
    pub unsafe fn ObjectKeys(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-object.keys
        rt::object!(assembler = ObjectKeysAssembler::construct(state));
        state.set_initial_debug_information(c"ObjectKeys".p(), c"../../src/builtins/builtins-object-gen.cc".p(), 629);
        assembler.emit_builtin_prolog(builtin::ObjectKeys);
        assembler.generate_object_keys_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectKeysAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(ObjectKeysAssembler, base: ObjectBuiltinsAssembler);

impl ObjectKeysAssembler {
    pub unsafe fn generate_object_keys_impl(&self) {
        let object = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_57::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_29_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_57::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_73_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_length = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArrayBase>,
            var_elements = TypedCodeAssemblerVariable::<FixedArrayBase>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_empty = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_empty_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_fast = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_join = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Check if the {object} has a usable enum cache.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))),
            if_slow,
            GotoHint::None,
        );
        let object_map = self.load_map(cast!(self, object, Object, HeapObject));
        let object_bit_field3 = self.load_map_bit_field3(object_map);
        let object_enum_length = self
            .decode_word_from_word32::<i32, 0, 10, u32, { BIT_FIELD_SHIFT_0 }, { <BitField<i32, 0, 10>>::MASK_I32 }>(
                TNode::from_t_node_uint32_t(object_bit_field3),
            );
        self.goto_if(
            TNode::from_t_node(self.word_equal(
                TNode::from_t_node_uint_ptr_t(object_enum_length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(INVALID_ENUM_CACHE_SENTINEL as isize)),
            )),
            if_slow,
            GotoHint::None,
        );
        // Ensure that the {object} doesn't have any elements.
        let object_elements = self.load_elements(cast!(self, object, Object, JSObject));
        self.goto_if(
            TNode::from_t_node(self.is_empty_fixed_array(
                TNode::from_t_node_fixed_array_base(object_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1972_VALUE.p() }),
            )),
            if_empty_elements,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_empty_slow_element_dictionary(
                TNode::from_t_node_fixed_array_base(object_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_252_VALUE.p() }),
            )),
            if_empty_elements,
            if_slow,
            BranchHint::None,
        );
        // Check whether there are enumerable properties.
        self.bind(if_empty_elements);
        self.branch_integral_t(
            TNode::from_t_node(self.word_equal(
                TNode::from_t_node_uint_ptr_t(object_enum_length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            if_empty,
            if_fast,
            BranchHint::None,
        );
        // TODO(solanes): These if_xxx here and below seem to be quite similar for
        // ObjectKeys and for ObjectGetOwnPropertyNames. In particular, if_fast seem
        // to be the exact same.
        self.bind(if_fast);
        // The {object} has a usable enum cache, use that.
        let object_descriptors = self.load_map_descriptors(object_map);
        let object_enum_cache = self.load_object_field_as::<EnumCache, MachineTypeOf_2<EnumCache>>(
            TNode::from_t_node_descriptor_array(object_descriptors),
            offset_of!(DescriptorArray, enum_cache) as i32,
        );
        let object_enum_keys = self.load_object_field_as::<FixedArrayBase, MachineTypeOf_2<FixedArrayBase>>(
            TNode::<HeapObject>::from_t_node_enum_cache(object_enum_cache),
            offset_of!(EnumCache, keys) as i32,
        );
        // Allocate a JSArray and copy the elements from the {object_enum_keys}.
        let mut array = TNode::<JSArray>::new();
        let mut elements = TNode::<FixedArrayBase>::new();
        let native_context = self.load_native_context(context);
        let array_map = self.load_js_array_elements_map_elements_kind(ElementsKind::PACKED_ELEMENTS, native_context);
        let object_enum_length_intptr = self.signed_word_t(TNode::from_t_node_uint_ptr_t(object_enum_length));
        let array_length = self.smi_tag(object_enum_length_intptr);
        let mut t = self.allocate_uninitialized_js_array_with_elements(
            ElementsKind::PACKED_ELEMENTS,
            array_map,
            array_length,
            optional_3::from_nullopt_t(NULLOPT),
            object_enum_length_intptr,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            JSArray::HEADER_SIZE,
        );
        Ptr::to(&mut tie_with_2_args(array.p(), elements.p())).assign_pair(t.p());
        self.copy_fixed_array_elements(
            ElementsKind::PACKED_ELEMENTS,
            object_enum_keys,
            elements,
            object_enum_length_intptr,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        self.return_(TNode::from_t_node_js_array(array));
        self.bind(if_empty);
        // The {object} doesn't have any enumerable keys.
        var_length.assign(self.smi_constant_i32(0));
        var_elements
            .assign(TNode::<FixedArrayBase>::from_t_node_fixed_array_read_only(self.empty_fixed_array_constant()));
        self.goto(if_join);
        self.bind(if_slow);
        // Let the runtime compute the elements.
        let mut elements = cast!(
            self,
            self.call_runtime_with_arg::<Object>(FunctionId::ObjectKeys, TNode::from_t_node_context(context), object),
            Object,
            FixedArray
        );
        var_length.assign(self.convert_uint32_t_uint32_t_smi(self.load_object_field_as_2::<Uint32T>(
            TNode::from_t_node_fixed_array(elements),
            offset_of!(FixedArray, base.base.length) as i32,
        )));
        var_elements.assign(TNode::<FixedArrayBase>::from_t_node_fixed_array(elements));
        self.goto(if_join);
        self.bind(if_join);
        // Wrap the elements into a proper JSArray and return that.
        let native_context = self.load_native_context(context);
        let array_map = self.load_js_array_elements_map_elements_kind(ElementsKind::PACKED_ELEMENTS, native_context);
        let mut array = self.allocate_js_array_map(
            array_map,
            var_elements.value(),
            var_length.value(),
            optional_3::from_nullopt_t(NULLOPT),
            JSArray::HEADER_SIZE,
        );
        self.return_(TNode::from_t_node_js_array(array));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ObjectBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-object.keys
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_57,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-object.keys
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ObjectKeysAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectKeysAssembler) { ObjectKeysAssembler::destroy(&*this) }
}

impl Generate {
    /// https://github.com/tc39/proposal-accessible-object-hasownproperty
    pub unsafe fn ObjectHasOwn(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://github.com/tc39/proposal-accessible-object-hasownproperty
        rt::object!(assembler = ObjectHasOwnAssembler::construct(state));
        state.set_initial_debug_information(c"ObjectHasOwn".p(), c"../../src/builtins/builtins-object-gen.cc".p(), 720);
        assembler.emit_builtin_prolog(builtin::ObjectHasOwn);
        assembler.generate_object_has_own_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHasOwnAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(ObjectHasOwnAssembler, base: ObjectBuiltinsAssembler);

impl ObjectHasOwnAssembler {
    pub unsafe fn generate_object_has_own_impl(&self) {
        // Object.prototype.hasOwnProperty()
        // 1. Let obj be ? ToObject(O).
        // 2. Let key be ? ToPropertyKey(P).
        // 3. Return ? HasOwnProperty(obj, key).
        //
        // ObjectPrototypeHasOwnProperty has similar semantics with steps 1 and 2
        // swapped. We check if ToObject can fail and delegate the rest of the
        // execution to ObjectPrototypeHasOwnProperty.

        let target = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::JSTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_413_VALUE.p() }),
        );
        let new_target = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_678_VALUE.p() }),
        );
        let object = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1142_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1507_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1386_VALUE.p() }),
        );
        // ToObject can only fail when object is undefined or null.
        rt::object!(
            undefined_or_null =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_undefined_nor_null =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_null_or_undefined(object)),
            undefined_or_null,
            not_undefined_nor_null,
            BranchHint::None,
        );
        self.bind(undefined_or_null);
        self.throw_type_error(context, MessageTemplate::UndefinedOrNullToObject, Ptr::null(), Ptr::null());
        self.bind(not_undefined_nor_null);
        self.return_(self.call_js_builtin(
            builtin::ObjectPrototypeHasOwnProperty,
            context,
            target,
            optional_3::from_value_2(new_target),
            object,
            key,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ObjectBuiltinsAssembler::construct(self, state);
        // https://github.com/tc39/proposal-accessible-object-hasownproperty
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_9,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://github.com/tc39/proposal-accessible-object-hasownproperty
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ObjectHasOwnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectHasOwnAssembler) { ObjectHasOwnAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
    pub unsafe fn ObjectGetOwnPropertyNames(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
        rt::object!(assembler = ObjectGetOwnPropertyNamesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ObjectGetOwnPropertyNames".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            750,
        );
        assembler.emit_builtin_prolog(builtin::ObjectGetOwnPropertyNames);
        assembler.generate_object_get_own_property_names_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectGetOwnPropertyNamesAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(ObjectGetOwnPropertyNamesAssembler, base: ObjectBuiltinsAssembler);

impl ObjectGetOwnPropertyNamesAssembler {
    pub unsafe fn generate_object_get_own_property_names_impl(&self) {
        let object = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_56::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1597_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_56::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_454_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_length = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArrayBase>,
            var_elements = TypedCodeAssemblerVariable::<FixedArrayBase>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_empty = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_empty_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_fast = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            try_fast = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_join = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Take the slow path if the {object} is_custom_elements_receiver_instance_type or
        // has any elements.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))),
            if_slow,
            GotoHint::None,
        );
        let object_map = self.load_map(cast!(self, object, Object, HeapObject));
        let instance_type = self.load_map_instance_type(object_map);
        self.goto_if(
            TNode::from_t_node(
                self.is_custom_elements_receiver_instance_type(TNode::from_t_node_uint16_t(instance_type)),
            ),
            if_slow,
            GotoHint::None,
        );
        let object_elements = self.load_elements(cast!(self, object, Object, JSObject));
        self.goto_if(
            TNode::from_t_node(self.is_empty_fixed_array(
                TNode::from_t_node_fixed_array_base(object_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1656_VALUE.p() }),
            )),
            if_empty_elements,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_empty_slow_element_dictionary(
                TNode::from_t_node_fixed_array_base(object_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1160_VALUE.p() }),
            )),
            if_empty_elements,
            if_slow,
            BranchHint::None,
        );
        // Check if the {object} has a usable enum cache.
        self.bind(if_empty_elements);
        let object_bit_field3 = self.load_map_bit_field3(object_map);
        let object_enum_length = self
            .decode_word_from_word32::<i32, 0, 10, u32, { BIT_FIELD_SHIFT_0 }, { <BitField<i32, 0, 10>>::MASK_I32 }>(
                TNode::from_t_node_uint32_t(object_bit_field3),
            );
        self.goto_if(
            TNode::from_t_node(self.word_equal(
                TNode::from_t_node_uint_ptr_t(object_enum_length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(INVALID_ENUM_CACHE_SENTINEL as isize)),
            )),
            try_fast,
            GotoHint::None,
        );
        // Check whether all own properties are enumerable.
        let number_descriptors = self
            .decode_word_from_word32::<i32, 10, 10, u32, { BIT_FIELD_SHIFT_10 }, { <BitField<i32, 10, 10>>::MASK_I32 }>(
                TNode::from_t_node_uint32_t(object_bit_field3),
            );
        self.goto_if_not(
            TNode::from_t_node(self.word_equal(
                TNode::from_t_node_uint_ptr_t(object_enum_length),
                TNode::from_t_node_uint_ptr_t(number_descriptors),
            )),
            if_slow,
            GotoHint::None,
        );
        // Check whether there are enumerable properties.
        self.branch_integral_t(
            TNode::from_t_node(self.word_equal(
                TNode::from_t_node_uint_ptr_t(object_enum_length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            if_empty,
            if_fast,
            BranchHint::None,
        );
        // TODO(solanes): These if_xxx here and below seem to be quite similar for
        // ObjectKeys and for ObjectGetOwnPropertyNames. In particular, if_fast seem
        // to be the exact same.
        self.bind(if_fast);
        // The {object} has a usable enum cache and all own properties are
        // enumerable, use that.
        let object_descriptors = self.load_map_descriptors(object_map);
        let object_enum_cache = self.load_object_field_as::<EnumCache, MachineTypeOf_2<EnumCache>>(
            TNode::from_t_node_descriptor_array(object_descriptors),
            offset_of!(DescriptorArray, enum_cache) as i32,
        );
        let object_enum_keys = self.load_object_field_as::<FixedArrayBase, MachineTypeOf_2<FixedArrayBase>>(
            TNode::<HeapObject>::from_t_node_enum_cache(object_enum_cache),
            offset_of!(EnumCache, keys) as i32,
        );
        // Allocate a JSArray and copy the elements from the {object_enum_keys}.
        let mut array = TNode::<JSArray>::new();
        let mut elements = TNode::<FixedArrayBase>::new();
        let native_context = self.load_native_context(context);
        let array_map = self.load_js_array_elements_map_elements_kind(ElementsKind::PACKED_ELEMENTS, native_context);
        let object_enum_length_intptr = self.signed_word_t(TNode::from_t_node_uint_ptr_t(object_enum_length));
        let array_length = self.smi_tag(object_enum_length_intptr);
        let mut t = self.allocate_uninitialized_js_array_with_elements(
            ElementsKind::PACKED_ELEMENTS,
            array_map,
            array_length,
            optional_3::from_nullopt_t(NULLOPT),
            object_enum_length_intptr,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            JSArray::HEADER_SIZE,
        );
        Ptr::to(&mut tie_with_2_args(array.p(), elements.p())).assign_pair(t.p());
        self.copy_fixed_array_elements(
            ElementsKind::PACKED_ELEMENTS,
            object_enum_keys,
            elements,
            object_enum_length_intptr,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        self.return_(TNode::from_t_node_js_array(array));
        self.bind(try_fast);
        // Let the runtime compute the elements and try initializing enum cache.
        let mut elements = cast!(
            self,
            self.call_runtime_with_arg::<Object>(
                FunctionId::ObjectGetOwnPropertyNamesTryFast,
                TNode::from_t_node_context(context),
                object
            ),
            Object,
            FixedArray
        );
        var_length.assign(self.convert_uint32_t_uint32_t_smi(self.load_object_field_as_2::<Uint32T>(
            TNode::from_t_node_fixed_array(elements),
            offset_of!(FixedArray, base.base.length) as i32,
        )));
        var_elements.assign(TNode::<FixedArrayBase>::from_t_node_fixed_array(elements));
        self.goto(if_join);
        self.bind(if_empty);
        // The {object} doesn't have any enumerable keys.
        var_length.assign(self.smi_constant_i32(0));
        var_elements
            .assign(TNode::<FixedArrayBase>::from_t_node_fixed_array_read_only(self.empty_fixed_array_constant()));
        self.goto(if_join);
        self.bind(if_slow);
        // Let the runtime compute the elements.
        let mut elements = cast!(
            self,
            self.call_runtime_with_arg::<Object>(
                FunctionId::ObjectGetOwnPropertyNames,
                TNode::from_t_node_context(context),
                object
            ),
            Object,
            FixedArray
        );
        var_length.assign(self.convert_uint32_t_uint32_t_smi(self.load_object_field_as_2::<Uint32T>(
            TNode::from_t_node_fixed_array(elements),
            offset_of!(FixedArray, base.base.length) as i32,
        )));
        var_elements.assign(TNode::<FixedArrayBase>::from_t_node_fixed_array(elements));
        self.goto(if_join);
        self.bind(if_join);
        // Wrap the elements into a proper JSArray and return that.
        let native_context = self.load_native_context(context);
        let array_map = self.load_js_array_elements_map_elements_kind(ElementsKind::PACKED_ELEMENTS, native_context);
        let mut array = self.allocate_js_array_map(
            array_map,
            var_elements.value(),
            var_length.value(),
            optional_3::from_nullopt_t(NULLOPT),
            JSArray::HEADER_SIZE,
        );
        self.return_(TNode::from_t_node_js_array(array));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ObjectBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_56,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ObjectGetOwnPropertyNamesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectGetOwnPropertyNamesAssembler) {
        ObjectGetOwnPropertyNamesAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ObjectValues(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ObjectValuesAssembler::construct(state));
        state.set_initial_debug_information(c"ObjectValues".p(), c"../../src/builtins/builtins-object-gen.cc".p(), 861);
        assembler.emit_builtin_prolog(builtin::ObjectValues);
        assembler.generate_object_values_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectValuesAssembler {
    pub base: ObjectEntriesValuesBuiltinsAssembler,
}

rt::derives!(ObjectValuesAssembler, base: ObjectEntriesValuesBuiltinsAssembler);

impl ObjectValuesAssembler {
    pub unsafe fn generate_object_values_impl(&self) {
        let object =
            self.unchecked_parameter::<JSObject>(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_58::Object);
        let context =
            self.unchecked_parameter::<Context>(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_58::Context);
        self.get_own_values_or_entries(context, TNode::from_t_node_js_object(object), CollectType::Values);
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectEntriesValuesBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ObjectEntriesValuesBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_58,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for ObjectValuesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectValuesAssembler) { ObjectValuesAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ObjectEntries(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ObjectEntriesAssembler::construct(state));
        state.set_initial_debug_information(
            c"ObjectEntries".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            867,
        );
        assembler.emit_builtin_prolog(builtin::ObjectEntries);
        assembler.generate_object_entries_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectEntriesAssembler {
    pub base: ObjectEntriesValuesBuiltinsAssembler,
}

rt::derives!(ObjectEntriesAssembler, base: ObjectEntriesValuesBuiltinsAssembler);

impl ObjectEntriesAssembler {
    pub unsafe fn generate_object_entries_impl(&self) {
        let object =
            self.unchecked_parameter::<JSObject>(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_55::Object);
        let context =
            self.unchecked_parameter::<Context>(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_55::Context);
        self.get_own_values_or_entries(context, TNode::from_t_node_js_object(object), CollectType::Entries);
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectEntriesValuesBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ObjectEntriesValuesBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_55,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for ObjectEntriesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectEntriesAssembler) { ObjectEntriesAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.prototype.isprototypeof
    pub unsafe fn ObjectPrototypeIsPrototypeOf(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-object.prototype.isprototypeof
        rt::object!(assembler = ObjectPrototypeIsPrototypeOfAssembler::construct(state));
        state.set_initial_debug_information(
            c"ObjectPrototypeIsPrototypeOf".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            874,
        );
        assembler.emit_builtin_prolog(builtin::ObjectPrototypeIsPrototypeOf);
        assembler.generate_object_prototype_is_prototype_of_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPrototypeIsPrototypeOfAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(ObjectPrototypeIsPrototypeOfAssembler, base: ObjectBuiltinsAssembler);

impl ObjectPrototypeIsPrototypeOfAssembler {
    pub unsafe fn generate_object_prototype_is_prototype_of_impl(&self) {
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1581_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_183_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_50_VALUE.p() }),
        );
        rt::object!(
            if_receiverisnullorundefined =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_valueisnotreceiver =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // We only check whether {value} is a Smi here, so that the
        // prototype chain walk below can safely access the {value}s
        // map. We don't rule out Primitive {value}s, since all of
        // them have null as their prototype, so the chain walk below
        // immediately aborts and returns false anyways.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
            if_valueisnotreceiver,
            GotoHint::None,
        );
        let value_heap_object = cast!(self, value, Object, HeapObject);
        // Check if {receiver} is either null or undefined and in that case,
        // invoke the ToObject builtin, which raises the appropriate error.
        // Otherwise we don't need to invoke ToObject, since {receiver} is
        // either already a JSReceiver, in which case ToObject is a no-op,
        // or it's a Primitive and ToObject would allocate a fresh
        // JSPrimitiveWrapper wrapper, which wouldn't be identical to any existing
        // JSReceiver found in the prototype chain of {value}, hence it will return
        // false no matter if we search for the Primitive {receiver} or
        // a newly allocated JSPrimitiveWrapper wrapper for {receiver}.
        self.goto_if(
            TNode::from_t_node(self.is_null(
                receiver,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_961_VALUE.p() }),
            )),
            if_receiverisnullorundefined,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                receiver,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1734_VALUE.p() }),
            )),
            if_receiverisnullorundefined,
            GotoHint::None,
        );
        // Loop through the prototype chain looking for the {receiver}.
        self.return_(TNode::from_t_node_boolean(self.has_in_prototype_chain(context, value_heap_object, receiver)));
        self.bind(if_receiverisnullorundefined);
        // If {value} is a primitive HeapObject, we need to return
        // false instead of throwing an exception per order of the
        // steps in the specification, so check that first here.
        self.goto_if_not(
            TNode::from_t_node(self.js_any_is_not_primitive(value_heap_object)),
            if_valueisnotreceiver,
            GotoHint::None,
        );
        // Simulate the ToObject invocation on {receiver}.
        self.to_object(context, receiver);
        self.unreachable();
        self.bind(if_valueisnotreceiver);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ObjectBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-object.prototype.isprototypeof
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_28,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-object.prototype.isprototypeof
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ObjectPrototypeIsPrototypeOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectPrototypeIsPrototypeOfAssembler) {
        ObjectPrototypeIsPrototypeOfAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ObjectToString(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ObjectToStringAssembler::construct(state));
        state.set_initial_debug_information(
            c"ObjectToString".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            923,
        );
        assembler.emit_builtin_prolog(builtin::ObjectToString);
        assembler.generate_object_to_string_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(ObjectToStringAssembler, base: ObjectBuiltinsAssembler);

impl ObjectToStringAssembler {
    pub unsafe fn generate_object_to_string_impl(&self) {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_default = TypedCodeAssemblerVariable::<String>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSAnyNotSmi>,
            var_holder = TypedCodeAssemblerVariable::<JSAnyNotSmi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY_NOT_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_holder_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            checkstringtag =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_arguments =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_array = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_boolean =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_date = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_error = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_function =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_number = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_object =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_primitive =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_proxy = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_holder.cast(), var_holder_map.cast()]),
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_regexp =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_string =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_symbol = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_value = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_bigint = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let receiver = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_64::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1125_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_64::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_395_VALUE.p() }),
        );
        // This is arranged to check the likely cases first.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(receiver))),
            if_number,
            GotoHint::None,
        );
        let mut receiver_heap_object = cast!(self, receiver, JSAny, JSAnyNotSmi);
        let mut receiver_map = self.load_map(TNode::from_t_node_js_any_not_smi(receiver_heap_object));
        var_holder.assign(receiver_heap_object);
        var_holder_map.assign(receiver_map);
        let receiver_instance_type = self.load_map_instance_type(receiver_map);
        self.goto_if(
            TNode::from_t_node(self.is_primitive_instance_type(TNode::from_t_node_uint16_t(receiver_instance_type))),
            if_primitive,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_function_instance_type(TNode::from_t_node_uint16_t(receiver_instance_type))),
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
        rt::local!(case_labels, [Ptr<CodeAssemblerLabel>; 10]);
        rt::local!(case_values, [i32; 10]);
        for i in 0..num_cases {
            *case_labels.cast::<Ptr<CodeAssemblerLabel>>().add(i).m() =
                jump_table.p().cast::<GenerateObjectToStringImplStruct>().add(i).label;
            *case_values.cast::<i32>().add(i).m() =
                jump_table.p().cast::<GenerateObjectToStringImplStruct>().add(i).value as i32;
        }
        self.switch_i32(
            receiver_instance_type.to_node_ptr(),
            if_object,
            case_values.cast(),
            case_labels.cast(),
            rt::len(case_values),
        );
        self.bind(if_arguments);
        var_default
            .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.arguments_to_string_constant()));
        self.goto(checkstringtag);
        self.bind(if_array);
        var_default.assign(TNode::<String>::from_t_node_internalized_string_read_only(self.array_to_string_constant()));
        self.goto(checkstringtag);
        self.bind(if_boolean);
        let native_context = self.load_native_context(context);
        let boolean_constructor = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::BOOLEAN_FUNCTION_INDEX as i32
            ),
            Object,
            JSFunction
        );
        let boolean_initial_map = cast!(self, self.load_js_function_prototype_or_initial_map(boolean_constructor), Union4<JSReceiver, Map, Tuple2, TheHole>, Map);
        let boolean_prototype = self.load_map_prototype(boolean_initial_map);
        var_default
            .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.boolean_to_string_constant()));
        var_holder.assign(TNode::<JSAnyNotSmi>::from_t_node_js_prototype(boolean_prototype));
        var_holder_map.assign(self.load_map(TNode::from_t_node_js_prototype(boolean_prototype)));
        self.goto(checkstringtag);
        self.bind(if_date);
        var_default.assign(TNode::<String>::from_t_node_internalized_string_read_only(self.date_to_string_constant()));
        self.goto(checkstringtag);
        self.bind(if_error);
        var_default.assign(TNode::<String>::from_t_node_internalized_string_read_only(self.error_to_string_constant()));
        self.goto(checkstringtag);
        self.bind(if_function);
        var_default
            .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.function_to_string_constant()));
        self.goto(checkstringtag);
        self.bind(if_number);
        let native_context = self.load_native_context(context);
        let number_constructor = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::NUMBER_FUNCTION_INDEX as i32
            ),
            Object,
            JSFunction
        );
        let number_initial_map = cast!(self, self.load_js_function_prototype_or_initial_map(number_constructor), Union4<JSReceiver, Map, Tuple2, TheHole>, Map);
        let number_prototype = self.load_map_prototype(number_initial_map);
        var_default
            .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.number_to_string_constant()));
        var_holder.assign(TNode::<JSAnyNotSmi>::from_t_node_js_prototype(number_prototype));
        var_holder_map.assign(self.load_map(TNode::from_t_node_js_prototype(number_prototype)));
        self.goto(checkstringtag);
        self.bind(if_object);
        var_default
            .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.object_to_string_constant()));
        self.goto(checkstringtag);
        self.bind(if_primitive);
        {
            rt::object!(
                return_undefined =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.is_string_instance_type(TNode::from_t_node_uint16_t(receiver_instance_type))),
                if_string,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_bigint_instance_type(TNode::from_t_node_uint16_t(receiver_instance_type))),
                if_bigint,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_boolean_map(
                    TNode::from_t_node_map(receiver_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_188_VALUE.p() }),
                )),
                if_boolean,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_heap_number_map(
                    TNode::from_t_node_map(receiver_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1015_VALUE.p() }),
                )),
                if_number,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_symbol_map(
                    TNode::from_t_node_map(receiver_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1311_VALUE.p() }),
                )),
                if_symbol,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_js_any(receiver),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_805_VALUE.p() }),
                )),
                return_undefined,
                GotoHint::None,
            );
            self.return_(TNode::from_t_node_internalized_string_read_only(self.null_to_string_constant()));
            self.bind(return_undefined);
            self.return_(TNode::from_t_node_internalized_string_read_only(self.undefined_to_string_constant()));
        }
        self.bind(if_regexp);
        var_default
            .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.regexp_to_string_constant()));
        self.goto(checkstringtag);
        self.bind(if_string);
        let native_context = self.load_native_context(context);
        let string_constructor = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::STRING_FUNCTION_INDEX as i32
            ),
            Object,
            JSFunction
        );
        let string_initial_map = cast!(self, self.load_js_function_prototype_or_initial_map(string_constructor), Union4<JSReceiver, Map, Tuple2, TheHole>, Map);
        let string_prototype = self.load_map_prototype(string_initial_map);
        var_default
            .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.string_to_string_constant()));
        var_holder.assign(TNode::<JSAnyNotSmi>::from_t_node_js_prototype(string_prototype));
        var_holder_map.assign(self.load_map(TNode::from_t_node_js_prototype(string_prototype)));
        self.goto(checkstringtag);
        self.bind(if_symbol);
        let native_context = self.load_native_context(context);
        let symbol_constructor = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::SYMBOL_FUNCTION_INDEX as i32
            ),
            Object,
            JSFunction
        );
        let symbol_initial_map = cast!(self, self.load_js_function_prototype_or_initial_map(symbol_constructor), Union4<JSReceiver, Map, Tuple2, TheHole>, Map);
        let symbol_prototype = self.load_map_prototype(symbol_initial_map);
        var_default
            .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.object_to_string_constant()));
        var_holder.assign(TNode::<JSAnyNotSmi>::from_t_node_js_prototype(symbol_prototype));
        var_holder_map.assign(self.load_map(TNode::from_t_node_js_prototype(symbol_prototype)));
        self.goto(checkstringtag);
        self.bind(if_bigint);
        let native_context = self.load_native_context(context);
        let bigint_constructor = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::BIGINT_FUNCTION_INDEX as i32
            ),
            Object,
            JSFunction
        );
        let bigint_initial_map = cast!(self, self.load_js_function_prototype_or_initial_map(bigint_constructor), Union4<JSReceiver, Map, Tuple2, TheHole>, Map);
        let bigint_prototype = self.load_map_prototype(bigint_initial_map);
        var_default
            .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.object_to_string_constant()));
        var_holder.assign(TNode::<JSAnyNotSmi>::from_t_node_js_prototype(bigint_prototype));
        var_holder_map.assign(self.load_map(TNode::from_t_node_js_prototype(bigint_prototype)));
        self.goto(checkstringtag);
        self.bind(if_value);
        {
            rt::object!(
                if_value_is_number =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                if_value_is_boolean =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                if_value_is_symbol =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                if_value_is_bigint =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                if_value_is_string =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            let receiver_value = self.load_js_primitive_wrapper_value(cast!(
                self,
                receiver_heap_object,
                JSAnyNotSmi,
                JSPrimitiveWrapper
            ));
            // We need to start with the object to see if the value was a subclass
            // which might have interesting properties.
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(receiver_value))),
                if_value_is_number,
                GotoHint::None,
            );
            let receiver_value_map = self.load_map(cast!(self, receiver_value, Object, HeapObject));
            self.goto_if(
                TNode::from_t_node(self.is_heap_number_map(
                    TNode::from_t_node_map(receiver_value_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1303_VALUE.p() }),
                )),
                if_value_is_number,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_boolean_map(
                    TNode::from_t_node_map(receiver_value_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_389_VALUE.p() }),
                )),
                if_value_is_boolean,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_symbol_map(
                    TNode::from_t_node_map(receiver_value_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1749_VALUE.p() }),
                )),
                if_value_is_symbol,
                GotoHint::None,
            );
            let receiver_value_instance_type = self.load_map_instance_type(receiver_value_map);
            self.goto_if(
                TNode::from_t_node(
                    self.is_bigint_instance_type(TNode::from_t_node_uint16_t(receiver_value_instance_type)),
                ),
                if_value_is_bigint,
                GotoHint::None,
            );
            self.goto(if_value_is_string);
            self.bind(if_value_is_number);
            var_default
                .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.number_to_string_constant()));
            self.goto(checkstringtag);
            self.bind(if_value_is_boolean);
            var_default
                .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.boolean_to_string_constant()));
            self.goto(checkstringtag);
            self.bind(if_value_is_string);
            var_default
                .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.string_to_string_constant()));
            self.goto(checkstringtag);
            self.bind(if_value_is_bigint);
            var_default
                .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.object_to_string_constant()));
            self.goto(checkstringtag);
            self.bind(if_value_is_symbol);
            var_default
                .assign(TNode::<String>::from_t_node_internalized_string_read_only(self.object_to_string_constant()));
            self.goto(checkstringtag);
        }
        self.bind(checkstringtag);
        {
            rt::object!(
                return_default =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let tag = TNode::<Object>::from_t_node_js_any(self.get_interesting_property_js_any(
                context,
                receiver,
                var_holder,
                var_holder_map,
                TNode::from_t_node_symbol_read_only(self.to_string_tag_symbol_constant()),
                return_default,
            ));
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(tag))),
                return_default,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_string(cast!(self, tag, Object, HeapObject))),
                return_default,
                GotoHint::None,
            );
            self.return_to_string_format(context, cast!(self, tag, Object, String));
            self.bind(return_default);
            self.return_(TNode::from_t_node_string(var_default.value()));
        }
        self.bind(if_proxy);
        receiver_heap_object = var_holder.value();
        receiver_map = var_holder_map.value();
        // Check if the proxy has been revoked.
        rt::object!(
            throw_proxy_handler_revoked =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let handler = cast!(
            self,
            self.load_object_field(
                TNode::from_t_node_js_any_not_smi(receiver_heap_object),
                offset_of!(JSProxy, handler) as i32
            ),
            Object,
            HeapObject
        );
        self.goto_if_not(
            TNode::from_t_node(self.js_any_is_not_primitive(handler)),
            throw_proxy_handler_revoked,
            GotoHint::None,
        );
        // If {receiver_heap_object} is a proxy for a JSArray, we default to
        // "[object Array]", otherwise we default to "[object Object]" or "[object
        // Function]" here, depending on whether the {receiver_heap_object} is
        // callable. The order matters here, i.e. we need to execute the
        // %ArrayIsArray check before the [[Get]] below, as the exception is
        // observable.
        let receiver_is_array = self.call_runtime_with_arg_2::<Object, JSAnyNotSmi>(
            FunctionId::ArrayIsArray,
            TNode::from_t_node_context(context),
            receiver_heap_object,
        );
        let builtin_tag: TNode<String> = {
            let a = self.is_true(
                receiver_is_array,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1637_VALUE.p() }),
            );
            rt::object!(
                function_3<TNode<String>>,
                t = function_3::<TNode<String>>::construct::<ObjectToStringAssemblerGenerateObjectToStringImplClosure>(
                    ObjectToStringAssemblerGenerateObjectToStringImplClosure { this_: self.p() }
                )
            );
            rt::scoped!(
                function_3<TNode<String>>,
                t_2 = rt::function!(move || -> TNode<String> {
                    let a_2 = self.is_callable_map(receiver_map);
                    rt::object!(
                        function_3<TNode<String>>,
                        t_2 = function_3::<TNode<String>>::construct::<
                            ObjectToStringAssemblerGenerateObjectToStringImplClosure_2,
                        >(ObjectToStringAssemblerGenerateObjectToStringImplClosure_2 {
                            this_: self.p()
                        })
                    );
                    rt::object!(
                        function_3<TNode<String>>,
                        t_3 = function_3::<TNode<String>>::construct::<
                            ObjectToStringAssemblerGenerateObjectToStringImplClosure_3,
                        >(ObjectToStringAssemblerGenerateObjectToStringImplClosure_3 {
                            this_: self.p()
                        })
                    );
                    self.select::<String, { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
                        a_2,
                        t_2,
                        t_3,
                        BranchHint::None,
                    )
                })
            );
            self.select::<String, { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(a, t, t_2.p(), BranchHint::None)
        };
        // Lookup the @@toStringTag property on the {receiver_heap_object}.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_tag = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_js_any(self.get_property(
                    context,
                    TNode::from_t_node_js_any_not_smi(receiver_heap_object),
                    Handle_2::from_handle(self.isolate().factory().to_string_tag_symbol())
                )),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_tagisnotstring =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_tagisstring =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(var_tag.value()))),
            if_tagisnotstring,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_string(cast!(self, var_tag.value(), Object, HeapObject))),
            if_tagisstring,
            if_tagisnotstring,
            BranchHint::None,
        );
        self.bind(if_tagisnotstring);
        var_tag.assign(TNode::<Object>::from_t_node_string(builtin_tag));
        self.goto(if_tagisstring);
        self.bind(if_tagisstring);
        self.return_to_string_format(context, cast!(self, var_tag.value(), Object, String));
        self.bind(throw_proxy_handler_revoked);
        self.throw_type_error(context, MessageTemplate::ProxyRevoked, c"Object.prototype.toString".p(), Ptr::null());
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateObjectToStringImplStruct {
    pub value: InstanceType,
    pub label: Ptr<CodeAssemblerLabel>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssemblerGenerateObjectToStringImplClosure {
    pub this_: Ptr<ObjectToStringAssembler>,
}

impl ObjectToStringAssemblerGenerateObjectToStringImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<ReadOnly<InternalizedString>> { self.this_.array_string_constant() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssemblerGenerateObjectToStringImplClosure_2 {
    pub this_: Ptr<ObjectToStringAssembler>,
}

impl ObjectToStringAssemblerGenerateObjectToStringImplClosure_2 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<ReadOnly<InternalizedString>> { self.this_.function_string_constant() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectToStringAssemblerGenerateObjectToStringImplClosure_3 {
    pub this_: Ptr<ObjectToStringAssembler>,
}

impl ObjectToStringAssemblerGenerateObjectToStringImplClosure_3 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<ReadOnly<InternalizedString>> { self.this_.object_string_constant() }
}

impl ObjectToStringAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ObjectBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_64,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ObjectToStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectToStringAssembler) { ObjectToStringAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.create
    pub unsafe fn ObjectCreate(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-object.create
        rt::object!(assembler = ObjectCreateAssembler::construct(state));
        state.set_initial_debug_information(
            c"ObjectCreate".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            1224,
        );
        assembler.emit_builtin_prolog(builtin::ObjectCreate);
        assembler.generate_object_create_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectCreateAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(ObjectCreateAssembler, base: ObjectBuiltinsAssembler);

impl ObjectCreateAssembler {
    pub unsafe fn generate_object_create_impl(&self) {
        let prototype_arg: i32 = 0;
        let properties_arg: i32 = 1;
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_110::JSActualArgumentsCount,
            )));
        rt::local!(args = CodeStubArguments::construct(self.base.base.p(), argc));
        let prototype = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(prototype_arg));
        let properties = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(properties_arg));
        let native_context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_110::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1378_VALUE.p() }),
        );
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            prototype_valid =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            no_properties =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Argument 1 check: prototype".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1432_VALUE.p() }),
        ));
        self.goto_if(
            TNode::from_t_node(self.is_null(
                prototype,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_476_VALUE.p() }),
            )),
            prototype_valid,
            GotoHint::None,
        );
        self.branch_if_js_receiver(prototype, prototype_valid, call_runtime);
        self.bind(prototype_valid);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Argument 2 check: properties".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_527_VALUE.p() }),
        ));
        // Check that we have a simple object
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(properties))),
            call_runtime,
            GotoHint::None,
        );
        // Undefined implies no properties.
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                properties,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1164_VALUE.p() }),
            )),
            no_properties,
            GotoHint::None,
        );
        let properties_map = self.load_map(cast!(self, properties, Object, HeapObject));
        self.goto_if(TNode::from_t_node(self.is_special_receiver_map(properties_map)), call_runtime, GotoHint::None);
        // Stay on the fast path only if there are no elements.
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_fixed_array_base(self.load_elements(cast!(self, properties, Object, JSObject))),
                TNode::from_t_node_fixed_array_read_only(self.empty_fixed_array_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_356_VALUE.p() }),
            )),
            call_runtime,
            GotoHint::None,
        );
        // Handle dictionary objects or fast objects with properties in runtime.
        let bit_field3 = self.load_map_bit_field3(properties_map);
        self.goto_if(
            TNode::from_t_node(
                self.is_set_word32::<{ <BitField<bool, 21, 1>>::MASK_BOOL }>(TNode::from_t_node_uint32_t(bit_field3)),
            ),
            call_runtime,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.is_set_word32::<{ <BitField<i32, 10, 10>>::MASK_I32 }>(TNode::from_t_node_uint32_t(bit_field3)),
            ),
            call_runtime,
            no_properties,
            BranchHint::None,
        );
        // Create a new object with the given prototype.
        self.bind(no_properties);
        {
            rt::object!(
                TypedCodeAssemblerVariable<Map>,
                map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                    self.base_code_assembler.p()
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<HeapObject>,
                new_properties = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                null_proto =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                non_null_proto =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                instantiate_map =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.is_null(
                    prototype,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_955_VALUE.p() }),
                )),
                null_proto,
                non_null_proto,
                BranchHint::None,
            );
            self.bind(null_proto);
            map.assign(self.load_slow_object_with_null_prototype_map(native_context));
            new_properties.assign(TNode::<HeapObject>::from_t_node_name_dictionary(
                self.allocate_property_dictionary(NameDictionary::INITIAL_CAPACITY),
            ));
            self.goto(instantiate_map);
            self.bind(non_null_proto);
            new_properties
                .assign(TNode::<HeapObject>::from_t_node_fixed_array_read_only(self.empty_fixed_array_constant()));
            let object_function = Ptr::to(&mut self.cast_t_node::<Object>(
                self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                    TNode::from_t_node_native_context(native_context),
                    ContextField::OBJECT_FUNCTION_INDEX as i32,
                ),
                Ptr::new(rt::EMPTY.as_ptr()),
            ))
            .to_t_node::<JSFunction>();
            map.assign(cast!(self, self.load_js_function_prototype_or_initial_map(object_function), Union4<JSReceiver, Map, Tuple2, TheHole>, Map));
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(prototype),
                    TNode::from_t_node_js_prototype(self.load_map_prototype(map.value())),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_457_VALUE.p() }),
                )),
                instantiate_map,
                GotoHint::None,
            );
            let prototype_map = self.load_map(cast!(self, prototype, Object, HeapObject));
            // Try loading the prototype info.
            let prototype_info =
                self.base_torque_generated_exported_macros_assembler.LoadMapPrototypeInfo(prototype_map, call_runtime);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"Load ObjectCreateMap from PrototypeInfo".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_31_VALUE.p() }),
            ));
            let derived_maps = cast!(
                self,
                self.load_object_field(
                    TNode::<HeapObject>::from_t_node_prototype_info(prototype_info),
                    offset_of!(PrototypeInfo, derived_maps) as i32
                ),
                Object,
                HeapObject
            );
            // In case it exists, derived maps is a weak array list where the first
            // element is the object create map.
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(derived_maps),
                    TNode::from_t_node_undefined_read_only(self.undefined_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1260_VALUE.p() }),
                )),
                call_runtime,
                GotoHint::None,
            );
            let maybe_map =
                self.unchecked_cast_t_node::<MaybeObject, Object>(self.load_object_field_int_ptr_t(
                    derived_maps,
                    self.int_ptr_constant(WeakArrayList::HEADER_SIZE as isize),
                ));
            map.assign(cast!(
                self,
                self.get_heap_object_assume_weak_with_if_cleared(maybe_map, call_runtime),
                HeapObject,
                Map
            ));
            // Only use the cached map in PrototypeInfo if the prototype belongs to
            // the same native context, matching Map::get_object_create_map.
            let constructor = cast!(
                self,
                self.base_torque_generated_exported_macros_assembler
                    .LoadMapConstructorOrBackPointerOrNativeContext(map.value()),
                Object,
                JSFunction
            );
            // Given that we already have both object_function and the initial map,
            // this is a faster version of belongs_to_same_native_context_as.
            let is_same_context = self.tagged_equal(
                TNode::from_t_node_js_function(constructor),
                TNode::from_t_node_js_function(object_function),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1853_VALUE.p() }),
            );
            self.goto_if_not(TNode::from_t_node(is_same_context), call_runtime, GotoHint::None);
            self.goto(instantiate_map);
            self.bind(instantiate_map);
            let instance = self.allocate_js_object_from_map(
                map.value(),
                optional_3::from_value(new_properties.value()),
                optional_3::from_nullopt_t(NULLOPT),
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                SlackTrackingMode::NoSlackTracking,
            );
            args.pop_and_return(TNode::from_t_node_js_object(instance));
        }
        self.bind(call_runtime);
        let result = self.call_runtime_with_2_args::<JSAny>(
            FunctionId::ObjectCreate,
            TNode::from_t_node_native_context(native_context),
            prototype,
            properties,
        );
        args.pop_and_return(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ObjectBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-object.create
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_110,
        loc: SourceLocation,
    ) -> TNode<NativeContext> {
        // https://tc39.es/ecma262/#sec-object.create
        CodeAssembler::parameter::<NativeContext>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_110,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-object.create
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for ObjectCreateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectCreateAssembler) { ObjectCreateAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-object.is
    pub unsafe fn ObjectIs(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-object.is
        rt::object!(assembler = ObjectIsAssembler::construct(state));
        state.set_initial_debug_information(c"ObjectIs".p(), c"../../src/builtins/builtins-object-gen.cc".p(), 1340);
        assembler.emit_builtin_prolog(builtin::ObjectIs);
        assembler.generate_object_is_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectIsAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(ObjectIsAssembler, base: ObjectBuiltinsAssembler);

impl ObjectIsAssembler {
    pub unsafe fn generate_object_is_impl(&self) {
        let left = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_26::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_492_VALUE.p() }),
        );
        let right = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_26::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1840_VALUE.p() }),
        );
        rt::object!(
            return_true =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_false =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_if_same_value(left, right, return_true, return_false, SameValueMode::Full);
        self.bind(return_true);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(return_false);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ObjectBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-object.is
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_26,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-object.is
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }
}

impl rt::Destroy for ObjectIsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectIsAssembler) { ObjectIsAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn CreateIterResultObject(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CreateIterResultObjectAssembler::construct(state));
        state.set_initial_debug_information(
            c"CreateIterResultObject".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            1354,
        );
        assembler.emit_builtin_prolog(builtin::CreateIterResultObject);
        assembler.generate_create_iter_result_object_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateIterResultObjectAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(CreateIterResultObjectAssembler, base: ObjectBuiltinsAssembler);

impl CreateIterResultObjectAssembler {
    pub unsafe fn generate_create_iter_result_object_impl(&self) {
        let value = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_31::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1208_VALUE.p() }),
        );
        let done = self.parameter::<Boolean>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_31::Done,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_510_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_31::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_273_VALUE.p() }),
        );
        let native_context = self.load_native_context(context);
        let map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::ITERATOR_RESULT_MAP_INDEX as i32
            ),
            Object,
            Map
        );
        let result = self.allocate_js_object_from_map(
            map,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            TNode::from_t_node_js_object(result),
            JSIteratorResult::VALUE_OFFSET as i32,
            value,
        );
        self.store_object_field_no_write_barrier_i32::<Boolean, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_object(result),
            JSIteratorResult::DONE_OFFSET as i32,
            done,
        );
        self.return_(TNode::from_t_node_js_object(result));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ObjectBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_31,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for CreateIterResultObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateIterResultObjectAssembler) { CreateIterResultObjectAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn HasProperty(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = HasPropertyAssembler::construct(state));
        state.set_initial_debug_information(c"HasProperty".p(), c"../../src/builtins/builtins-object-gen.cc".p(), 1371);
        assembler.emit_builtin_prolog(builtin::HasProperty);
        assembler.generate_has_property_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasPropertyAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(HasPropertyAssembler, base: ObjectBuiltinsAssembler);

impl HasPropertyAssembler {
    pub unsafe fn generate_has_property_impl(&self) {
        let key = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_42::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_666_VALUE.p() }),
        );
        let object = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_42::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_409_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_42::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1513_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_boolean(self.has_property(
            context,
            object,
            key,
            HasPropertyLookupMode::HasProperty,
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ObjectBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_42,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for HasPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut HasPropertyAssembler) { HasPropertyAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn InstanceOf(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = InstanceOfAssembler::construct(state));
        state.set_initial_debug_information(c"InstanceOf".p(), c"../../src/builtins/builtins-object-gen.cc".p(), 1379);
        assembler.emit_builtin_prolog(builtin::InstanceOf);
        assembler.generate_instance_of_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceOfAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(InstanceOfAssembler, base: ObjectBuiltinsAssembler);

impl InstanceOfAssembler {
    pub unsafe fn generate_instance_of_impl(&self) {
        let object = self.parameter::<Object>(
            CompareDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_232_VALUE.p() }),
        );
        let callable = self.parameter::<JSAny>(
            CompareDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1847_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CompareDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1979_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_boolean(self.instance_of(object, callable, context)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ObjectBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(&self, index: CompareDescriptorParameterIndices, loc: SourceLocation) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for InstanceOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstanceOfAssembler) { InstanceOfAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn InstanceOf_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = InstanceOfWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"InstanceOf_WithFeedback".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            1387,
        );
        assembler.emit_builtin_prolog(builtin::InstanceOf_WithFeedback);
        assembler.generate_instance_of_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceOfWithFeedbackAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(InstanceOfWithFeedbackAssembler, base: ObjectBuiltinsAssembler);

impl InstanceOfWithFeedbackAssembler {
    pub unsafe fn generate_instance_of_with_feedback_impl(&self) {
        let object = self.parameter::<Object>(
            CompareWithFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1760_VALUE.p() }),
        );
        let callable = self.parameter::<JSAny>(
            CompareWithFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1384_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CompareWithFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_780_VALUE.p() }),
        );
        let feedback_vector = self.parameter::<Union<FeedbackVector, Undefined>>(
            CompareWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1188_VALUE.p() }),
        );
        let slot = self.unchecked_parameter(CompareWithFeedbackDescriptorParameterIndices::Slot);
        self.base_torque_generated_exported_macros_assembler.CollectInstanceOfFeedback(
            callable,
            context,
            feedback_vector,
            slot,
        );
        self.return_(TNode::from_t_node_boolean(self.instance_of(object, callable, context)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ObjectBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CompareWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: CompareWithFeedbackDescriptorParameterIndices) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for InstanceOfWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstanceOfWithFeedbackAssembler) { InstanceOfWithFeedbackAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn InstanceOf_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = InstanceOfBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"InstanceOf_Baseline".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            1399,
        );
        assembler.emit_builtin_prolog(builtin::InstanceOf_Baseline);
        assembler.generate_instance_of_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceOfBaselineAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(InstanceOfBaselineAssembler, base: ObjectBuiltinsAssembler);

impl InstanceOfBaselineAssembler {
    pub unsafe fn generate_instance_of_baseline_impl(&self) {
        let object = self.parameter::<Object>(
            CompareBaselineDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_712_VALUE.p() }),
        );
        let callable = self.parameter::<JSAny>(
            CompareBaselineDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_539_VALUE.p() }),
        );
        let context = self.load_context_from_baseline();
        let feedback_vector = self.load_feedback_vector_from_baseline();
        let slot = self.unchecked_parameter(CompareBaselineDescriptorParameterIndices::Slot);
        self.base_torque_generated_exported_macros_assembler.CollectInstanceOfFeedback(
            callable,
            context,
            TNode::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        self.return_(TNode::from_t_node_boolean(self.instance_of(object, callable, context)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ObjectBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CompareBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: CompareBaselineDescriptorParameterIndices) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for InstanceOfBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstanceOfBaselineAssembler) { InstanceOfBaselineAssembler::destroy(&*this) }
}

impl Generate {
    /// ES6 section 7.3.19 OrdinaryHasInstance ( C, O )
    pub unsafe fn OrdinaryHasInstance(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // ES6 section 7.3.19 OrdinaryHasInstance ( C, O )
        rt::object!(assembler = OrdinaryHasInstanceAssembler::construct(state));
        state.set_initial_debug_information(
            c"OrdinaryHasInstance".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            1411,
        );
        assembler.emit_builtin_prolog(builtin::OrdinaryHasInstance);
        assembler.generate_ordinary_has_instance_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrdinaryHasInstanceAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(OrdinaryHasInstanceAssembler, base: ObjectBuiltinsAssembler);

impl OrdinaryHasInstanceAssembler {
    pub unsafe fn generate_ordinary_has_instance_impl(&self) {
        let constructor = self.parameter::<Object>(
            CompareDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1406_VALUE.p() }),
        );
        let object = self.parameter::<Object>(
            CompareDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_500_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CompareDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_441_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_boolean(self.ordinary_has_instance(context, constructor, object)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ObjectBuiltinsAssembler::construct(self, state);
        // ES6 section 7.3.19 OrdinaryHasInstance ( C, O )
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(&self, index: CompareDescriptorParameterIndices, loc: SourceLocation) -> TNode<T> {
        // ES6 section 7.3.19 OrdinaryHasInstance ( C, O )
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for OrdinaryHasInstanceAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OrdinaryHasInstanceAssembler) { OrdinaryHasInstanceAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn CreateGeneratorObject(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CreateGeneratorObjectAssembler::construct(state));
        state.set_initial_debug_information(
            c"CreateGeneratorObject".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            1419,
        );
        assembler.emit_builtin_prolog(builtin::CreateGeneratorObject);
        assembler.generate_create_generator_object_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateGeneratorObjectAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(CreateGeneratorObjectAssembler, base: ObjectBuiltinsAssembler);

impl CreateGeneratorObjectAssembler {
    pub unsafe fn generate_create_generator_object_impl(&self) {
        let closure = self.parameter::<JSFunction>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_30::Closure,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1737_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_30::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1462_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_30::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_337_VALUE.p() }),
        );
        // Get the initial map from the function, jumping to the runtime if we don't
        // have one.
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_force_slow_path(runtime);
        let map = self.load_js_function_initial_map(closure, runtime);
        let shared = self.load_object_field_as::<SharedFunctionInfo, MachineTypeOf_2<SharedFunctionInfo>>(
            TNode::from_t_node_js_function(closure),
            offset_of!(JSFunction, shared_function_info) as i32,
        );
        // TODO(40931165): load bytecode array from function's dispatch table entry
        // when available instead of shared function info.
        let bytecode_array = self.load_shared_function_info_bytecode_array(shared);
        let parameter_count = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(
            TNode::from_t_node_int32_t(self.load_bytecode_array_parameter_count_without_receiver(bytecode_array)),
        )));
        let frame_size =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.load_object_field_as_2::<Int32T>(
                TNode::from_t_node_bytecode_array(bytecode_array),
                offset_of!(BytecodeArray, frame_size) as i32,
            )));
        let length = self.int_ptr_add(
            self.word_sar(
                frame_size,
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(SYSTEM_POINTER_SIZE_LOG2 as isize)),
            ),
            parameter_count,
        );
        let parameters_and_registers = self.allocate_fixed_array_int_ptr_t(
            ElementsKind::HOLEY_ELEMENTS,
            length,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.fill_fixed_array_with_value_fixed_array_base_int_ptr_t(
            ElementsKind::HOLEY_ELEMENTS,
            parameters_and_registers,
            self.int_ptr_constant(0),
            length,
            RootIndex::UndefinedValue,
        );
        // TODO(cbruni): support start_offset to avoid double initialization.
        let result = self.allocate_js_object_from_map(
            map,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::WithSlackTracking,
        );
        self.store_object_field_no_write_barrier_i32::<JSFunction, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, function) as i32,
            closure,
        );
        self.store_object_field_no_write_barrier_i32::<Context, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, context) as i32,
            context,
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            TNode::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, receiver) as i32,
            receiver,
        );
        self.store_object_field_no_write_barrier_i32::<FixedArrayBase, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, parameters_and_registers) as i32,
            parameters_and_registers,
        );
        let resume_mode = self.smi_constant_resume_mode(ResumeMode::Next);
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            resume_mode,
        );
        let executing = self.smi_constant_i32(JSGeneratorObject::GENERATOR_EXECUTING);
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_object(result),
            offset_of!(JSGeneratorObject, continuation) as i32,
            executing,
        );
        self.goto_if_not(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(self.load_map_instance_type(map)),
                instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32,
            )),
            done,
            GotoHint::None,
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_object(result),
            offset_of!(JSAsyncGeneratorObject, is_awaiting) as i32,
            self.smi_constant_i32(0),
        );
        self.goto(done);
        self.bind(done);
        self.return_(TNode::from_t_node_js_object(result));
        self.bind(runtime);
        self.return_(self.call_runtime_object_t_node::<Object, JSFunction>(
            FunctionId::CreateJSGeneratorObject,
            TNode::from_t_node_context(context),
            closure,
            receiver,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ObjectBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_30,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for CreateGeneratorObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateGeneratorObjectAssembler) { CreateGeneratorObjectAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn OrdinaryGetOwnPropertyDescriptor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = OrdinaryGetOwnPropertyDescriptorAssembler::construct(state));
        state.set_initial_debug_information(
            c"OrdinaryGetOwnPropertyDescriptor".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            1488,
        );
        assembler.emit_builtin_prolog(builtin::OrdinaryGetOwnPropertyDescriptor);
        assembler.generate_ordinary_get_own_property_descriptor_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrdinaryGetOwnPropertyDescriptorAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(OrdinaryGetOwnPropertyDescriptorAssembler, base: ObjectBuiltinsAssembler);

impl OrdinaryGetOwnPropertyDescriptorAssembler {
    pub unsafe fn generate_ordinary_get_own_property_descriptor_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_48::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1708_VALUE.p() }),
        );
        let object = self.parameter::<JSReceiver>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_48::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_264_VALUE.p() }),
        );
        let name = self.parameter::<Name>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_48::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1648_VALUE.p() }),
        );
        rt::object!(
            if_notunique_name =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_iskeyunique =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_keyisindex =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Name>,
            var_name = TypedCodeAssemblerVariable::<Name>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_NAME as u8 },
            >(name, self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            result = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(
                TNode::<HeapObject>::from_t_node_undefined_read_only(self.undefined_constant()),
                self.base_code_assembler.p()
            )
        );
        self.try_to_name(
            TNode::from_t_node_name(name),
            if_keyisindex,
            var_index,
            if_iskeyunique,
            var_name,
            call_runtime,
            if_notunique_name,
        );
        self.bind(if_notunique_name);
        {
            rt::object!(
                not_in_string_table =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // If the string was not found in the string table, then no regular
            // object can have a property with that name, so return |undefined|.
            self.try_internalize_string(
                cast!(self, name, Name, String),
                if_keyisindex,
                var_index,
                if_iskeyunique,
                var_name,
                done,
                call_runtime,
            );
        }
        self.bind(if_iskeyunique);
        {
            rt::object!(
                if_found_value =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_not_found =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_value = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                    self.base_code_assembler.p()
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_raw_value = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            let map = self.load_map(TNode::from_t_node_js_receiver(object));
            let instance_type = TNode::<Int32T>::from_t_node_uint16_t(self.load_map_instance_type(map));
            self.try_get_own_property_uint32_t(
                context,
                TNode::from_t_node_js_receiver(object),
                object,
                map,
                instance_type,
                var_name.value(),
                if_found_value,
                var_value,
                var_details,
                var_raw_value,
                done,
                call_runtime,
                GetOwnPropertyMode::ReturnAccessorPair,
                ExpectedReceiverMode::ExpectingAnyReceiver,
            );
            self.bind(if_found_value);
            // 4. Return FromPropertyDetails(desc).
            result.assign(TNode::<HeapObject>::from_t_node_property_descriptor_object(
                self.allocate_property_descriptor_object(context),
            ));
            self.initialize_property_descriptor_object(
                cast!(self, result.value(), HeapObject, PropertyDescriptorObject),
                var_value.value(),
                var_details.value(),
                call_runtime,
            );
            self.goto(done);
        }
        self.bind(done);
        self.return_(TNode::from_t_node_heap_object(result.value()));
        self.bind(if_keyisindex);
        self.goto(call_runtime);
        self.bind(call_runtime);
        self.tail_call_runtime_with_2_args_2::<JSReceiver, Name>(
            FunctionId::GetOwnPropertyDescriptorObject,
            TNode::from_t_node_context(context),
            object,
            var_name.value(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ObjectBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_48,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for OrdinaryGetOwnPropertyDescriptorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OrdinaryGetOwnPropertyDescriptorAssembler) {
        OrdinaryGetOwnPropertyDescriptorAssembler::destroy(&*this)
    }
}

impl Generate {
    /// ES6 section 19.1.2.7 Object.getOwnPropertyDescriptor ( O, P )
    pub unsafe fn ObjectGetOwnPropertyDescriptor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // ES6 section 19.1.2.7 Object.getOwnPropertyDescriptor ( O, P )
        rt::object!(assembler = ObjectGetOwnPropertyDescriptorAssembler::construct(state));
        state.set_initial_debug_information(
            c"ObjectGetOwnPropertyDescriptor".p(),
            c"../../src/builtins/builtins-object-gen.cc".p(),
            1550,
        );
        assembler.emit_builtin_prolog(builtin::ObjectGetOwnPropertyDescriptor);
        assembler.generate_object_get_own_property_descriptor_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectGetOwnPropertyDescriptorAssembler {
    pub base: ObjectBuiltinsAssembler,
}

rt::derives!(ObjectGetOwnPropertyDescriptorAssembler, base: ObjectBuiltinsAssembler);

impl ObjectGetOwnPropertyDescriptorAssembler {
    pub unsafe fn generate_object_get_own_property_descriptor_impl(&self) {
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_111::JSActualArgumentsCount);
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_111::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1083_VALUE.p() }),
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(self.base.base.p(), argc));
        let object_input = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(0));
        let mut key = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(1));
        // 1. Let obj be ? ToObject(O).
        let object = self.to_object_inline(context, object_input);
        // 2. Let key be ? ToPropertyKey(P).
        key = self.call_builtin_with_arg::<Object, Object>(builtin::ToName, TNode::from_t_node_context(context), key);
        // 3. Let desc be ? obj.[[GetOwnProperty]](key).
        let desc = self.call_builtin_with_2_args::<Object, JSReceiver, Object>(
            builtin::GetOwnPropertyDescriptor,
            TNode::from_t_node_context(context),
            object,
            key,
        );
        // 4. Return FromPropertyDescriptor(desc).
        let result = self.from_property_descriptor_object(context, desc);
        args.pop_and_return(TNode::<JSAny>::from_t_node_undefined_union(result));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ObjectBuiltinsAssembler::construct(self, state);
        // ES6 section 19.1.2.7 Object.getOwnPropertyDescriptor ( O, P )
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_111,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // ES6 section 19.1.2.7 Object.getOwnPropertyDescriptor ( O, P )
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_111,
    ) -> TNode<Int32T> {
        // ES6 section 19.1.2.7 Object.getOwnPropertyDescriptor ( O, P )
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for ObjectGetOwnPropertyDescriptorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectGetOwnPropertyDescriptorAssembler) {
        ObjectGetOwnPropertyDescriptorAssembler::destroy(&*this)
    }
}

impl ObjectBuiltinsAssembler {
    /// TODO(v8:11167) remove |context| and |object| once OrderedNameDictionary
    /// supported.
    /// TODO(v8:11167) remove remove |context| and |object| parameters once
    /// OrderedNameDictionary supported.
    pub unsafe fn add_to_dictionary_if(
        &self,
        condition: TNode<BoolT>,
        context: TNode<Context>,
        object: TNode<Object>,
        name_dictionary: TNode<HeapObject>,
        name: Handle_2<Name>,
        value: TNode<Object>,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(TNode::from_t_node(condition), done, GotoHint::None);
        self.add_to_dictionary(
            cast!(self, name_dictionary, HeapObject, NameDictionary),
            self.heap_constant_no_hole::<Name, Handle_2<Name>>(name),
            value,
            bailout,
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.goto(done);
        self.bind(done);
    }

    pub unsafe fn from_property_descriptor(
        &self,
        context: TNode<Context>,
        desc: TNode<PropertyDescriptorObject>,
    ) -> TNode<JSObject> {
        rt::object!(
            TypedCodeAssemblerVariable<JSObject>,
            js_descriptor = TypedCodeAssemblerVariable::<JSObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        let flags = self.load_and_untag_to_word32_object_field(
            TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
            offset_of!(PropertyDescriptorObject, flags) as i32,
        );
        let has_flags = self.word32_and(flags, self.int32_constant(PropertyDescriptorObject::HAS_MASK));
        rt::object!(
            if_accessor_desc =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_data_desc =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_generic_desc =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_desc =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(has_flags),
                TNode::from_t_node_int32_t(
                    self.int32_constant(PropertyDescriptorObject::REGULAR_ACCESSOR_PROPERTY_BITS),
                ),
            )),
            if_accessor_desc,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(has_flags),
                TNode::from_t_node_int32_t(self.int32_constant(PropertyDescriptorObject::REGULAR_DATA_PROPERTY_BITS)),
            )),
            if_data_desc,
            GotoHint::None,
        );
        self.goto(if_generic_desc);
        self.bind(if_accessor_desc);
        js_descriptor.assign(self.construct_accessor_descriptor(
            context,
            self.load_object_field(
                TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                offset_of!(PropertyDescriptorObject, get) as i32,
            ),
            self.load_object_field(
                TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                offset_of!(PropertyDescriptorObject, set) as i32,
            ),
            self.is_set_word32::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(flags)),
            self.is_set_word32::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(flags)),
        ));
        self.goto(return_desc);
        self.bind(if_data_desc);
        js_descriptor.assign(self.construct_data_descriptor(
            context,
            self.load_object_field(
                TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                offset_of!(PropertyDescriptorObject, value) as i32,
            ),
            self.is_set_word32::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(flags)),
            self.is_set_word32::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(flags)),
            self.is_set_word32::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(flags)),
        ));
        self.goto(return_desc);
        self.bind(if_generic_desc);
        {
            let native_context = self.load_native_context(context);
            let map = cast!(
                self,
                self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                    TNode::from_t_node_native_context(native_context),
                    ContextField::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP as i32
                ),
                Object,
                Map
            );
            // We want to preallocate the slots for value, writable, get, set,
            // enumerable and configurable - a total of 6
            let properties = TNode::<HeapObject>::from_t_node_name_dictionary(self.allocate_property_dictionary(6));
            let js_desc = self.allocate_js_object_from_map(
                map,
                optional_3::from_value_2(properties),
                optional_3::from_nullopt_t(NULLOPT),
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                SlackTrackingMode::NoSlackTracking,
            );
            rt::object!(
                bailout = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            let factory = self.isolate().factory();
            let value = self.load_object_field(
                TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                offset_of!(PropertyDescriptorObject, value) as i32,
            );
            self.add_to_dictionary_if(
                self.is_not_the_hole(
                    value,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1674_VALUE.p() }),
                ),
                context,
                TNode::from_t_node_js_object(js_desc),
                properties,
                Handle_2::from_handle(factory.value_string()),
                value,
                bailout,
            );
            self.add_to_dictionary_if(
                self.is_set_word32::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(flags)),
                context,
                TNode::from_t_node_js_object(js_desc),
                properties,
                Handle_2::from_handle(factory.writable_string()),
                TNode::from_t_node_boolean(self.select_boolean_constant(
                    self.is_set_word32::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(flags)),
                )),
                bailout,
            );
            let get = self.load_object_field(
                TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                offset_of!(PropertyDescriptorObject, get) as i32,
            );
            self.add_to_dictionary_if(
                self.is_not_the_hole(
                    get,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_630_VALUE.p() }),
                ),
                context,
                TNode::from_t_node_js_object(js_desc),
                properties,
                Handle_2::from_handle(factory.get_string()),
                get,
                bailout,
            );
            let set = self.load_object_field(
                TNode::<HeapObject>::from_t_node_property_descriptor_object(desc),
                offset_of!(PropertyDescriptorObject, set) as i32,
            );
            self.add_to_dictionary_if(
                self.is_not_the_hole(
                    set,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_884_VALUE.p() }),
                ),
                context,
                TNode::from_t_node_js_object(js_desc),
                properties,
                Handle_2::from_handle(factory.set_string_2()),
                set,
                bailout,
            );
            self.add_to_dictionary_if(
                self.is_set_word32::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(flags)),
                context,
                TNode::from_t_node_js_object(js_desc),
                properties,
                Handle_2::from_handle(factory.enumerable_string()),
                TNode::from_t_node_boolean(self.select_boolean_constant(
                    self.is_set_word32::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(flags)),
                )),
                bailout,
            );
            self.add_to_dictionary_if(
                self.is_set_word32::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(flags)),
                context,
                TNode::from_t_node_js_object(js_desc),
                properties,
                Handle_2::from_handle(factory.configurable_string()),
                TNode::from_t_node_boolean(self.select_boolean_constant(
                    self.is_set_word32::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(TNode::from_t_node_int32_t(flags)),
                )),
                bailout,
            );
            js_descriptor.assign(js_desc);
            self.goto(return_desc);
            self.bind(bailout);
            self.unreachable();
        }
        self.bind(return_desc);
        js_descriptor.value()
    }

    pub unsafe fn from_property_descriptor_object(
        &self,
        context: TNode<Context>,
        desc: TNode<Object>,
    ) -> TNode<Union<Undefined, JSObject>> {
        if self.is_undefined_constant(desc) {
            return TNode::from_t_node_undefined_read_only(self.undefined_constant());
        }
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Union<Undefined, JSObject>>,
            result = TypedCodeAssemblerVariable::<Union<Undefined, JSObject>>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_UNDEFINED as u8 },
            >(
                TNode::<Union<Undefined, JSObject>>::from_t_node_undefined_read_only(self.undefined_constant()),
                self.base_code_assembler.p()
            )
        );
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                desc,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1232_VALUE.p() }),
            )),
            done,
            GotoHint::None,
        );
        let property_descriptor = cast!(self, desc, Object, PropertyDescriptorObject);
        result.assign(TNode::<Union<Undefined, JSObject>>::from_t_node_js_object(
            self.from_property_descriptor(context, property_descriptor),
        ));
        self.goto(done);
        self.bind(done);
        result.value()
    }

    pub unsafe fn from_property_details(
        &self,
        context: TNode<Context>,
        raw_value: TNode<Object>,
        details: TNode<Word32T>,
        if_bailout: Ptr<CodeAssemblerLabel>,
    ) -> TNode<JSObject> {
        rt::object!(
            TypedCodeAssemblerVariable<JSObject>,
            js_descriptor = TypedCodeAssemblerVariable::<JSObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_accessor_desc =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_data_desc =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_desc =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_if_accessor_pair(raw_value, if_accessor_desc, if_data_desc);
        self.bind(if_accessor_desc);
        let accessor_pair_value = cast!(self, raw_value, Object, AccessorPair);
        let getter = cast!(self, self.load_accessor_pair_getter(accessor_pair_value), Object, HeapObject);
        let setter = cast!(self, self.load_accessor_pair_setter(accessor_pair_value), Object, HeapObject);
        js_descriptor.assign(self.construct_accessor_descriptor(
            context,
            TNode::from_t_node_heap_object(self.get_accessor_or_undefined(getter, if_bailout)),
            TNode::from_t_node_heap_object(self.get_accessor_or_undefined(setter, if_bailout)),
            self.is_not_set_word32(details, PropertyDetails::ATTRIBUTES_DONT_ENUM_MASK as u32),
            self.is_not_set_word32(details, PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK as u32),
        ));
        self.goto(return_desc);
        self.bind(if_data_desc);
        js_descriptor.assign(self.construct_data_descriptor(
            context,
            raw_value,
            self.is_not_set_word32(details, PropertyDetails::ATTRIBUTES_READ_ONLY_MASK as u32),
            self.is_not_set_word32(details, PropertyDetails::ATTRIBUTES_DONT_ENUM_MASK as u32),
            self.is_not_set_word32(details, PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK as u32),
        ));
        self.goto(return_desc);
        self.bind(return_desc);
        js_descriptor.value()
    }

    pub unsafe fn get_accessor_or_undefined(
        &self,
        accessor: TNode<HeapObject>,
        if_bailout: Ptr<CodeAssemblerLabel>,
    ) -> TNode<HeapObject> {
        rt::object!(
            bind_undefined =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            return_result =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            result = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        self.goto_if(
            TNode::from_t_node(self.is_null(
                TNode::from_t_node_heap_object(accessor),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1957_VALUE.p() }),
            )),
            bind_undefined,
            GotoHint::None,
        );
        result.assign(accessor);
        let map = self.load_map(accessor);
        // TODO(ishell): probe template instantiations cache.
        self.goto_if(
            TNode::from_t_node(self.is_function_template_info_map(
                TNode::from_t_node_map(map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1537_VALUE.p() }),
            )),
            if_bailout,
            GotoHint::None,
        );
        self.goto(return_result);
        self.bind(bind_undefined);
        result.assign(TNode::<HeapObject>::from_t_node_undefined_read_only(self.undefined_constant()));
        self.goto(return_result);
        self.bind(return_result);
        result.value()
    }
}
